// Added for OpenCluely-CN: local streaming X-ASR engine (sherpa-onnx, 480 ms chunk).
// 中文/英文/中英混说的流式语音识别：解码在音频输入过程中持续进行，不再整段等 VAD 判停。

use crate::stt::whisper::{DownloadControl, download_file_resumable, normalize_transcript};
use serde::Serialize;
use sherpa_onnx::{
    OnlineModelConfig, OnlineRecognizer, OnlineRecognizerConfig, OnlineTransducerModelConfig,
};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tracing::{info, warn};

pub const XASR_MODEL_DIR: &str =
    "sherpa-onnx-x-asr-480ms-streaming-zipformer-transducer-zh-en-punct-int8-2026-06-05";
pub const XASR_MODEL_ARCHIVE: &str =
    "sherpa-onnx-x-asr-480ms-streaming-zipformer-transducer-zh-en-punct-int8-2026-06-05.tar.bz2";
pub const XASR_MODEL_URL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-x-asr-480ms-streaming-zipformer-transducer-zh-en-punct-int8-2026-06-05.tar.bz2";
pub const XASR_SAMPLE_RATE: i32 = 16_000;
pub const XASR_NUM_THREADS: i32 = 2;
pub const XASR_APPROX_MB: u32 = 170;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XAsrStatus {
    pub installed: bool,
    pub approx_mb: u32,
    pub name: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XAsrDownloadProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: u8,
    pub done: bool,
    pub status: String,
    pub error: Option<String>,
}

pub struct XAsrEngine {
    models_dir: PathBuf,
    recognizer: Mutex<Option<Arc<OnlineRecognizer>>>,
}

fn required_files_present(dir: &Path) -> bool {
    [
        "encoder.int8.onnx",
        "decoder.onnx",
        "joiner.int8.onnx",
        "tokens.txt",
    ]
    .iter()
    .all(|name| dir.join(name).is_file())
}

fn extract_archive(archive: &Path, models_dir: &Path) -> Result<(), String> {
    let mut command = std::process::Command::new("tar");
    command.arg("-xjf").arg(archive).arg("-C").arg(models_dir);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command
        .output()
        .map_err(|e| format!("failed to start tar for X-ASR archive: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "failed to extract X-ASR archive: {}",
            stderr.trim()
        ));
    }
    Ok(())
}

impl XAsrEngine {
    pub fn new(models_dir: PathBuf) -> Self {
        Self {
            models_dir,
            recognizer: Mutex::new(None),
        }
    }

    pub fn model_dir(&self) -> PathBuf {
        self.models_dir.join(XASR_MODEL_DIR)
    }

    pub fn is_installed(&self) -> bool {
        required_files_present(&self.model_dir())
    }

    pub fn status(&self) -> XAsrStatus {
        XAsrStatus {
            installed: self.is_installed(),
            approx_mb: XASR_APPROX_MB,
            name: "X-ASR 480 ms Streaming (Chinese + English)",
        }
    }

    /// Lazily loads the native model once. Both `OnlineRecognizer` and `OnlineStream` are Send + Sync.
    pub fn recognizer(&self) -> Result<Arc<OnlineRecognizer>, String> {
        let mut guard = self
            .recognizer
            .lock()
            .map_err(|_| "X-ASR engine lock poisoned".to_string())?;
        if let Some(recognizer) = guard.as_ref() {
            return Ok(Arc::clone(recognizer));
        }
        if !self.is_installed() {
            return Err(
                "X-ASR streaming model isn't downloaded yet. Open Settings -> Audio & Whisper to download it."
                    .to_string(),
            );
        }
        let dir = self.model_dir();
        let config = OnlineRecognizerConfig {
            model_config: OnlineModelConfig {
                transducer: OnlineTransducerModelConfig {
                    encoder: Some(dir.join("encoder.int8.onnx").to_string_lossy().into_owned()),
                    decoder: Some(dir.join("decoder.onnx").to_string_lossy().into_owned()),
                    joiner: Some(dir.join("joiner.int8.onnx").to_string_lossy().into_owned()),
                },
                tokens: Some(dir.join("tokens.txt").to_string_lossy().into_owned()),
                num_threads: XASR_NUM_THREADS,
                provider: Some("cpu".to_string()),
                ..Default::default()
            },
            decoding_method: Some("greedy_search".to_string()),
            // Endpoint detection is done by our own Silero TurnDetector so the user's "Pause Wait Time"
            // setting keeps working consistently across engines.
            enable_endpoint: false,
            ..Default::default()
        };

        let started = Instant::now();
        let recognizer = OnlineRecognizer::create(&config).ok_or_else(|| {
            "Failed to load the X-ASR streaming model. The download may be incomplete — re-download it in Settings -> Audio & Whisper.".to_string()
        })?;
        info!(
            load_ms = started.elapsed().as_millis() as u64,
            "x-asr streaming model loaded"
        );
        let recognizer = Arc::new(recognizer);
        *guard = Some(Arc::clone(&recognizer));
        Ok(recognizer)
    }

    /// Loads the model and pushes ~0.8 s of silence through the graph so the first utterance
    /// doesn't pay model load + native allocation latency.
    pub fn warmup(&self) -> Result<(), String> {
        let recognizer = self.recognizer()?;
        let started = Instant::now();
        let stream = recognizer.create_stream();
        let silence = vec![0.0_f32; 512];
        for _ in 0..25 {
            stream.accept_waveform(XASR_SAMPLE_RATE, &silence);
            while recognizer.is_ready(&stream) {
                recognizer.decode(&stream);
            }
        }
        stream.input_finished();
        while recognizer.is_ready(&stream) {
            recognizer.decode(&stream);
        }
        let _ = recognizer.get_result(&stream);
        info!(
            elapsed_ms = started.elapsed().as_millis() as u64,
            "x-asr streaming engine warmed up"
        );
        Ok(())
    }

    pub async fn download_model<F>(
        &self,
        client: &reqwest::Client,
        control: &DownloadControl,
        mut on_progress: F,
    ) -> Result<PathBuf, String>
    where
        F: FnMut(XAsrDownloadProgress),
    {
        control.reset_for_start();
        let archive = self.models_dir.join(XASR_MODEL_ARCHIVE);
        let res = download_file_resumable(
            client,
            XASR_MODEL_URL,
            &archive,
            control,
            |downloaded_bytes, total_bytes, status| {
                let percent = total_bytes
                    .filter(|t| *t > 0)
                    .map(|t| ((downloaded_bytes.saturating_mul(100)) / t).min(100) as u8)
                    .unwrap_or(0);
                on_progress(XAsrDownloadProgress {
                    downloaded_bytes,
                    total_bytes,
                    percent,
                    done: false,
                    status: status.to_string(),
                    error: None,
                });
            },
        )
        .await;
        control.finish();

        if let Err(err) = res {
            let status = if control.is_cancelled() {
                "cancelled"
            } else {
                "error"
            };
            on_progress(XAsrDownloadProgress {
                downloaded_bytes: 0,
                total_bytes: None,
                percent: 0,
                done: true,
                status: status.to_string(),
                error: Some(err.clone()),
            });
            return Err(err);
        }

        let size = std::fs::metadata(&archive).map(|m| m.len()).unwrap_or(0);
        on_progress(XAsrDownloadProgress {
            downloaded_bytes: size,
            total_bytes: Some(size),
            percent: 100,
            done: false,
            status: "extracting".to_string(),
            error: None,
        });

        let models_dir = self.models_dir.clone();
        let archive_for_extract = archive.clone();
        let extracted = tokio::task::spawn_blocking(move || -> Result<PathBuf, String> {
            let dir = models_dir.join(XASR_MODEL_DIR);
            if dir.exists() {
                std::fs::remove_dir_all(&dir)
                    .map_err(|e| format!("failed to clear old X-ASR model dir: {e}"))?;
            }
            extract_archive(&archive_for_extract, &models_dir)?;
            let _ = std::fs::remove_file(&archive_for_extract);
            Ok(dir)
        })
        .await;

        let result = match extracted {
            Ok(Ok(dir)) => {
                if required_files_present(&dir) {
                    Ok(dir)
                } else {
                    Err(
                        "X-ASR archive was extracted but required model files are missing"
                            .to_string(),
                    )
                }
            }
            Ok(Err(err)) => Err(err),
            Err(err) => Err(format!("X-ASR extraction task failed: {err}")),
        };

        match result {
            Ok(dir) => {
                info!(path = %dir.display(), "X-ASR streaming model installed");
                on_progress(XAsrDownloadProgress {
                    downloaded_bytes: size,
                    total_bytes: Some(size),
                    percent: 100,
                    done: true,
                    status: "done".to_string(),
                    error: None,
                });
                Ok(dir)
            }
            Err(err) => {
                warn!(error = %err, "X-ASR model extraction failed");
                on_progress(XAsrDownloadProgress {
                    downloaded_bytes: size,
                    total_bytes: Some(size),
                    percent: 100,
                    done: true,
                    status: "error".to_string(),
                    error: Some(err.clone()),
                });
                Err(err)
            }
        }
    }
}

fn is_single_uppercase_letter(token: &str) -> bool {
    let mut chars = token.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if c.is_ascii_uppercase())
}

/// X-ASR emits recognisable acronyms as spaced initials ("G R P C", "C I C D") and leaves model
/// spaces around Chinese punctuation. Merge runs of single uppercase letters, then drop spaces
/// that sit purely between CJK / full-width punctuation characters.
fn collapse_spaced_initials(text: &str) -> String {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let mut out: Vec<String> = Vec::with_capacity(tokens.len());
    let mut index = 0;
    while index < tokens.len() {
        if is_single_uppercase_letter(tokens[index]) {
            let mut end = index + 1;
            while end < tokens.len() && is_single_uppercase_letter(tokens[end]) {
                end += 1;
            }
            if end - index >= 2 {
                out.push(tokens[index..end].concat());
                index = end;
                continue;
            }
        }
        out.push(tokens[index].to_string());
        index += 1;
    }
    out.join(" ")
}

fn compact_cjk_spaces(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut index = 0;
    while index < chars.len() {
        let current = chars[index];
        if current == ' ' {
            let previous = out.last().copied();
            let mut next_index = index + 1;
            while next_index < chars.len() && chars[next_index] == ' ' {
                next_index += 1;
            }
            let next = chars.get(next_index).copied();
            if let (Some(previous), Some(next)) = (previous, next)
                && previous as u32 >= 0x2E80
                && next as u32 >= 0x2E80
            {
                index = next_index;
                continue;
            }
        }
        out.push(current);
        index += 1;
    }
    out.into_iter().collect()
}

/// Normalises a streaming hypothesis into clean Simplified-Chinese mixed text.
pub fn normalize_xasr_text(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let collapsed = collapse_spaced_initials(trimmed);
    let simplified = normalize_transcript(&collapsed);
    compact_cjk_spaces(&simplified)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_spaced_acronyms_and_chinese_punctuation_spaces() {
        let raw = "你对 G R P C 和 REST 的区别怎么理解？ 我们想招一个熟悉 JavaScript、 Text Script 和 React 的前端工程师";
        let out = normalize_xasr_text(raw);
        assert_eq!(
            out,
            "你对 GRPC 和 REST 的区别怎么理解？我们想招一个熟悉 JavaScript、 Text Script 和 React 的前端工程师"
        );
    }

    #[test]
    fn keeps_normal_english_spacing_and_chinese_latin_spacing() {
        let out = normalize_xasr_text(
            "我们后端用的是 Java 和 Spring Boot，你对这个 C I C D pipeline 了解多少",
        );
        assert_eq!(
            out,
            "我们后端用的是 Java 和 Spring Boot，你对这个 CICD pipeline 了解多少"
        );
    }

    #[test]
    fn converts_traditional_characters_to_simplified() {
        let out = normalize_xasr_text("這是繁體字， 請轉成簡體");
        assert_eq!(out, "这是繁体字，请转成简体");
    }

    #[test]
    fn empty_input_stays_empty() {
        assert_eq!(normalize_xasr_text("   "), "");
    }
}

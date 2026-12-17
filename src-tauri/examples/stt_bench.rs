//! Offline benchmark for the bundled Whisper model: measures model load time and
//! transcription latency for 2–10 s slices of a 16 kHz mono PCM WAV file.
//!
//! Usage (from `src-tauri/`):
//!   cargo run --release --example stt_bench -- <ggml-*.bin model> <16k-mono.wav>
//!
//! Build with `--features vulkan` (plus a Vulkan SDK) to compare GPU latency.
use std::time::Instant;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

fn load_wav16k(path: &str) -> (Vec<f32>, u32) {
    let b = std::fs::read(path).unwrap();
    let mut rate = 16000u32;
    let mut bits = 16u16;
    let mut data = &b[..];
    let mut i = 12usize;
    while i + 8 <= b.len() {
        let id = &b[i..i + 4];
        let len = u32::from_le_bytes(b[i + 4..i + 8].try_into().unwrap()) as usize;
        let body = &b[i + 8..(i + 8 + len).min(b.len())];
        if id == b"fmt " {
            rate = u32::from_le_bytes(body[4..8].try_into().unwrap());
            bits = u16::from_le_bytes(body[14..16].try_into().unwrap());
        } else if id == b"data" {
            data = body;
            break;
        }
        i += 8 + len + (len & 1);
    }
    assert_eq!(bits, 16, "expected 16-bit PCM");
    let samples: Vec<f32> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| i16::from_le_bytes(*c) as f32 / 32768.0)
        .collect();
    (samples, rate)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert!(
        args.len() >= 3,
        "usage: stt_bench <ggml-model.bin> <16k-mono-pcm.wav>"
    );
    let model = &args[1];
    let wav = &args[2];
    let (samples, rate) = load_wav16k(wav);
    assert_eq!(rate, 16000, "expected 16 kHz wav");
    println!("audio: {:.2}s", samples.len() as f32 / 16000.0);

    let t0 = Instant::now();
    let ctx = WhisperContext::new_with_params(model, WhisperContextParameters::default()).unwrap();
    println!("load: {:.2}s", t0.elapsed().as_secs_f32());

    for secs in [2.0f32, 4.0, 6.0, 8.0, 10.0] {
        let n = ((secs * 16000.0) as usize).min(samples.len());
        let mut state = ctx.create_state().unwrap();
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(8);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_no_context(true);
        params.set_suppress_blank(true);
        params.set_detect_language(false);
        params.set_language(Some("zh"));
        let t = Instant::now();
        state.full(params, &samples[..n]).unwrap();
        let text: String = state
            .as_iter()
            .filter_map(|s| s.to_str().ok())
            .collect::<Vec<_>>()
            .join(" ")
            .trim()
            .to_string();
        println!(
            "{secs:.1}s audio -> {:.2}s  text={text}",
            t.elapsed().as_secs_f32()
        );
    }
}

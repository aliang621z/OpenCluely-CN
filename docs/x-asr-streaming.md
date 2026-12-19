# X-ASR 流式双语语音识别（v2.0.3-cn.3）

> 对应版本：v2.0.3-cn.3（2026-12-19）· 本仓库自有改动，上游 OpenCluely v2.0.3 没有这部分。
> 上一版（Whisper）的优化见 [local-speech-optimization.md](local-speech-optimization.md)；Whisper 引擎仍然保留，可在设置里随时切回。

## 为什么加一个引擎

v2.0.3-cn.2 让本地 Whisper 走 Vulkan 后，**转写**本身只要约 0.24–0.36 秒。但它仍是
「VAD 判停 → 对整段语音重新算一遍」的模式：说话期间没有新字幕，还要先等 800 ms 静音、
再等一次整段推理。同时 Whisper small 在中文句中夹英文术语时容易听错（例如
`Kubernetes` → `kubernatis`、`TypeScript` → `TaxScript`）。

v2.0.3-cn.3 新增 **X-ASR 480 ms 流式中英双语引擎**，走
[X-ASR](https://github.com/Gilgamesh-J/X-ASR) 的 Zipformer transducer 模型，由
[sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) 2.0.4 的 ONNX Runtime 后端在 CPU 上推理：

- 音频一边进来一边解码，每约 480 ms 就能出新的 partial 文字；
- 中英文混说（code-switching）识别，带标点；不需要再指定 `whisperLanguage`；
- 不占显卡，2 个 CPU 线程即可跑到约 0.155 RTF（实时率的 6 倍多）；
- 仍然沿用 Silero VAD + 「停顿等待时间」来做端点判定，用户设置保持一致。

默认引擎仍是 `local_whisper`（不改变旧行为）；要启用新引擎，在 **设置 → 音频与 Whisper → 语音识别引擎**
里选 **X-ASR 流式识别（中英双语 · 极速）**，并在同页下载约 162 MB 的模型。

## 模型与运行环境

| 项 | 值 |
| :-- | :-- |
| 模型 | `sherpa-onnx-x-asr-480ms-streaming-zipformer-transducer-zh-en-punct-int8-2026-06-05` |
| 来源 | k2-fsa/sherpa-onnx Releases 的 `asr-models` 标签（Apache-2.0） |
| 压缩包 | `...zh-en-punct-int8-2026-06-05.tar.bz2`（约 134 MB，解压后 170,272,292 字节 ≈ 162 MB） |
| 运行时 | sherpa-onnx 2.0.4（Rust crate）+ ONNX Runtime（MIT） |
| 推理 | CPU 2 线程，16 kHz 单声道 f32，`greedy_search`，transducer int8 |
| 安装位置 | `%LOCALAPPDATA%\io.github.aliang621z.opencluelycn\models\<模型目录>` |
| 核心文件 | `encoder.int8.onnx` 155,278,641 B、`decoder.onnx` 11,309,084 B、`joiner.int8.onnx` 2,581,422 B、`tokens.txt` 58,806 B、`bpe.model` 119,265 B |

设置页在模型未安装时只显示「下载」按钮；点按后使用可断点续传的 `download_file_resumable()`
把压缩包下到 models 目录，再用系统内置 `tar -xjf` 解压并校验核心文件，最后删除压缩包。

## 应用内链路

新增 `src-tauri/src/stt/xasr.rs`（`XAsrEngine`）与 `src-tauri/src/pipeline.rs` 的
`start_xasr_listening()`：

1. `WindowsAudioCapture` 继续按原方式采集麦克风 / 系统回环，VAD 帧长 512 个采样（16 kHz 下 32 ms）。
2. 每帧同时喂给 **Silero VAD 的 `TurnDetector`**（负责开口检测、预卷、静音判停）和
   **`OnlineStream.accept_waveform()`**。
3. `recognizer.is_ready(stream)` 时立即 `decode(stream)`，再 `get_result(stream).text` 取出当前整句
   的假设，经 `normalize_xasr_text()` 后发出 `hud:transcript-line`（`id = live-<turn>`，`is_final=false`）。
   不是每 450 ms 等 VAD 的 partial tick：**只要 X-ASR 解出了新文字就推字幕**。
4. VAD 判为 `FinalizeTurn` 后，向流里再灌约 0.5 秒静音（16 × 512 个 0.0）并 `input_finished()`，
   再把剩余输出解码完 —— 这一步是为了给最后几个字补足右侧上下文（离线测试中不补会截掉尾字）。
   然后发最终字幕（`id = turn-<turn>`，`is_final=true`）；同一个 stream 丢弃，下一句重建。
5. 启动时 `PipelineRuntime::warmup_voice()` 对 X-ASR 也会后台加载模型并推 0.8 秒静音预热一次；
   本机日志 `load_ms=4577–6374`、`elapsed_ms=53–59` 的预热推理在后台完成，不阻塞窗口显示。

文本归一化 `normalize_xasr_text()` 做三件事：

- 合并 X-ASR 拆开的单字母缩写：`G R P C` → `GRPC`、`C I C D` → `CICD`、`A P I` → `API`；
- 复用 v2.0.3-cn.2 的 `normalize_transcript()`（ferrous-opencc）统一为简体中文；
- 去掉相邻 CJK / 全角字符之间多余的空格（`你好， 世界` 的英文空格问题）。

`src-tauri/src/config/settings.rs` 的 `SttEngineMode` 新增 `x_asr_streaming`；前端设置页与
`types.ts`、`readiness.ts`、`app.svelte.ts`、`App.svelte`、`SettingsDrawer.svelte`、`zh.ts`
同步加入该选项、下载进度与「X-ASR 模型未下载」的就绪检查。新增 Tauri 命令
`get_xasr_status` / `download_xasr_model`，并监听 `hud:xasr-status-updated`。

## 基准（同一套 24 条双语 TTS 语料）

环境：Redmi G 2022（AMD Ryzen 7 6800H，RTX 3060 Laptop，Windows 11，16 GB）。
语料：edge-tts 合成的 16 kHz 单声道 WAV，共 **24 条 / 128.9 秒**：中文 7 条（40.1 s）、
英文 7 条（26.2 s）、中英混合 10 条（62.5 s）。混合句覆盖面试场景的 Kubernetes、Docker、
Redis、cache avalanche、TypeScript、pipeline、SQL、gRPC 等术语。

| 指标（同一批音频） | Whisper small.q5_1（Vulkan，auto） | X-ASR 480 ms（CPU ×2） | X-ASR 160 ms（CPU ×2） |
| :-- | --: | --: | --: |
| 纯中文 CER / 完全一致 | 0% / 7-7 | 0% / 7-7 | 0% / 7-7 |
| 纯英文 CER / 完全一致 | 0% / 7-7 | 0% / 7-7 | 0% / 7-7 |
| 中英混合 字符错误率 CER | 5.98% | **1.91%** | 2.87% |
| 中英混合 整句完全一致 | 1 / 10 | **8 / 10** | 8 / 10 |
| 首次 partial 的音频时间（中位） | 无（等整段结束） | **0.64 s** | 0.80 s |
| 最终文字在说话结束后的滞后（中位） | —（VAD 后再整段推理） | **0.14 s** | −0.01 s |
| 解码 RTF（中位，越小越快） | ~0.24–0.36 s/段（GPU 转写） | **0.155** | 0.325 |

说明：

- CER 统计前统一转小写、只保留字母数字和汉字（去标点、去空格）。Whisper 的混合句错误主要来自
  `kubernatis / Cash Avalanche / TaxScript / Project Manager / 帕布莱 / Syquo-Li / jrpc / rest` 等；
  X-ASR 480 ms 只剩两处实质错误：`cache avage`（avalanche）、`Text Script`（TypeScript）。
  X-ASR 160 ms 的混合 CER 更高（例如漏掉 `avalanche`），首字也更晚，所以选用 **480 ms**。
- 若按空格分词算 token WER，X-ASR 480 的 8.16% 反而高于 Whisper 的 6.63%：因为 X-ASR 原样把
  `API / gRPC / CI/CD` 拆成了 `A P I / G R P C / C I C D`（应用内 `normalize_xasr_text()` 已合并这些
  缩写；上表 CER/完全一致为归一化前的保守结果，应用内实际体验略好于表中）。
- 时间来自离线基准脚本 `xasr_bench.py`：按 16 kHz、20 ms 块尽快喂入 `OnlineStream`，以
  **音频时间轴**记录第一次非空 partial 与说话能量结束；负的最终滞后表示尾部能量衰减尚未结束就已出终稿。
  `RTF = 解码处理实际耗时 / 音频时长`。Whisper 为同批 24 条、两次 pass 的 `stt_eval` 离线结果
  （pass0 的 full_ms：中位 447 ms，最小 354，最大 580）。
- **应用内实测**：在真实 `windows` 回环采集下依次播放混合句 mix_08 / mix_01 / mix_03（6.2 s / 5.4 s /
  6.8 s），均观察到 `x-asr partial transcript emitted` 连续刷新 → `x-asr endpoint reached` →
  `x-asr endpoint flushed` → `x-asr turn finalized`（chars 53 / 37 / 41），答案窗字幕随说话逐段增长；
  日志里的首次 partial 在播放开始后约 1.25–1.28 s（含 PowerShell `PlaySound` 启动开销）。
- 以上是**合成 TTS** 的小样本结果，不等于真实会议室/麦克风/口音场景的普遍准确率；没有做 GPU 加速
  X-ASR 的测试（推理本来就在 CPU 上做）。

## 构建

`src-tauri/Cargo.toml` 新增（`default-features = false` 避免在没有任何可选 feature 时被 Cargo 默认选静态）：

```toml
sherpa-onnx = { version = "=2.0.4", default-features = false }

[features]
sherpa-shared = ["sherpa-onnx/shared"]   # 本地 MinGW 用官方共享库；CI 不带它，走默认 static
```

本机 GNU 发布构建（仓库外执行）：

```powershell
$env:SHERPA_ONNX_LIB_DIR = '<官网 shared 包的 lib 目录>'
cargo build --release --features tauri/custom-protocol,vulkan,sherpa-shared
```

- `sherpa-onnx-sys` 2.0.4 的 build.rs 默认会从 GitHub Releases 下载对应平台预编译库；
  `SHERPA_ONNX_LIB_DIR` 可指向已解压的 `sherpa-onnx-v2.0.4-win-x64-shared-MT-Release-lib\lib`
  （本机下载走 curl 断点续传，包内 `onnxruntime.lib` / `sherpa-onnx-c-api.lib` 是 MSVC import lib，
  但 MinGW 的 `ld` 可以直接链接）。无需像 Whisper Vulkan 那样打补丁，也没有改 Cargo 缓存。
- 免安装 zip 在原有 5 个文件外，还带四个运行时 DLL：`onnxruntime.dll`（17.8 MB）、
  `onnxruntime_providers_shared.dll`、`sherpa-onnx-c-api.dll`、`sherpa-onnx-cxx-api.dll`；缺任一个
  exe 会启动失败。
- GitHub Actions 的 MSVC 安装包仍用 `npm run check`、`cargo fmt --check`、`cargo clippy --all-targets
  -D warnings`、`cargo test` 与 `npx tauri build --bundles nsis`（**不带** `sherpa-shared`，走 crate 默认
  静态链接）；本次改动没有修改 `.github/workflows/`。
- 构建输出：`D:\DSH-Lab\target\opencluely\release\opencluely.exe`（86,159,114 字节，
  SHA-256 `FABCE80AEAE9288A26D3D0793DB77D702BB289A00B2187A547AD7AA2E50C5027`，2026-12-20 00:56:28），
  已部署到 `D:\OpenCluely\opencluely.exe`。

## 已知边界

- X-ASR 是定长 480 ms 分块的流式模型，partial 文本会在后续窗口被重写（字幕会“跳一下”），
  最终以 `turn-<n>` 的 `is_final=true` 为准。
- 仍会有专有名词小错误（`cache avalanche`→`cache avage`、`TypeScript`→`Text Script`）；对真实口音、
  背景噪声、多人抢话没有测试。要更高准确率可回退设置里的 Whisper。
- X-ASR 只做自动中英识别，忽略 `whisper_language`；保留的 `local_whisper` 引擎仍按原设置工作。
- 模型下载首次需联网访问 GitHub Releases（可断点续传）；解压依赖 Windows 自带的 `tar`。
- 不是 GPU 推理；2 线程 CPU 占用随语音持续存在，RTF 数据仅来自本机 Ryzen 7 6800H。

## 排障：实时聆听时一直没有字幕

- 「扬声器回放（loopback）」采集的是系统正在播放的声音。实测 Windows 主音量被调到 **1%**（-67.5 dB，
  并未静音）时，送入 VAD 的峰值只有约 0.0015，`Silero VAD` 始终判断为静音；日志里完全看不到
  X-ASR 转写，很容易误判成模型故障。把系统主音量调到正常值（实测 **60%**）后，同一段音频立即
  恢复播放中约 480 ms 出一条 partial、说完按停顿时长出 final。
- 若刚重启过聆听，先确认日志有 `live audio listening started` 与 `x-asr streaming model loaded`；
  再检查输出设备、系统主音量，以及设置里的「音频来源」是否为你正在发声的设备。

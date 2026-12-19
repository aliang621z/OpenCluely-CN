# 本地语音识别优化实录

> 对应版本：v2.0.3-cn.2（2026-12-17）· 本仓库自有改动，上游 OpenCluely v2.0.3 没有这部分。
> v2.0.3-cn.3 起另增了流式的 X-ASR 引擎（见 [x-asr-streaming.md](x-asr-streaming.md)），
> 本文记录的 Whisper 优化仍在「本地 Whisper」引擎下保留。

OpenCluely 的实时语音链路是：采集（麦克风 / 系统回环）→ 16 kHz 单声道 → Silero VAD 切句 →
whisper.cpp 本地转写 → 实时字幕 → 大模型回答。上游的默认值偏保守，直接用在中文长句上会有三个体感问题：

- 说完一句要**静音 1800 ms** 才判定“说完了”，实时字幕每 **900 ms** 才刷新一次，字幕明显滞后；
- 首次转写要现场加载模型、初始化 GPU 管线，**第一句话要等数秒**；
- Whisper 的中文结果**随机夹带繁体**，和全中文界面割裂。

这不是模型能力问题，而是工程参数和初始化时机的问题。v2.0.3-cn.2 在尽量小的改动面内逐条处理了它们。

## 改动一览

| 位置 | 改动 | 解决什么 |
| :-- | :-- | :-- |
| `src-tauri/src/stt/vad.rs` | 实时 partial 间隔 `900 ms → 450 ms` | 说话时字幕更快跟上 |
| `src-tauri/src/config/settings.rs`、`src/stores/app.svelte.ts` | VAD 静音判停默认值 `1800 ms → 800 ms` | 说完更早提交答案 |
| `src/windows/SettingsDrawer.svelte` | 「停顿等待时间」滑块下限 `700 → 400 ms`（上限 3200 不变） | 可调到更适合自己的灵敏度 |
| `src-tauri/src/stt/whisper.rs`、`pipeline.rs`、`lib.rs` | 启动后在后台用 1 秒静音预热一次模型 | 首句不再吃冷启动的 4 秒 |
| `src-tauri/Cargo.toml`、`whisper.rs` | 可选 `vulkan` feature；本机构建还修了上游 Vulkan 构建缺陷 | 本地推理约 **7–11 倍**提速 |
| `whisper.rs` 的 `normalize_transcript()` + `ferrous-opencc` | 仅当 Whisper 判定的语言是中文时，把结果规范为简体中文 | 不再随机出繁体 |
| `whisper.rs` 的 tracing 日志、`examples/stt_bench.rs` | `load_ms / full_ms / total_ms / chars` 及离线基准程序 | 延迟可量化、可复现 |

## 1. 更早出字：VAD 分片与端点判定

- **partial 间隔**：`TurnDetector::new` 里的 `partial_interval_samples` 由 `rate × 900 / 1000` 改成
  `rate × 450 / 1000`。说话过程中每 450 ms 就会对当前整句做一次中间转写，字幕刷新密度翻倍。
- **静音判停**：默认 `vad_silence_ms` 从 1800 降到 800。`TurnDetector` 本身仍会把该值限制在
  400–5000 ms 之间，所以调小了也不会“刚换口气就断句”。
- 默认值改动只影响新安装/重置后的设置；已有 `settings.json` 可在
  **设置 → 音频与 Whisper → 停顿等待时间** 里直接调。

## 2. 启动预热：首句不再等 4 秒

Vulkan 或 CPU 的第一次 Whisper 推理除了算当前片段，还要完成模型载入和（GPU 路径的）shader 管线初始化。
实测在 RTX 3060 Laptop 上，**没有预热时第一段 2 秒语音要 4.34 秒**，之后就掉到 0.2–0.3 秒。

现在 `lib.rs` 的 `setup` 在 `AppState` 就绪后调用 `PipelineRuntime::warmup_voice()`：

- 仅当 `stt_engine = local_whisper` 且模型文件存在时执行；
- `tokio::task::spawn_blocking` 后台跑一次 1 秒静音推理，不阻塞窗口显示；
- 日志会打印 `whisper model loaded load_ms=…` 和 `whisper engine warmed up in background elapsed_ms=…`。

本机实测预热全程约 0.9–1.0 秒：模型加载 447–524 ms，预热推理合计 930–1048 ms。预热完成后
第一句真实语音直接进入热路径。

## 3. 可选 Vulkan GPU 后端

`src-tauri/Cargo.toml` 增加了一个非默认 feature：

```toml
[features]
vulkan = ["whisper-rs/vulkan"]
```

启用方式：

```powershell
cargo build --release --features tauri/custom-protocol,vulkan
```

不是默认开启的原因：GitHub Actions 的 `windows-latest` 镜像不自带 Vulkan SDK，而 whisper-rs-sys 在启用
`vulkan` 时会要求 `VULKAN_SDK` 环境变量并在找不到时报错。所以 **CI 的 NSIS 安装包仍走纯 CPU**；
本地用 MinGW 构建的 zip 包带 Vulkan 后端（详见 README 的下载说明）。

在 MinGW + Vulkan SDK 1.4 的实际构建中，还踩到了 whisper-rs-sys 0.15.0 / 新 glslc 的几个上游问题
（修法只留在本机 Cargo 缓存里，没有进仓库）：

1. 预生成的 `bindings.rs` 缺少 `ggml_backend_vk_get_device_count / get_device_description /
   get_device_memory / buffer_type` 四个入口声明，链接报 unresolved import；
2. 新版 glslc 的 `-O` 在 `_rte` 变体上报
   `RoundingModeRTE execution mode must not be specified multiple times`，
   `vulkan-shaders-gen.cpp` 生成的 16 个 `set_rows_*_rte` shader 少了编译定义，最终报 32 个
   `set_rows_*_rte_data` / `..._len` 未定义符号——给生成器在这些变体上跳过优化即可；
3. GNU 工具链下还有 `/utf-8`、`ggml.a` 无 `lib` 前缀、glibc layout 断言等已有记录在
   [MODIFICATIONS.md](../MODIFICATIONS.md) 的兼容问题。

## 4. 中文结果统一为简体

Whisper 对普通话有时输出繁体（尤其 auto 检测语言时）。`transcribe_pcm()` 在转写完、检查幻觉之前：

1. 用 `state.full_lang_id_from_state()` 读取 Whisper 判定的语言；
2. 只有判定为中文（`whisper_rs::get_lang_id("zh")`）才调用 `normalize_transcript()`；
3. 不指定其他语言，避免日语汉字、韩语等被误伤；
4. 转换器用纯 Rust、Apache-2.0 的 `ferrous-opencc`（只启用 `t2s-conversion`），放在 `OnceLock`
   里只初始化一次。

单元测试见 `stt::whisper::tests::transcripts_are_normalised_to_simplified_chinese`：
`今天天氣怎麼樣 → 今天天气怎么样`、`這是語音識別結果 → 这是语音识别结果`、英文原样返回。

> 依赖选择上特意避开了 GPL 的 `zhconv`（原实现）——本仓库沿用 Apache-2.0，不想引入不兼容的
> 许可证。`ferrous-opencc` 使用 Apache-2.0 的 OpenCC 词典与纯 Rust 实现。

## 5. 可观测性

`whisper.rs` 每次转写会打一条 info 日志，包含：

```
whisper transcription finished · audio_ms=1658 loaded_now=false full_ms=308 total_ms=377 chars=6
```

- `audio_ms`：本次送入的音频长度；`full_ms`：Whisper 计算本身；`total_ms`：含等锁/装载/后处理；
- `load_ms`：模型载入；`loaded_now`：本次是否刚重载；
- 另附 `examples/stt_bench.rs` 做离线对比：读取 16 kHz 单声道 WAV，测模型加载与 2/4/6/8/10 秒片段
  的推理耗时，输出转写文本：

```powershell
cd src-tauri
cargo run --release --example stt_bench -- <ggml-small-q5_1.bin> <16k-mono.wav>                  # CPU
cargo run --release --example stt_bench --features vulkan -- <ggml-small-q5_1.bin> <16k-mono.wav> # Vulkan
```

## 实测数据

环境：Redmi G 2022（AMD Ryzen 7 6800H，8 核 16 线程；NVIDIA GeForce RTX 3060 Laptop GPU，
驱动 566.36；Windows 11 家庭版 26300，16 GB 内存）。

模型：`ggml-small-q5_1.bin`（约 181 MB，设置里的 `SmallQ5` 档）。音频：系统 TTS 生成的
10.95 秒中文语音，16 kHz 单声道 WAV，分别取前 2/4/6/8/10 秒送入。

### 离线小基准（同进程连续推理，单次典型值）

| 音频长度 | CPU（8 线程） | Vulkan GPU | 加速比 |
| --: | --: | --: | --: |
| 2 s | 2.51 s | 0.28 s | 9.0× |
| 4 s | 2.54 s | 0.24 s | 10.6× |
| 6 s | 2.52 s | 0.29 s | 8.7× |
| 8 s | 2.62 s | 0.33 s | 7.9× |
| 10 s | 2.68 s | 0.36 s | 7.4× |

CPU 每次约 2.5–2.7 秒，GPU 在 0.16–0.36 秒之间波动（取决于显卡状态）；GPU 冷启动的第一次
缓存未命中的 4.34 秒已经被启动预热挪出了用户路径。所有量级的完整文字都正确转出
（“你好，请介绍一下你自己。这是一段用于测试语音识别延迟的中文音频。今天天气怎么样？”）。

### 应用内日志

本机日志里共 96 条 `whisper transcription finished`（包含 4 次启动预热）：
`full_ms` 最小 275 / 中位 325 / P90 400 / 最大 482 ms；`total_ms` 最小 349 / 中位 393 /
P90 493 / 最大 982 ms。也就是说，**VAD 判停之后转录本身约 0.3–0.5 秒**；端到端的体感延迟
主要来自 800 ms 静音窗口与上游 LLM 回答时间。

## 已知边界

- Vulkan 需要显卡驱动支持；本项目只在 RTX 3060 Laptop 上实测，AMD/Intel 核显未验证。
- “800 ms 停顿”是在“更早出结果”和“不要把换气当句尾”之间的折中，可在设置里自行调整。
- 繁体→简体只在 Whisper 判定中文时生效；拉丁字母、数字与代码内容不会改写。
- `stt_bench` 是开发用基准，直接调用 whisper-rs，不经过应用层的简体归一化。

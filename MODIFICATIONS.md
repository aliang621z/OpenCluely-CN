# 修改清单（Apache-2.0 §4(b)）

本仓库基于 [TechyCSR/OpenCluely](https://github.com/TechyCSR/OpenCluely) v2.0.3（commit 对应 2.0.3 release 源码）。

以下为相对上游的显著改动，按发布批次分组。全部改动源码均在 `main` 分支可查。

## 新增文件

| 文件 | 说明 |
| :-- | :-- |
| `src/lib/zh.ts` | 中文词典（约 380 条）与 18 条正则规则，`translate()` 先匹配正则再查词典 |
| `src/lib/zh-localize.ts` | 运行时 DOM 汉化层：TreeWalker 遍历文本节点与 `placeholder/title/aria-label/alt`，MutationObserver 增量翻译 |
| `docs/banner.svg` | README 头图（自绘，无第三方素材） |
| `docs/local-speech-optimization.md` | 本地语音优化实录：参数、基准数据、Vulkan 构建细节、已知边界 |
| `docs/x-asr-streaming.md` | X-ASR 流式双语引擎实录：模型来源、流式链路、24 条 TTS 对比基准与构建边界 |
| `docs/sensevoice-comparison.md` | SenseVoice-small int8 同批 24 条对比、错误样例与不切换的理由 |
| `docs/window-resize.md` | 答案窗口拖拽缩放热区 / 光标 / 尺寸记忆的设计与实机验证 |
| `src-tauri/examples/stt_bench.rs` | 开发用 Whisper 离线基准：读 16 kHz 单声道 WAV，测模型加载与 2/4/6/8/10 秒片段推理耗时 |
| `src-tauri/src/stt/xasr.rs` | `XAsrEngine`：加载 X-ASR 480 ms 模型（sherpa-onnx 2.0.4）、预热、断点续传下载/解压、文本归一化 |
| `src/lib/windowResize.ts` | 答案窗口自绘缩放热区、光标映射、捕获阶段 pointerdown 入口与 localStorage 尺寸记忆 |
| `src/lib/windowResize.test.ts` | 上述纯函数 7 个单测（方向/角落/面积/控件放行/存储校验） |
| `NOTICE` | 上游归属声明（Apache-2.0 §4(d)） |
| `MODIFICATIONS.md` | 本文件 |
| `CHANGELOG.md` | 版本记录 |
| `.gitattributes` | 行尾与二进制文件规范化 |

## v2.0.3-cn.1：界面汉化

| 文件 | 改动 |
| :-- | :-- |
| `src/main.ts` | 在 `mount()` 前调用 `installZh()` |
| `src/windows/SettingsDrawer.svelte` | 指南页 6 条 `<li>` 被 `<strong>/<em>/<kbd>` 切碎，无法整句替换，改为中文整句（第 1203–1208 行附近）；v2.0.3-cn.2 又下调了「停顿等待时间」滑块下限（见下） |
| `src-tauri/tauri.conf.json` | `productName` → `OpenCluely-CN`；`identifier` → `io.github.aliang621z.opencluelycn`；`publisher` → `aliang621z`；`copyright` 由错误的 `MIT License - TechyCSR` 更正为 `Apache License 2.0 - aliang621z (based on OpenCluely by TechyCSR)`；5 个窗口 `title` 中文化（`终端 / 答案 / 截图 / 设置 / 引导`） |
| `src-tauri/src/lib.rs` | `GITHUB_REPO_API` / `GITHUB_RELEASES_API` / `repo_url` 改指本仓库；`User-Agent` 改为 `OpenCluely-CN-App`（第 134–157、195 行附近） |
| `package.json` | `name` → `opencluely-cn`；补充 `description` / `license` / `author` / `repository` |
| `README.md` | 整文件重写；v2.0.3-cn.2 起补充本地语音章节与下载包差异说明 |

## v2.0.3-cn.2：本地语音识别优化

| 文件 | 改动 |
| :-- | :-- |
| `src-tauri/Cargo.toml` | 增加可选 `[features] vulkan = ["whisper-rs/vulkan"]`（不默认开启，保证没有 Vulkan SDK 的 CI 仍可构建）；新增依赖 `ferrous-opencc 0.4.0`（`default-features = false, features = ["t2s-conversion"]`，Apache-2.0，纯 Rust + OpenCC 词典）。早期曾试过 GPL 的 `zhconv`，发版前为许可证一致性已换掉 |
| `src-tauri/Cargo.lock` | 上述依赖变更 |
| `src-tauri/src/config/settings.rs` | 默认 `vad_silence_ms` 1800 → 800 |
| `src/stores/app.svelte.ts` | 前端默认 `vadSilenceMs` 1800 → 800 |
| `src/windows/SettingsDrawer.svelte` | 「停顿等待时间」滑块 `min` 700 → 400（上限 3200、步进 100 不变） |
| `src-tauri/src/stt/vad.rs` | `partial_interval_samples` 由 `rate × 900 / 1000` 改为 `rate × 450 / 1000` |
| `src-tauri/src/stt/whisper.rs` | 新增 `warmup()`（1 秒静音推理）与 `normalize_transcript()`（仅 Whisper 判定中文时用 `ferrous-opencc` T2S 转简体，`OnceLock` 缓存转换器）；修复 `auto` 语言分支误用 `set_detect_language(true)`（whisper.cpp 的只检测模式，只返回语言不上文字）；语言映射增加 `zh / zh-cn / chinese / 中文`；新增 `info!` 计时日志（`load_ms / full_ms / total_ms / chars / loaded_now`）；新增单测 `transcripts_are_normalised_to_simplified_chinese` |
| `src-tauri/src/pipeline.rs` | 新增 `PipelineRuntime::warmup_voice()`：仅本地 Whisper 且模型存在时，`spawn` + `spawn_blocking` 后台预热 |
| `src-tauri/src/lib.rs` | `setup` 里 `AppState` 就绪后调用 `warmup_voice(&warm_settings)` |
| `CHANGELOG.md` / `MODIFICATIONS.md` | 记录 v2.0.3-cn.2 改动 |

## v2.0.3-cn.3：X-ASR 流式双语引擎

| 文件 | 改动 |
| :-- | :-- |
| `src-tauri/Cargo.toml` | 新增依赖 `sherpa-onnx = { version = "=2.0.4", default-features = false }`（Apache-2.0，ONNX Runtime MIT）；新增可选 feature `sherpa-shared = ["sherpa-onnx/shared"]`（本机 MinGW 共享库；CI 不带时走默认 static） |
| `src-tauri/Cargo.lock` | 上述依赖（sherpa-onnx / sherpa-onnx-sys 2.0.4 及传递依赖） |
| `src-tauri/src/stt/xasr.rs` | 新增：`XAsrEngine` / `XAsrStatus` / `XAsrDownloadProgress`；常量 `XASR_MODEL_DIR`、`XASR_MODEL_URL`、`XASR_NUM_THREADS = 2`；`recognizer()` 懒加载 `OnlineRecognizer`（CPU、greedy、关掉模型内置 endpoint）；`warmup()`；`download_model()`；`normalize_xasr_text()`（合并单字母缩写、清 CJK 空格、转简体）与 4 个单测 |
| `src-tauri/src/stt/mod.rs` | `pub mod xasr;` |
| `src-tauri/src/stt/whisper.rs` | `normalize_transcript` 改为 `pub(crate)` 供 X-ASR 复用 |
| `src-tauri/src/stt/cloud_stt.rs` | `SttEngineMode::XAsrStreaming` 不进入云端转写分支 |
| `src-tauri/src/stt/vad.rs` | 新增 `TurnDetector::is_active()`（帧级流式 partial 发送用） |
| `src-tauri/src/config/settings.rs` | `SttEngineMode` 新增 `XAsrStreaming`（serde `x_asr_streaming`）；默认引擎不变（`LocalWhisper`） |
| `src-tauri/src/pipeline.rs` | 新增 `xasr: Arc<XAsrEngine>` 字段、`start_xasr_listening()`（每帧喂 VAD + OnlineStream、解码出字就发 partial、判停后 `xasr_flush_stream()` 补 0.5 s 静音 + `input_finished()`、发 final）、`xasr_current_text()` / `xasr_flush_stream()`；`warmup_voice()`、`start_listening()` 预检、`transcribe_turn()` 分派适配新引擎 |
| `src-tauri/src/lib.rs` | 引入 X-ASR 状态/进度类型；新增并注册 `get_xasr_status`、`download_xasr_model`；设置切换重预热逻辑覆盖新引擎 |
| `src/lib/types.ts` | `SttEngineMode` 联合类型加 `x_asr_streaming`；新增 `XAsrStatus`、`XAsrDownloadProgress` |
| `src/lib/readiness.ts` | `checkVoiceReadiness` 第 4 个可选参数 `xasrInstalled`，X-ASR 未安装时不可开始聆听并引导去设置 |
| `src/stores/app.svelte.ts` | `getXasrStatus()`、`downloadXasrModel()`（Tauri Channel 进度）与 `hud:xasr-status-updated` 监听 |
| `src/App.svelte` | 启动加载 X-ASR 状态、刷新就绪检查、下载进度状态与 `onDownloadXasr` 处理，向设置页传 props |
| `src/windows/SettingsDrawer.svelte` | 语音引擎下拉新增「X-ASR 流式识别（中英双语 · 极速）」；模型卡片显示约 162 MB、下载按钮与进度/错误；props 可选默认值，旧测试兼容 |
| `src/lib/zh.ts` | 新增 X-ASR 相关中文词条/规则 |
| `CHANGELOG.md` / `MODIFICATIONS.md` / `NOTICE` / `README.md` / `docs/x-asr-streaming.md` | 记录 v2.0.3-cn.3 改动、许可证说明与使用文档 |

## v2.0.3-cn.4：答案窗口缩放 + SenseVoice 对比

| 文件 | 改动 |
| :-- | :-- |
| `src/lib/windowResize.ts` | 新增：`ANSWER_RESIZE_EDGE_PX=32`、`ANSWER_RESIZE_TOP_EDGE_PX=8`、`ANSWER_RESIZE_CORNER_PX=48`、最小 520×280；`resizeDirectionAt()`、`resizeCursorFor()`、`handleWindowResizePointerDown()`、`loadStoredWindowSize()` / `storeWindowSize()` / `restoreStoredWindowSize()`（`LogicalSize`，键 `opencluely.answer-window-size.v1`） |
| `src/lib/windowResize.test.ts` | 新增 7 个单测（方向/角落/光标、面积 ≥6×、捕获阶段抑制下层点击、控件放行/忽略右键、存储往返与下限） |
| `src/windows/AnswerDeck.svelte` | `onMount` 注册 resize debounce 保存、pointermove 光标提示、blur 复位与 cleanup；`.hud-surface` 捕获阶段 `onpointerdowncapture` 调用 `handleWindowResizePointerDown`；右下角加 `aria-hidden` 握把 SVG |
| `src-tauri/capabilities/default.json` | 新增 `core:window:allow-start-resize-dragging`、`core:window:allow-set-size` |
| `README.md` / `CHANGELOG.md` / `MODIFICATIONS.md` / `docs/window-resize.md` / `docs/sensevoice-comparison.md` | 记录 v2.0.3-cn.4 改动、SenseVoice 对比数据与缩放验证 |

## 未改动的部分

界面汉化只做文案替换与 DOM 翻译，不改上游的截图、采集、对话、自动输入、快捷键等业务逻辑。
v2.0.3-cn.2 的改动集中在本地 STT 子系统（VAD 参数、Whisper 预热/结果规范化/日志、可选构建特性）
与对应设置项；v2.0.3-cn.3 在本地 STT 子系统内新增一条独立流式引擎，原有 Whisper 链路保留；
v2.0.3-cn.4 只改答案窗口的拖拽缩放/尺寸记忆与文档，未切换语音引擎。上游其他核心逻辑保持原样。

## 已知问题

- 汉化依赖英文字符串精确匹配，上游若修改文案，对应条目会静默回退英文
- `RULES` / `DICT` 暂无单元测试覆盖
- 简历面板、代码片段侧栏、截图题目流的英文覆盖率未逐一验证
- 技术日志正文与 `ALL/ERROR/WARN/INFO` 日志级别筛选有意保留英文（与 `[INFO]` 等日志前缀一致）
- Vulkan 后端只在 RTX 3060 Laptop + MinGW + Vulkan SDK 1.4 上实测；AMD / Intel 显卡未验证；没有 Vulkan SDK 的 CI 构建打出的安装包为纯 CPU
- `stt_bench` 是开发工具，直接调用 whisper-rs，不经过应用层的简繁归一化
- X-ASR 只做了 24 条合成 TTS 小样本评测，未测真实麦克风/噪声/口音；X-ASR 走 CPU 2 线程，不走 Vulkan
- X-ASR 会忽略 `whisperLanguage`；仍偶有英文术语误识别（如 `cache avalanche`、`TypeScript`）
- 答案窗口拖拽缩放只在 Windows 11 150% 缩放 + 单屏实测；多屏/其它缩放比例未逐一验证
- 自动化必须模拟「按下 → 稍停 → 分步移动 → 松开」；几毫秒内瞬时拖动可能被系统忽略（非程序故障）

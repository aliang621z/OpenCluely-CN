# 更新记录

## v2.0.3-cn.4 — 2026-12-20

答案窗口现在可以真正自由拉大缩小并记住尺寸；同时补上对 SenseVoice-small 的同批实测对比，
确认继续保留 X-ASR 480 ms 流式引擎。详见 [window-resize.md](docs/window-resize.md) 与
[sensevoice-comparison.md](docs/sensevoice-comparison.md)。

**新增**
- 答案窗口自绘缩放热区：左右/下边 32 CSS px、顶边 8 CSS px、四角 48×48 CSS px（760×480@150% 下命中面积约为原先 5 物理像素边框的 7.3 倍）；悬停时显示 `ew/ns/nesw/nwse-resize` 光标，右下角有握把提示，仍走 Tauri 原生 `startResizeDragging`
- 答案窗口尺寸记忆：`localStorage` 键 `opencluely.answer-window-size.v1`，`resize` 事件 160 ms debounce 写入，启动 `onMount` 时用 `LogicalSize` 恢复（520×280 至 4096×2560 校验）
- `src/lib/windowResize.ts` + `src/lib/windowResize.test.ts`（7 个单测）
- 文档：`docs/window-resize.md`、`docs/sensevoice-comparison.md`

**优化**
- `src-tauri/capabilities/default.json` 加入 `core:window:allow-start-resize-dragging` 与 `core:window:allow-set-size`
- SenseVoice-small int8 24 条 TTS 对比：纯中文/纯英文均 0% CER，混合句 CER 3.59%、整句一致 7/10、RTF 0.109；但为整段离线模型无实时字幕，混合句不如 X-ASR 480 ms（CER 1.91%、8/10、首次出字 0.64 s），不切换
- 验证：`npm run check` 0 errors/0 warnings，`npm test` 8 文件 41 通过，`cargo clippy --all-targets -D warnings` 与 `cargo test` 通过；真实鼠标拖拽实机验证 836×480 → 888×494，重启恢复
- 排障补记：X-ASR loopback 在 Windows 主音量 1%（未静音）时收不到有效语音（VAD 判静音）；调到 60% 后
  partial/final 与 53 字 final 正常。已写入 README FAQ 与 docs/x-asr-streaming.md。

## v2.0.3-cn.3 — 2026-12-19

本地语音新增 **X-ASR 480 ms 流式中英双语引擎**：说话过程中持续出字幕，不再等静音判停后整段重算 Whisper。数据与原理见 [docs/x-asr-streaming.md](docs/x-asr-streaming.md)。

**新增**
- 新增 `x_asr_streaming` 语音引擎（X-ASR 480 ms Zipformer transducer，sherpa-onnx 2.0.4 + ONNX Runtime，CPU 2 线程，中英混说带标点）；设置 → 音频与 Whisper 可切换并一键下载模型（约 162 MB，断点续传 + 自动解压）
- 新流式链路 `start_xasr_listening()`：32 ms 帧同时喂 VAD 与 OnlineStream，解码出文字就发 partial；VAD 判停后补 0.5 s 静音冲刷尾部再发最终字幕（`turn-<n>`）；仍遵循「停顿等待时间」设置
- X-ASR 后台预热；`get_xasr_status` / `download_xasr_model` 命令与状态、下载进度 UI；未下载时给出可操作的就绪检查
- 文本归一化：合并 X-ASR 拆开的单字母缩写（`G R P C` → `GRPC`）、清掉 CJK 间多余空格、统一简体
- 对比基准与工程说明 `docs/x-asr-streaming.md`；X-ASR 归一化单元测试

**优化**
- `warmup_voice()` 同时支持 LocalWhisper 与 X-ASR
- 24 条中英混合 TTS 测试：Whisper small q5_1（Vulkan）中英混合 CER 5.98% → X-ASR 480 ms 1.91%，整句完全一致 1/10 → 8/10；X-ASR 首次 partial 音频时间中位 0.64 s，解码 RTF 0.155

**构建**
- 增加依赖 `sherpa-onnx 2.0.4`（Apache-2.0；ONNX Runtime MIT）；新增可选 Cargo feature `sherpa-shared = ["sherpa-onnx/shared"]`，本机 MinGW 发布 zip 带四个 ONNX/Runtime DLL，CI 的 MSVC 安装包走默认静态库
- 默认引擎仍为 `local_whisper`，Whisper + Vulkan 路线完全保留；用户可在设置里切换

## v2.0.3-cn.2 — 2026-12-17

本地语音识别专项优化，完整数据与构建细节见 [docs/local-speech-optimization.md](docs/local-speech-optimization.md)。

**新增**
- 可选 Vulkan GPU 后端（Cargo feature `vulkan`）：RTX 3060 Laptop 实测 2–10 秒中文语音 2.5–2.7 s → 0.24–0.36 s，约 7–11 倍
- 启动时后台预热 Whisper（1 秒静音推理），首句不再承担 4.34 秒冷启动
- 中文转写结果规范为简体：仅 Whisper 判定为中文时生效，使用 Apache-2.0 纯 Rust 的 ferrous-opencc + OpenCC T2S 词典
- 开发用离线基准 `src-tauri/examples/stt_bench.rs`（2–10 秒切片、CPU/Vulkan 对比）
- 转录日志：`load_ms / full_ms / total_ms / chars / loaded_now`
- 工程实录 `docs/local-speech-optimization.md`

**优化**
- VAD 静音判停默认值 1800 → 800 ms；实时 partial 间隔 900 → 450 ms；设置滑块下限 700 → 400 ms

**修复**
- `whisperLanguage = auto` 时 whisper.cpp 的 `detect_language` 只检测语言导致不出文字
- Whisper 中文结果随机夹带繁体

**构建**
- `vulkan` 设为可选 feature：GitHub Actions（无 Vulkan SDK）仍走 CPU 构建；本地 MinGW 修补 whisper-rs-sys 0.15 后可编 Vulkan
- 发布包说明更新：NSIS 安装包是 MSVC/CPU；免安装 zip 是 MinGW + Vulkan

## v2.0.3-cn.1 — 2026-12-10

首个中文版发布，基于上游 OpenCluely v2.0.3。

**新增**
- 完整简体中文界面：引导页、设置六个标签、工具栏悬浮提示、答案与对话窗口
- 运行时 DOM 汉化层，不改动 Svelte 模板结构，AI 代码块与终端内容保持原文
- 动态文案正则（`停顿等待时间（1800 毫秒）`、`自动输入速度（88 WPM）`、`对话 1 就绪` 等）
- 窗口标题中文化：`Terminal / Output / Capture / Preferences / Setup` → `终端 / 答案 / 截图 / 设置 / 引导`
- 指南页 6 条步骤改写为中文分步说明，保留快捷键代码样式
- `NOTICE`、`MODIFICATIONS.md`，符合 Apache-2.0 §4 的署名与改动声明要求

**修复**
- 上游 `tauri.conf.json` 中 `copyright` 标注为 MIT 与仓库 Apache-2.0 不一致的问题
- 更新检查指向原作者仓库、会把中文版"更新"成英文版的问题

**构建**
- 提供免管理员 GNU 工具链（winlibs MinGW-w64 16.2 + CMake 4.1 + Ninja）编译说明
- 首次以 `x86_64-pc-windows-gnu` 目标产出可用二进制，附 MinGW 运行库

**已知问题**
- 汉化为字符串匹配，上游改文案后会静默回退英文
- 暂无汉化层单元测试

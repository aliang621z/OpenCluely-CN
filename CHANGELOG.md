# 更新记录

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

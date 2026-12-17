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
| `src-tauri/examples/stt_bench.rs` | 开发用 Whisper 离线基准：读 16 kHz 单声道 WAV，测模型加载与 2/4/6/8/10 秒片段推理耗时 |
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

## 未改动的部分

界面汉化只做文案替换与 DOM 翻译，不改上游的截图、采集、对话、自动输入、快捷键等业务逻辑。
v2.0.3-cn.2 的改动集中在本地 STT 子系统（VAD 参数、Whisper 预热/结果规范化/日志、可选构建特性）
与对应设置项；上游其他核心逻辑保持原样。

## 已知问题

- 汉化依赖英文字符串精确匹配，上游若修改文案，对应条目会静默回退英文
- `RULES` / `DICT` 暂无单元测试覆盖
- 简历面板、代码片段侧栏、截图题目流的英文覆盖率未逐一验证
- 技术日志正文与 `ALL/ERROR/WARN/INFO` 日志级别筛选有意保留英文（与 `[INFO]` 等日志前缀一致）
- Vulkan 后端只在 RTX 3060 Laptop + MinGW + Vulkan SDK 1.4 上实测；AMD / Intel 显卡未验证；没有 Vulkan SDK 的 CI 构建打出的安装包为纯 CPU
- `stt_bench` 是开发工具，直接调用 whisper-rs，不经过应用层的简繁归一化

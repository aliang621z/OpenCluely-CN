<div align="center">

<img src="docs/banner.svg" alt="OpenCluely-CN" width="100%">

# OpenCluely-CN

**OpenCluely 的非官方简体中文版 —— 全界面汉化 + 本地双语流式语音**

[![Release](https://img.shields.io/github/v/release/aliang621z/OpenCluely-CN?style=flat-square&color=22c55e&label=release)](https://github.com/aliang621z/OpenCluely-CN/releases/latest)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4?style=flat-square&logo=windows&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri&logoColor=white)
![Language](https://img.shields.io/badge/%E7%95%8C%E9%9D%A2-%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-dc2626?style=flat-square)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue?style=flat-square)](LICENSE)

[**⬇️ 下载**](https://github.com/aliang621z/OpenCluely-CN/releases/latest) ·
[**⬆️ 原项目**](https://github.com/TechyCSR/OpenCluely) ·
[**📖 改了什么**](MODIFICATIONS.md) ·
[**🔨 从源码构建**](#从源码构建) ·
[**🐛 问题反馈**](https://github.com/aliang621z/OpenCluely-CN/issues)

</div>

---

## 这是什么

一个常驻桌面的实时问答助手：把屏幕或麦克风里的内容交给大模型，几秒内给出答案；窗口对屏幕共享隐身，答案可以逐字键入目标输入框。

原项目 [TechyCSR/OpenCluely](https://github.com/TechyCSR/OpenCluely)（作者 [@TechyCSR](https://github.com/TechyCSR)，Apache-2.0，1.2k+ star）**只提供英文界面**。本仓库在不改动核心逻辑的前提下，补齐了整条中文链路并做了细节优化，重新编译为 Windows 开箱可用的版本。

> 想用英文原版 / 追踪上游更新 → <https://github.com/TechyCSR/OpenCluely>
> 本项目与上游作者无隶属关系，未获其背书。名称中的 `OpenCluely` 仅用于说明来源。

## ✨ 相比上游

| | 上游英文版 | 本仓库 |
| :-- | :-- | :-- |
| 界面语言 | 全英文 | **全中文**（引导 / 设置 / 工具栏 / 答案窗 / 提示） |
| 动态文案 | `Pause Wait Time (1800 ms)` | **`停顿等待时间（1800 毫秒）`**（数字、单位、括号全部本地化） |
| 指南页 | 6 条英文长句 | 重写为**中文分步说明**，保留快捷键格式 |
| 窗口标题 | `Terminal` / `Output` / `Setup` | **`终端` / `答案` / `引导`**（Alt-Tab 里不再是英文） |
| 检查更新 | 指向上游仓库 | 指向本仓库，**不会被“更新”回英文版** |
| 应用数据 | `dev.opencluely.app` | `io.github.aliang621z.opencluelycn`（**可与官方版共存**） |
| 文档 | 英文 README | 中文 README + `MODIFICATIONS.md` + `NOTICE` |
| 本地语音 | 仅 Whisper、停顿 1800 ms、字幕 900 ms 刷新、无预热 | **新增 X-ASR 480 ms 流式中英双语（边说边出字幕）；Whisper 停顿时长/刷新/预热/可选 Vulkan 全保留** |
| 答案窗口缩放 | 仅约 5 个物理像素的原生边框 | **32 px 边缘 / 48 px 四角拖拽热区 + 光标 + 尺寸记忆** |

## 🌏 汉化覆盖

- **引导页**：欢迎语、Key 填写、快捷键提示、隐私说明
- **设置页六个标签**：AI 模型 / 音频与 Whisper / 技能与档案 / 隐身与密钥 / 指南与日志 / 关于
- **工具栏**：全部按钮 tooltip、状态提示、就绪/聆听/思考等动态状态
- **答案与对话窗口**：标题、按钮、空状态、错误提示、provider 描述
- **动态文案**：`自动输入速度（88 WPM）`、`窗口可见度 / 透明度（94%）`、`对话 1 就绪`、`停顿等待时间（1800 毫秒）`
- **保留英文的部分**（有意为之）：AI 生成的代码块、模型名、`[INFO]/[WARN]` 日志前缀、快捷键名

实现方式见 [MODIFICATIONS.md](MODIFICATIONS.md)：运行时 DOM 翻译层（约 380 条词条 + 18 条正则），不改动业务逻辑，不破坏原有测试。

## 🎨 体验优化

- **中文排版**：统一全角括号、中文标点与语序，避免机翻腔
- **窗口标题中文化**：任务栏 / Alt-Tab 不再出现 `Terminal`、`Setup`
- **更新链路自持**：更新检查与 Releases 请求固定本仓库
- **干净卸载**：独立 `identifier`，控制面板可单独卸载，不影响官方版
- **发布即用**：Release 包内已带 MinGW 运行库与 WebView2 加载器，解压双击即可
- **答案窗口自由缩放**：四边 32 px、四角 48×48 px 拖拽热区（顶边 8 px），悬停显示缩放光标、右下角有握把提示；尺寸写入本地存储，重启后自动恢复（v2.0.3-cn.4 新增）

## 🎙 本地语音识别

### X-ASR 流式中英双语识别（v2.0.3-cn.3 新增）

对面试场景重新选型后新增 **X-ASR 480 ms 流式引擎**（sherpa-onnx 2.0.4 + ONNX Runtime，CPU 2 线程）：

- **边说边出字**：音频按 32 ms 帧送入 `OnlineStream`，约每 480 ms 就有新 partial，不再等静音判停后整段重算 Whisper
- **中英混说 + 标点**：24 条自建中英混合 TTS 基准里，混合句字符错误率 **Whisper 5.98% → X-ASR 1.91%**，整句完全一致 1/10 → 8/10
- **够快**：首次出字音频时间中位 **0.64 s**，解码 RTF **0.155**（约 6.4 倍实时）；仍用 Silero VAD 与「停顿等待时间」判停（默认 800 ms）
- **设置即用**：设置 → 音频与 Whisper → 语音识别引擎 → 「X-ASR 流式识别（中英双语 · 极速）」，按提示下载约 **162 MB** 模型（断点续传、自动解压）
- 模型 `X-ASR 480ms Zipformer transducer int8`（Apache-2.0），归一化合并 `G R P C → GRPC` 等拆开的缩写并统一简体

完整数据、链路、构建方式与限制见 **[X-ASR 流式双语语音识别实录](docs/x-asr-streaming.md)**。

> 2026-12-20 追加 **SenseVoice-small int8** 同批对比：纯解码 RTF 0.109 略快于 X-ASR 的 0.155，
> 但 SenseVoice 是整段离线模型（说话中无字幕，说完还要约 0.6 s），混合句 CER 3.59% 也高于
> X-ASR 的 1.91%——所以仍保留 X-ASR 480 ms 为推荐流式引擎。详见
> [SenseVoice-small 对比实录](docs/sensevoice-comparison.md)。

### Whisper 本地优化（v2.0.3-cn.2）

不是只换语言：v2.0.3-cn.2 对本地 Whisper 链路做了实打实的延迟与体验优化（v2.0.3-cn.3 全部保留）。

- **更早出字**：静音判停默认 `1800 → 800 ms`，实时 partial 刷新 `900 → 450 ms`，设置滑块下限降至 400 ms
- **启动预热**：启动后后台用 1 秒静音预热，首句不再等首次加载 / GPU 管线初始化的 4.34 秒
- **Vulkan GPU 加速**：可选 feature `vulkan`，本机 2–10 秒中文语音 `2.5–2.7 s → 0.24–0.36 s`
- **统一简体中文**：Whisper 判定为中文时用 OpenCC 词典规范为简中，不再随机出繁体
- **可量化**：日志带 `load_ms / full_ms / total_ms / chars`，自带 `examples/stt_bench.rs` 离线基准

完整数据、构建细节与复现方法见 **[本地语音识别优化实录](docs/local-speech-optimization.md)**。默认引擎仍是
本地 Whisper，避免未下载模型时开箱不可用；要体验流式识别请在设置里切换。

## 📦 下载与安装

前往 [**Releases**](https://github.com/aliang621z/OpenCluely-CN/releases/latest) 下载，两种形式任选：

### A. 安装包（推荐）

`OpenCluely-CN_*_x64-setup.exe` —— GitHub Actions 的 MSVC 构建（纯 CPU 本地语音），安装到 `%LOCALAPPDATA%\OpenCluely-CN`，自动建快捷方式，无需额外 DLL，可从「设置 → 应用」卸载。

### B. 免安装 zip

`OpenCluely-CN_*_windows-x64.zip`，解压即用：

```
OpenCluely-CN-2.0.3-cn.4/
├── opencluely.exe                   主程序
├── WebView2Loader.dll               WebView2 加载器
├── libstdc++-6.dll                  MinGW 运行库
├── libwinpthread-1.dll              MinGW 运行库
├── libgcc_s_seh-1.dll               MinGW 运行库
├── onnxruntime.dll                  X-ASR 推理运行时
├── onnxruntime_providers_shared.dll X-ASR 推理运行时
├── sherpa-onnx-c-api.dll            sherpa-onnx 运行时
├── sherpa-onnx-cxx-api.dll          sherpa-onnx 运行时
├── README.md / README-zh.txt
├── docs/x-asr-streaming.md / docs/local-speech-optimization.md
├── CHANGELOG.md
└── LICENSE / NOTICE / MODIFICATIONS.md
```

1. 解压到任意目录（路径建议不含中文），**exe 与同目录的运行时 DLL 必须放在一起**
2. 双击 `opencluely.exe`，首次进入中文引导页
3. 按 `Ctrl+,` 打开设置 → **AI 模型** → 填入自己的 API 密钥（OpenAI / Claude / Gemini / DeepSeek / Groq / OpenRouter / 本地 Ollama）
4. 设置 → **音频与 Whisper** → 语音识别引擎选 **X-ASR 流式识别（中英双语 · 极速）**，下载约 162 MB 模型；也可以继续用本地 Whisper 或云端引擎

> 程序未签名，SmartScreen / 360 可能提示“未知发布者”，选择「仍要运行」。
> 缺少任一 DLL 会报 `找不到 xxx.dll`，这是 MinGW 运行库，不是病毒；不想管 DLL 就用安装包。

> **两个包的区别**：安装包是 CI 的 MSVC 构建（纯 CPU，无 Vulkan）；zip 是本机 MinGW 构建，**内置 Vulkan 后端**，
> 支持 Vulkan 的显卡（本机 RTX 3060 Laptop 实测）上 Whisper 推理约 7–11 倍。两个包都包含 X-ASR 流式引擎
> （CPU 2 线程）与相同汉化；只想要标准安装体验用安装包，想在本地 Whisper 上也更快用 zip。

## ⌨️ 常用快捷键

| 快捷键 | 作用 |
| :-- | :-- |
| `Ctrl+Shift+S` | 整屏截图并作答 |
| `Ctrl+Shift+A` | 框选区域截图 |
| `Alt+R` | 实时语音聆听 / 麦克风输入 |
| `Ctrl+Shift+C` | 打开答案与对话窗口 |
| `Ctrl+,` | 设置与 API 密钥 |
| `Alt+A` | 点击穿透（穿过浮窗点下面的按钮） |
| `Ctrl+Shift+V` | 隐藏浮窗 |
| `Ctrl+Alt+Q` | 紧急清除 |

## 🖥 运行要求

- Windows 10 2004+ / Windows 11（屏幕共享隐身依赖 `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`）
- WebView2 运行时（Win11 自带；Win10 缺失时装 Evergreen Runtime）
- 一个可用的模型 API Key，或本地 Ollama

## 🔨 从源码构建

### 方式一：MSVC（官方路线）

```powershell
npm install
npm run build
npx tauri build --bundles nsis
```

需要 Rust stable、Visual Studio 2022 Build Tools（C++ 桌面开发）与 LLVM。

想启用 Vulkan GPU 后端可另加 `--features tauri/custom-protocol,vulkan`、安装 Vulkan SDK 并做
少量 whisper-rs-sys 本机构建修补，详见[本地语音识别优化实录](docs/local-speech-optimization.md)。
X-ASR 依赖的 sherpa-onnx 在不带额外 feature 时由 crate `build.rs` 自动下载 MSVC 静态库；
想强制走动态库或自定义库目录见 [X-ASR 文档](docs/x-asr-streaming.md)。

### 方式二：免管理员 GNU 工具链（本仓库实测）

没有管理员权限时可用 rustup 用户级安装 + [winlibs](https://winlibs.com/) MinGW-w64，目标 `x86_64-pc-windows-gnu`：

```powershell
npm install
npm run build
cargo build --release --features tauri/custom-protocol,sherpa-shared
```

两条命令的坑：

- 必须带 `--features tauri/custom-protocol`，否则程序去连 `localhost:1420`，表现为白屏 + `ERR_CONNECTION_REFUSED`
- 必须先把 `npm run build` 产出的 `dist/` 编进去，前端是**编译期嵌入**的
- 本机 MinGW 下 X-ASR 需要加 `sherpa-shared`（或自行处理 sherpa-onnx 默认静态库），并设置
  `SHERPA_ONNX_LIB_DIR` 指向官方 Windows shared 包的 `lib` 目录（见 [X-ASR 文档](docs/x-asr-streaming.md)）；
  zip 包实际构建命令还带 `vulkan`：`--features tauri/custom-protocol,vulkan,sherpa-shared`

GNU 目标另有三处上游兼容问题（详见 [MODIFICATIONS.md](MODIFICATIONS.md)）：

1. `whisper-rs-sys` 的 `build.rs` 对 Windows 无条件传 `/utf-8`（MSVC 专有），MinGW 下需加 `target_env == "msvc"` 判断
2. 预生成 `bindings.rs` 含 glibc 尺寸断言，MinGW 下触发 `attempt to compute 12_usize - 16_usize`，需删除这些 `const _: () = {...}` 块
3. MinGW 产出 `ggml.a` 无 `lib` 前缀，需补 `libggml*.a` 别名

启用 `vulkan` 后还有额外的上游 shader/绑定生成问题，同样记录在[本地语音识别优化实录](docs/local-speech-optimization.md)。

## 🗂 项目结构

```
src/                  Svelte 5 前端（windows/ 各浮窗，lib/ 逻辑与汉化层）
src-tauri/            Rust 后端（窗口、Whisper、截图、自动输入）
  src/platform/       Windows / macOS 平台层（隐身、置顶、点击穿透）
docs/banner.svg       README 头图
docs/local-speech-optimization.md  本地语音识别优化实录（参数、基准、构建细节）
docs/x-asr-streaming.md            X-ASR 流式中英双语引擎实录（模型、链路、基准）
docs/sensevoice-comparison.md     SenseVoice-small 同批对比（为什么继续用 X-ASR 480 ms）
docs/window-resize.md             答案窗口拖拽缩放与尺寸记忆（热区、实现、实机验证）
src-tauri/examples/stt_bench.rs    Whisper 离线基准（2–10 秒切片）
src-tauri/src/stt/xasr.rs          X-ASR 流式引擎（sherpa-onnx）
src/lib/windowResize.ts           答案窗口自绘缩放热区 / 光标 / 尺寸记忆
MODIFICATIONS.md      逐文件改动清单（Apache-2.0 §4(b)）
NOTICE                上游归属声明
CHANGELOG.md          版本记录
```

## ❓ FAQ

**Q：这个版本会不会偷偷上传我的数据？**
不会改变上游的数据流向：API Key 存在本地，请求直接发往你自己选的模型服务商；屏幕内容只在触发截图/语音时采集。

**Q：能不能和官方英文版一起装？**
可以。`identifier` 不同，配置目录独立；快捷方式与卸载项也分开。

**Q：为什么同时提供 zip 和安装包？**
安装包是 MSVC 构建（与上游官方一致、本地 Whisper 走 CPU）；zip 是本机免管理员权限用 MinGW 构建的产物，
额外带 Vulkan GPU 后端（Whisper 推理约 7–11 倍）。两个包都内置 X-ASR 流式中英双语引擎（CPU），汉化与其余功能相同。

**Q：哪个本地语音引擎更好？**
要边听边出字幕、中英混说更准，选 v2.0.3-cn.3 的 **X-ASR 480 ms 流式识别**（需下载约 162 MB 模型，CPU 2 线程）；
要纯离线 Whisper + Vulkan 的成熟路线，保留「本地 Whisper」即可。两者可在设置里随时切换，详见
[X-ASR 流式双语语音识别实录](docs/x-asr-streaming.md)。

**Q：SenseVoice 更快吗？为什么没换成它？**
同一批 24 条测试里 SenseVoice-small int8（CPU 2 线程）整段纯解码 RTF 0.109，确实略快于 X-ASR 的
0.155；但它是**非流式整段离线模型**：说话时没有实时字幕，要等整句说完再约 0.6 s 才出字，且混合句
CER 3.59% 高于 X-ASR 的 1.91%。实时跟上面试官说话的需求下继续保留 **X-ASR 480 ms**；数据见
[SenseVoice-small 对比实录](docs/sensevoice-comparison.md)。

**Q：实时聆听时一直没有字幕？**
先检查 Windows 系统主音量。X-ASR 默认走「扬声器回放（loopback）」，采集的是系统正在播放的声音；
实测主音量只有 1%（并未静音）时 VAD 会把所有声音当静音，TTS/面试官语音都不会转写。调到正常音量
（实测 60%）立即恢复。另请确认设置里的音频来源正确、日志有 `live audio listening started`。

**Q：界面里还有英文？**
技术日志正文、模型名、代码块刻意保留英文；若发现其他漏翻，欢迎提 [Issue](https://github.com/aliang621z/OpenCluely-CN/issues) 并附截图。

## 🙏 上游与致谢

| | 地址 |
| :-- | :-- |
| 原项目（英文版） | <https://github.com/TechyCSR/OpenCluely> |
| 原作者 | [@TechyCSR](https://github.com/TechyCSR) |
| 上游问题反馈 | <https://github.com/TechyCSR/OpenCluely/issues> |
| 本汉化版问题反馈 | <https://github.com/aliang621z/OpenCluely-CN/issues> |
| X-ASR 模型（Apache-2.0） | <https://github.com/Gilgamesh-J/X-ASR> |
| sherpa-onnx / ONNX Runtime | <https://github.com/k2-fsa/sherpa-onnx> / <https://github.com/microsoft/onnxruntime> |

界面汉化未改动上游业务逻辑；本地语音部分是本仓库在 MIT/Apache-2.0 生态内的独立优化。上游的核心能力与
所有功劳归于原作者及其贡献者，本仓库提供中文适配与体验优化。

## 📄 许可证

沿用上游 **Apache License 2.0**，全文见 [LICENSE](LICENSE)。

- 可自由使用、修改、再分发（含商用）
- 再分发时请保留 `LICENSE`、`NOTICE`、`MODIFICATIONS.md`
- 原项目版权归 TechyCSR 及其贡献者；中文版改动版权归 aliang621z
- X-ASR 模型与 sherpa-onnx 为 Apache-2.0；ONNX Runtime 为 MIT，详见 `NOTICE`
- 本项目**不授予**上游名称与商标的任何权利

## ⚠️ 免责声明

软件按 **AS IS** 提供，不附带任何担保。它用于屏幕内容理解与辅助输入，**是否允许在面试、考试、受监管会议等场景使用，取决于你所在平台与雇主的规则**，使用者自行承担全部后果。

<div align="center">
<sub>Made with ❤️ for Chinese users · Powered by Tauri v2 + Rust + Svelte 5</sub>
</div>

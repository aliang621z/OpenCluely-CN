# OpenCluely-CN

**OpenCluely 的非官方简体中文版。**

原项目：[TechyCSR/OpenCluely](https://github.com/TechyCSR/OpenCluely)（Apache-2.0，1.2k+ star）
上游为纯英文界面，本项目在不改动核心逻辑的前提下补上了完整的中文化层，并重新编译为 Windows 可执行文件。

> 本项目与原作者 **TechyCSR 无任何关联**，不代表、也不受其背书。名称中的 `OpenCluely` 仅用于说明来源（nominal use）。

<p align="center">
  <b>Windows 11 x64</b> · Tauri v2 · Rust · Svelte 5 · 运行时 DOM 汉化 · 单文件分发
</p>

---

## 这是什么

一个常驻桌面、屏幕共享时不可见的实时问答助手：捕获屏幕内容或语音，交给多家大模型（Gemini / OpenAI / Groq / OpenRouter / 本地 Ollama）实时给出回答，可选自动把答案逐字键入到目标窗口。

原版功能一个不少，界面全部中文。

## 相比上游改了什么

| 范围 | 说明 |
| :-- | :-- |
| **界面汉化** | 引导页、设置六个标签、工具栏全部悬浮提示、答案与对话窗口、动态数字文案，约 380 条词条 + 18 条正则 |
| **汉化实现** | 运行时 DOM 翻译层（`src/lib/zh-localize.ts`），不改模板、不破坏测试；AI 输出的代码块保持英文 |
| **产品标识** | `productName` / `identifier` / `publisher` / `copyright` 改为本仓库，避免与官方版共用应用数据目录 |
| **更新检查** | 仓库 API 指向上游改为本仓库，不会把你"更新"回英文版 |
| **文档** | 本 README、`NOTICE`、`CHANGELOG.md`、`MODIFICATIONS.md` |

逐文件改动清单见 [MODIFICATIONS.md](MODIFICATIONS.md)（Apache-2.0 §4(b) 要求）。

## 下载

前往 [Releases](https://github.com/aliang621z/OpenCluely-CN/releases) 下载最新中文版压缩包，解压后**整个目录**一起运行：

```
opencluely.exe
WebView2Loader.dll
libstdc++-6.dll
libwinpthread-1.dll
libgcc_s_seh-1.dll
```

> 4 个 DLL 是 MinGW 运行库与 WebView2 加载器，**必须与 exe 同目录**，缺一个会提示"找不到 xxx.dll"。

首次启动是中文引导页，按 `Ctrl+,` 打开设置，在 **AI 模型** 页填入 API 密钥即可使用。

## 从源码构建

### 方式一：MSVC（官方推荐）

```powershell
npm install
npm run build
npx tauri build --bundles nsis
```

需要 Rust stable 与 Visual Studio 2022 Build Tools（C++ 桌面开发）+ LLVM。

### 方式二：免管理员 GNU 工具链（本项目实测路径）

本机没有提权条件，改用 winlibs MinGW-w64 + rustup 用户级安装，目标 `x86_64-pc-windows-gnu`：

```powershell
# 依赖：rustc >= 1.92、gcc 16+ (UCRT posix-seh)、CMake 4、Ninja
npm install
npm run build
cargo build --release --features tauri/custom-protocol
```

直接 `cargo build` 而不带 `custom-protocol` feature，会去连 `localhost:1420`，表现为白屏 + `ERR_CONNECTION_REFUSED`。

GNU 目标下需要处理三个上游兼容问题：

1. `whisper-rs-sys` 的 `build.rs` 对 Windows 无条件传 `/utf-8`（MSVC 专有），MinGW 下需加 `target_env = "msvc"` 判断
2. 预生成的 `bindings.rs` 按 glibc 布局写了尺寸断言，MinGW 下触发 `attempt to compute 12_usize - 16_usize`，需删除这些 `const _: () = { ... }` 断言块
3. MinGW 产出 `ggml.a` 无 `lib` 前缀，需补 `libggml*.a` 别名或 `cargo:rustc-link-search`

## 许可证

本项目沿用上游 **Apache License 2.0**，全文见 [LICENSE](LICENSE)。

- 你可以自由使用、修改、再分发，包括商用
- 再分发时请保留 `LICENSE` 与本仓库的 `NOTICE`、`MODIFICATIONS.md`
- 原项目版权归 TechyCSR 及其贡献者；中文版改动版权归 aliang621z

## 免责声明

本项目按 **AS IS** 提供，不附带任何担保。软件用于屏幕内容理解与辅助输入，**是否允许在特定场景（包括面试、考试、受监管的会议）使用，取决于你所在平台与雇主的规则**。使用者自行承担全部后果，作者不承担任何责任。

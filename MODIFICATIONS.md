# 修改清单（Apache-2.0 §4(b)）

本仓库基于 [TechyCSR/OpenCluely](https://github.com/TechyCSR/OpenCluely) v2.0.3（commit 对应 2.0.3 release 源码）。

以下文件相对上游有改动，改动处均已加 `Modified for OpenCluely-CN` 标记或整文件重写。

## 新增文件

| 文件 | 说明 |
| :-- | :-- |
| `src/lib/zh.ts` | 中文词典（约 380 条）与 18 条正则规则，`translate()` 先匹配正则再查词典 |
| `src/lib/zh-localize.ts` | 运行时 DOM 汉化层：TreeWalker 遍历文本节点与 `placeholder/title/aria-label/alt`，MutationObserver 增量翻译 |
| `NOTICE` | 上游归属声明（Apache-2.0 §4(d)） |
| `MODIFICATIONS.md` | 本文件 |
| `CHANGELOG.md` | 版本记录 |
| `.gitattributes` | 行尾与二进制文件规范化 |
| `docs/banner.svg` | README 头图（自绘，无第三方素材） |

## 修改文件

| 文件 | 改动 |
| :-- | :-- |
| `src/main.ts` | 在 `mount()` 前调用 `installZh()` |
| `src/windows/SettingsDrawer.svelte` | 指南页 6 条 `<li>` 被 `<strong>/<em>/<kbd>` 切碎，无法整句替换，改为中文整句（第 1203–1208 行附近） |
| `src-tauri/tauri.conf.json` | `productName` → `OpenCluely-CN`；`identifier` → `io.github.aliang621z.opencluelycn`；`publisher` → `aliang621z`；`copyright` 由错误的 `MIT License - TechyCSR` 更正为 `Apache License 2.0 - aliang621z (based on OpenCluely by TechyCSR)`；5 个窗口 `title` 中文化（`终端 / 答案 / 截图 / 设置 / 引导`） |
| `src-tauri/src/lib.rs` | `GITHUB_REPO_API` / `GITHUB_RELEASES_API` / `repo_url` 改指本仓库；`User-Agent` 改为 `OpenCluely-CN-App`（第 134–157、195 行附近） |
| `package.json` | `name` → `opencluely-cn`；补充 `description` / `license` / `author` / `repository` |
| `README.md` | 整文件重写 |

## 未改动的部分

核心采集、推理、输入注入、快捷键、Tauri 后端逻辑均未改动，与上游 2.0.3 一致（除上述仓库地址与标识）。

## 已知问题

- 汉化依赖英文字符串精确匹配，上游若修改文案，对应条目会静默回退英文
- `RULES` / `DICT` 暂无单元测试覆盖
- 简历面板、代码片段侧栏、截图题目流的英文覆盖率未逐一验证
- 技术日志正文与 `ALL/ERROR/WARN/INFO` 日志级别筛选有意保留英文（与 `[INFO]` 等日志前缀一致）

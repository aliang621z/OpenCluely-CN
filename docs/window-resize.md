# 答案窗口自由拖拽缩放与尺寸记忆（v2.0.3-cn.4）

## 问题

答案窗口使用 `decorations: false` + `transparent: true` 的无边框配置，Tauri 2 原生
只保留约 **5 个物理像素**的可缩放边框（150% 缩放下约 3.3 CSS 像素），在深色界面上几乎
摸不到；用户反馈「拉不动、不知道怎么放大」。

## 实现

- 新增纯 TS 模块 `src/lib/windowResize.ts`：
  - **命中区**：左右/下边 `32 CSS px`、上边 `8 CSS px`、四角 `48×48 CSS px` 优先；
    仍保留原生最小尺寸 520×280。以 760×480 逻辑尺寸、150% 缩放估算，新版命中面积
    **60,352 CSS px²**，旧原生框约 **8,222 CSS px²**，约 **7.34 倍**（单元测试断言 ≥6×）。
  - **方向**：`resizeDirectionAt(x, y, width, height)` 返回 Tauri 的 `ResizeDirection`
    (`East/West/North/South/NorthEast/...`)；`resizeCursorFor()` 给出对应 `ew/ns/nesw/nwse-resize` 光标。
  - **入口**：`handleWindowResizePointerDown(event, width, height)` 挂在 `AnswerDeck.svelte`
    的 `.hud-surface` 上（捕获阶段 `onpointerdowncapture`）；只处理左键，遇到
    `isInteractiveDragTarget()` 的按钮/输入框等控件直接放行，命中边缘时
    `preventDefault + stopPropagation`，调用 `getCurrentWindow().startResizeDragging(direction)`。
  - **尺寸记忆**：`localStorage` 键 `opencluely.answer-window-size.v1`，`resize` 事件 160ms
    debounce 后写入；启动 `onMount` 时用 `LogicalSize` 恢复。合法范围 520×280 至 4096×2560，
    与当前尺寸差 <2px 不重复设置。右下角加了 `aria-hidden` 的握把视觉提示（`pointer-events-none`）。
- `src-tauri/capabilities/default.json` 增加 `core:window:allow-start-resize-dragging` 与
  `core:window:allow-set-size`（此前 ACL 没有这两条，调用会被拒绝）；`core:path:default` 等不变。
- 拖动仍是 Tauri 原生 `startResizeDragging`（系统进入尺寸拖动循环），不自造窗口几何；
  缩放过程中的位置/最小宽高/DPI 换算交给系统处理。

## 验证

- 单元测试 `src/lib/windowResize.test.ts`：7 个用例覆盖方向/角落/光标、面积 ≥6×、捕获阶段
  抑制点击、控件放行与右键忽略、存储容错与上下限；`npm test` 全量 8 个测试文件 **41 通过**，
  `npm run check` **0 errors / 0 warnings**，`npm run build` 通过。
- 实机（WebView2 + 远程调试端口 9223）：答案窗先由 pill 打开，CDP 读数为 836×480。
  用真实的 user32 慢速鼠标事件从左侧边缘拖拽（物理 668→620 px），
  `innerWidth` 836→**868**、`screenX` 435→403（中心基本不动），localStorage 写入
  `{"width":868,"height":480}`；再从右下角拖 (1895,813)→(1925,833)，变成
  **888×494**，localStorage `{"width":888,"height":494}`，hover 光标 `nwse-resize`。
  重启后 `onMount` 读取并恢复上次尺寸（早前 836×480 与最终 888×494 都已实测恢复）。
- 调试提示：`startResizeDragging` 依赖窗口线程走系统尺寸拖动循环。自动化若在几毫秒内
  pointerdown→pointerup，Windows 还没进入循环就结束，看起来像「没反应」（不是功能故障）；
  需要按住 >200ms、分步移动 ~500ms、稍候释放。
- 构建产物：`opencluely.exe` 86,159,114 字节，SHA-256
  `FABCE80A...`（2026-12-20 00:56），已部署到 `D:\OpenCluely\opencluely.exe`。

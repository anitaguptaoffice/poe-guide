# PoE Overlay App

Windows 桌面悬浮窗工具，用于在《流放之路》开荒时显示当前攻略步骤，并通过 `PageUp` / `PageDown` 切换进度。

## 当前状态

- 已完成攻略 JSON 解析与校验
- 已完成初始化窗口
- 已完成 overlay 页面和双窗口切换骨架
- 已完成步骤状态管理与边界不循环逻辑
- 已完成 Windows 热键运行时骨架
- 已在当前 mac 环境通过 `cargo test` 和 `npm run build`

## 当前限制

以下内容已写代码骨架，但尚未在 Windows 实机验证：

- `PageUp` / `PageDown` 全局热键
- 透明置顶浮窗在无边框全屏游戏上的实际表现
- 最终关闭行为与窗口体验

## 开发分支

当前工作分支：

- `codex/poe-overlay-app`

## 在 Windows 上继续

1. 切换到 `codex/poe-overlay-app`
2. 安装 Rust、Node.js、Tauri 所需环境
3. 运行 `npm install`
4. 运行 `cargo test`
5. 运行 `npm run tauri dev`
6. 在 Windows 实机验证透明窗、置顶和全局热键

## 关键文件

- `src-tauri/src/guide.rs`
- `src-tauri/src/state/mod.rs`
- `src-tauri/src/commands/mod.rs`
- `src-tauri/src/windows/mod.rs`
- `src/init.ts`
- `src/overlay.ts`

# Embedded Guide And Adaptive Overlay Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 将攻略 JSON 编译进程序、移除初始化页加载栏，并把 Overlay 长文本布局改成先增宽再增高最后缩字号的稳定策略。

**Architecture:** Rust 侧新增内嵌攻略加载入口，`AppStore` 启动后直接持有默认攻略，前端初始化页改为直接请求内嵌攻略摘要。Overlay 的尺寸计算从“固定宽度 + 缩字号”改成三阶段自适应：默认尺寸尝试、增宽、增高、最后缩字号，并显式为底部操作区保留空间。

**Tech Stack:** Rust, Tauri 2, TypeScript, Vite, node:test

---

## Chunk 1: 内嵌 Guide 数据

### Task 1: Rust 内嵌攻略加载入口

**Files:**
- Modify: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src-tauri\src\guide.rs`
- Test: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src-tauri\src\guide.rs`

- [ ] **Step 1: 写失败测试，证明可以解析内嵌 guide**

在 `guide.rs` 测试模块新增测试，调用新的内嵌加载函数并断言：
- title 非空
- 至少有一个 chapter
- 至少有一个长步骤文本

- [ ] **Step 2: 运行测试确认失败**

Run: `cargo test guide::tests::loads_embedded_guide_json`
Expected: FAIL，因为函数尚不存在

- [ ] **Step 3: 写最小实现**

在 `guide.rs` 中：
- 增加 `const EMBEDDED_GUIDE_JSON: &str = include_str!(...)`
- 提供 `load_embedded_guide()` 入口
- 复用现有 JSON 校验逻辑，避免双份解析逻辑

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test guide::tests::loads_embedded_guide_json`
Expected: PASS

### Task 2: AppStore 改为默认持有内嵌攻略

**Files:**
- Modify: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src-tauri\src\commands\mod.rs`
- Modify: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src-tauri\src\lib.rs`
- Test: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src-tauri\src\commands\mod.rs`

- [ ] **Step 1: 写失败测试，证明 UI 可直接读取内嵌攻略摘要**

新增测试，创建 `AppStore::new()` 后不加载路径，直接请求摘要并断言章节和步骤存在。

- [ ] **Step 2: 运行测试确认失败**

Run: `cargo test commands::tests::returns_embedded_guide_metadata_for_the_ui`
Expected: FAIL，因为当前 `AppStore` 默认没有 guide

- [ ] **Step 3: 写最小实现**

在 `commands/mod.rs` 中：
- `AppStore::new()` 初始化时加载内嵌攻略
- 新增读取默认摘要的方法
- 删除运行时路径解析依赖链

在 `lib.rs` 中：
- 保持命令注册，但准备切换前端调用方式

- [ ] **Step 4: 运行测试确认通过**

Run: `cargo test commands::tests::returns_embedded_guide_metadata_for_the_ui`
Expected: PASS

## Chunk 2: 初始化页去掉加载栏

### Task 3: 前端初始化页直接读取内嵌攻略

**Files:**
- Modify: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src\init.ts`
- Modify: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src\init.css`
- Test: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src-tauri\src\commands\mod.rs`

- [ ] **Step 1: 先删交互依赖清单**

从 `init.ts` 标记以下待删除内容：
- 路径输入框
- 加载按钮
- `loadGuide(path)` 参数依赖
- 加载失败文案的运行时路径语义

- [ ] **Step 2: 写最小实现**

在 `init.ts` 中：
- 初始化时直接调用新的内嵌摘要命令
- 保留章节、步骤和详情联动
- 保留确认起点逻辑

在 `init.css` 中：
- 删除加载栏相关布局
- 维持三栏和内部滚动

- [ ] **Step 3: 运行构建验证**

Run: `npm.cmd run build`
Expected: PASS

## Chunk 3: Overlay 长文本三阶段自适应

### Task 4: 补前端回归测试，锁定尺寸策略

**Files:**
- Modify: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src\overlay-behavior.test.mjs`
- Modify: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src\overlay-behavior.js`
- Modify: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src\overlay-behavior.d.ts`

- [ ] **Step 1: 写失败测试**

增加以下测试：
- 长文本时先增加宽度
- 宽度到上限后再增加高度
- 宽高都到上限后才触发字号缩小
- 底部保留区不会被正文侵占

- [ ] **Step 2: 运行测试确认失败**

Run: `node --test src\overlay-behavior.test.mjs`
Expected: FAIL，因为当前 helper 还没有三阶段策略

- [ ] **Step 3: 写最小实现**

在 `overlay-behavior.js` 中引入显式布局决策 helper，输入文本测量值和尺寸上限，输出：
- width
- height
- fontSize
- reservedFooterVisible

- [ ] **Step 4: 运行测试确认通过**

Run: `node --test src\overlay-behavior.test.mjs`
Expected: PASS

### Task 5: Overlay 页面接入三阶段策略

**Files:**
- Modify: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src\overlay.ts`
- Modify: `C:\Users\allyin\Downloads\poe-guide-codex-poe-overlay-app-clean\src\overlay.css`

- [ ] **Step 1: 写最小实现**

在 `overlay.ts` 中：
- 默认尺寸尝试
- 宽度递增测量
- 高度递增测量
- 最后才降字号
- 结果写回窗口大小

在 `overlay.css` 中：
- 支持更宽面板
- 维持按钮区和状态栏固定可见

- [ ] **Step 2: 运行前端构建**

Run: `npm.cmd run build`
Expected: PASS

## Chunk 4: 总体验证

### Task 6: 运行完整验证

**Files:**
- No code changes required

- [ ] **Step 1: 跑前端回归**

Run: `node --test src\overlay-behavior.test.mjs`
Expected: PASS

- [ ] **Step 2: 跑 Rust 测试**

Run: `cargo test`
Expected: PASS

- [ ] **Step 3: 跑打包前构建**

Run: `npm.cmd run build`
Expected: PASS

- [ ] **Step 4: 启动 Tauri 开发环境**

Run: `npm.cmd run tauri dev`
Expected: 主窗口和 overlay 可启动，初始化页无加载栏，长文本时 overlay 自动变宽

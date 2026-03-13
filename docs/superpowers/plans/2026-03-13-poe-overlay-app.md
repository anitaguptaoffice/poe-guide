# PoE Overlay App Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Windows-only Tauri desktop app that loads a structured PoE campaign JSON file, lets the user choose a chapter and step, and then shows a transparent always-on-top overlay navigable with global `PageUp` / `PageDown`.

**Architecture:** Use Tauri 2 with a minimal vanilla HTML/CSS/TypeScript frontend and a Rust backend. Keep guide parsing and step navigation in pure Rust with unit tests, expose commands to the frontend for data loading and state transitions, and implement Windows-only overlay behaviors plus global hotkeys in a dedicated native module.

**Tech Stack:** Rust, Tauri 2, TypeScript, Vite, serde, Windows API bindings

---

## Chunk 1: Scaffold And Data Layer

### Task 1: Create the app skeleton

**Files:**
- Create: `package.json`
- Create: `tsconfig.json`
- Create: `vite.config.ts`
- Create: `src/index.html`
- Create: `src/init.ts`
- Create: `src/init.css`
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/lib.rs`
- Create: `src-tauri/src/commands/mod.rs`
- Create: `src-tauri/src/state/mod.rs`
- Create: `src-tauri/src/windows/mod.rs`

- [ ] **Step 1: Write the failing baseline test target**

Create `src-tauri/src/lib.rs` with a placeholder test module that imports the planned state API but references a function that does not exist yet, such as `load_guide_from_path`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test`
Expected: FAIL because `load_guide_from_path` or its module is undefined.

- [ ] **Step 3: Write minimal Rust module structure**

Add empty module declarations and the smallest compileable shell for commands, state, and windows modules so the crate layout exists.

- [ ] **Step 4: Run test to verify the failure moved to missing implementation details**

Run: `cargo test`
Expected: FAIL in the targeted missing behavior, not because of missing files.

- [ ] **Step 5: Add frontend scaffold**

Create minimal Vite + TypeScript files for the initialization window. Keep the UI static for now.

- [ ] **Step 6: Commit**

```bash
git add package.json tsconfig.json vite.config.ts src src-tauri
git commit -m "chore: scaffold tauri overlay app"
```

### Task 2: Implement guide JSON parsing

**Files:**
- Modify: `src-tauri/src/lib.rs`
- Create: `src-tauri/src/guide.rs`
- Test: `src-tauri/src/guide.rs`

- [ ] **Step 1: Write the failing parsing tests**

Add unit tests for:
- valid guide JSON loads title, chapters, and steps
- missing `chapters` fails with a useful error
- empty `steps` array is detected

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test guide::tests`
Expected: FAIL because parsing and validation are not implemented.

- [ ] **Step 3: Write minimal implementation**

Implement serializable structs:

```rust
pub struct GuideFile {
    pub title: String,
    pub chapters: Vec<GuideChapter>,
}

pub struct GuideChapter {
    pub id: String,
    pub name: String,
    pub steps: Vec<String>,
}
```

Add `load_guide_from_path(path: &Path) -> Result<GuideFile, GuideError>` and validate non-empty chapters / steps.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test guide::tests`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/lib.rs src-tauri/src/guide.rs
git commit -m "feat: add guide file parsing"
```

### Task 3: Implement in-memory overlay state

**Files:**
- Modify: `src-tauri/src/state/mod.rs`
- Modify: `src-tauri/src/lib.rs`
- Test: `src-tauri/src/state/mod.rs`

- [ ] **Step 1: Write the failing navigation tests**

Add tests for:
- selecting a chapter and step creates the correct current state
- `next_step` advances until the final step
- `previous_step` stops at the first step
- reaching boundaries does not wrap

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test state::tests`
Expected: FAIL because state transitions do not exist yet.

- [ ] **Step 3: Write minimal implementation**

Implement:

```rust
pub struct OverlayState {
    pub guide: GuideFile,
    pub chapter_index: usize,
    pub step_index: usize,
}
```

Expose `select`, `next_step`, `previous_step`, and `current_view_model`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test state::tests`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/state/mod.rs src-tauri/src/lib.rs
git commit -m "feat: add overlay navigation state"
```

## Chunk 2: Windows UI And Native Behavior

### Task 4: Build initialization window

**Files:**
- Modify: `src/index.html`
- Modify: `src/init.ts`
- Modify: `src/init.css`
- Modify: `src-tauri/src/commands/mod.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Write the failing command tests**

Add Rust tests around command handlers for:
- returning guide metadata for the UI
- accepting a valid chapter/step selection
- rejecting invalid indices

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test commands::tests`
Expected: FAIL because Tauri command handlers are not implemented.

- [ ] **Step 3: Write minimal backend implementation**

Expose Tauri commands:
- `load_guide`
- `select_start_step`
- `get_current_step`

- [ ] **Step 4: Write minimal frontend implementation**

Render chapter list, step list, and a confirm button. Wire the button to `select_start_step`.

- [ ] **Step 5: Run tests to verify backend passes**

Run: `cargo test commands::tests`
Expected: PASS

- [ ] **Step 6: Manual check**

Run: `npm install`
Run: `npm run tauri dev`
Expected: initialization window opens and can load a sample guide JSON.

- [ ] **Step 7: Commit**

```bash
git add src/index.html src/init.ts src/init.css src-tauri/src/commands/mod.rs src-tauri/src/lib.rs package.json
git commit -m "feat: add initialization window"
```

### Task 5: Build transparent overlay window

**Files:**
- Create: `src/overlay.html`
- Create: `src/overlay.ts`
- Create: `src/overlay.css`
- Modify: `src-tauri/tauri.conf.json`
- Modify: `src-tauri/src/main.rs`
- Modify: `src-tauri/src/windows/mod.rs`

- [ ] **Step 1: Write the failing window configuration test**

Add Rust tests for overlay window configuration data and the view model used by the overlay.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test windows::tests`
Expected: FAIL because overlay window setup does not exist.

- [ ] **Step 3: Write minimal implementation**

Create a second Tauri window for the overlay with:
- transparent background
- decorations disabled
- always-on-top enabled
- close button that exits the app

- [ ] **Step 4: Write minimal overlay frontend**

Display chapter name, `current / total`, and the current step text with a readable semi-transparent panel.

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test windows::tests`
Expected: PASS

- [ ] **Step 6: Manual check**

Run: `npm run tauri dev`
Expected: confirm in the init window hides it and opens the overlay window.

- [ ] **Step 7: Commit**

```bash
git add src/overlay.html src/overlay.ts src/overlay.css src-tauri/tauri.conf.json src-tauri/src/main.rs src-tauri/src/windows/mod.rs
git commit -m "feat: add overlay window"
```

### Task 6: Implement Windows global hotkeys

**Files:**
- Modify: `src-tauri/src/windows/mod.rs`
- Modify: `src-tauri/src/state/mod.rs`
- Modify: `src/overlay.ts`
- Test: `src-tauri/src/windows/mod.rs`

- [ ] **Step 1: Write the failing hotkey tests**

Add tests for:
- registering the hotkey abstraction returns success/failure cleanly
- `PageUp` maps to `previous_step`
- `PageDown` maps to `next_step`
- boundary navigation remains non-wrapping

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test windows::tests hotkey`
Expected: FAIL because the hotkey module is not implemented.

- [ ] **Step 3: Write minimal implementation**

Implement a Windows-only hotkey registration layer and emit overlay refresh events when navigation succeeds.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test windows::tests`
Expected: PASS

- [ ] **Step 5: Manual verification on Windows**

Run: `npm run tauri dev`
Expected: with the overlay window visible, `PageUp` / `PageDown` changes the displayed step even when another app has focus.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/windows/mod.rs src-tauri/src/state/mod.rs src/overlay.ts
git commit -m "feat: add global hotkey navigation"
```

### Task 7: Add sample guide JSON and final verification

**Files:**
- Create: `guide.sample.json`
- Modify: `README.md`

- [ ] **Step 1: Write the failing integration test**

Add a Rust test that loads `guide.sample.json`, selects a chapter/step, and verifies the overlay view model.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test integration`
Expected: FAIL because the sample file and integration path do not exist yet.

- [ ] **Step 3: Write minimal implementation**

Create a sample guide JSON derived from the existing walkthrough and add usage instructions to `README.md`.

- [ ] **Step 4: Run full verification**

Run: `cargo test`
Run: `npm run build`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add guide.sample.json README.md
git commit -m "docs: add usage guide and sample data"
```

Plan complete and saved to `docs/superpowers/plans/2026-03-13-poe-overlay-app.md`. Ready to execute.

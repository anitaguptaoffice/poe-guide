# Overlay Behavior Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Upgrade the Windows overlay from a prototype into a usable first-version panel with explicit status messaging, boundary feedback, and consistent exit behavior.

**Architecture:** Keep guide parsing and source-of-truth navigation state in Rust, but enrich navigation responses so the frontend can distinguish a real move from a boundary hit. Keep the frontend changes local to the overlay UI by adding a small transient UI state layer for status text and flash feedback rather than moving business state into TypeScript.

**Tech Stack:** Rust, Tauri 2, TypeScript, Vite, CSS

---

## File Structure

- Modify: `src-tauri/src/state/mod.rs`
  Responsibility: define navigation result semantics and state-layer tests for move vs. boundary outcomes.
- Modify: `src-tauri/src/commands/mod.rs`
  Responsibility: expose enriched navigation responses to the frontend and keep command-layer tests aligned with the new contract.
- Modify: `src-tauri/src/windows/mod.rs`
  Responsibility: emit overlay events with the new navigation payload shape and preserve exit behavior.
- Modify: `src-tauri/src/lib.rs`
  Responsibility: keep Tauri command wiring aligned after command contract changes.
- Modify: `src/overlay.ts`
  Responsibility: consume enriched navigation responses, manage transient UI status, and trigger boundary feedback.
- Modify: `src/overlay.css`
  Responsibility: style the status bar, error state, and boundary flash animation without redesigning the whole panel.
- Modify: `src/overlay.html`
  Responsibility: only if the overlay markup needs a dedicated status element or structure adjustment.

## Chunk 1: Navigation Semantics

### Task 1: Add explicit boundary-aware navigation results

**Files:**
- Modify: `src-tauri/src/state/mod.rs`
- Test: `src-tauri/src/state/mod.rs`

- [ ] **Step 1: Write the failing state tests**

Add tests covering:
- moving from step 0 to step 1 returns `Moved`
- trying to go previous at step 0 returns `AtFirstStep`
- trying to go next at the last step returns `AtLastStep`

Use exact assertions against a new result type, for example:

```rust
assert_eq!(state.previous_step().status, NavigationStatus::AtFirstStep);
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test state::tests`
Expected: FAIL because `NavigationStatus` / `NavigationResult` do not exist yet.

- [ ] **Step 3: Write minimal implementation**

In `src-tauri/src/state/mod.rs`, add:

```rust
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum NavigationStatus {
    Moved,
    AtFirstStep,
    AtLastStep,
}

#[derive(Clone, Debug, Serialize)]
pub struct NavigationResult {
    pub view: OverlayViewModel,
    pub status: NavigationStatus,
}
```

Change `next_step` and `previous_step` to return `NavigationResult` instead of `bool`, while keeping `current_view_model()` unchanged.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test state::tests`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/state/mod.rs
git commit -m "feat: add boundary-aware overlay navigation results"
```

### Task 2: Expose the new navigation contract through commands

**Files:**
- Modify: `src-tauri/src/commands/mod.rs`
- Modify: `src-tauri/src/lib.rs`
- Test: `src-tauri/src/commands/mod.rs`

- [ ] **Step 1: Write the failing command tests**

Add command-store tests for:
- `next_step()` returns `Moved` when navigation succeeds
- `previous_step()` returns `AtFirstStep` when already at the first item
- command responses still include the current `OverlayViewModel`

Example assertion:

```rust
assert_eq!(result.status, NavigationStatus::AtLastStep);
assert_eq!(result.view.step_index, 1);
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test commands::tests`
Expected: FAIL because command methods still return only `OverlayViewModel`.

- [ ] **Step 3: Write minimal implementation**

Update `AppStore::next_step` and `AppStore::previous_step` to return `NavigationResult`. Update Tauri commands to serialize `NavigationResult` to the frontend while leaving `get_current_step` and `select_start_step` as `OverlayViewModel`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test commands::tests`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/commands/mod.rs src-tauri/src/lib.rs
git commit -m "feat: expose overlay navigation status to the frontend"
```

## Chunk 2: Overlay UX

### Task 3: Add status bar and boundary feedback in the overlay UI

**Files:**
- Modify: `src/overlay.ts`
- Modify: `src/overlay.css`
- Modify: `src/overlay.html`

- [ ] **Step 1: Write the failing frontend behavior target**

Document the expected UI contract in a small testable helper inside `src/overlay.ts`, for example a pure function:

```ts
type OverlayUiStatus = "default" | "boundary-start" | "boundary-end" | "hotkey-error" | "command-error";

function statusMessageFor(kind: OverlayUiStatus): string {
  // ...
}
```

Add a minimal test file if the repo already has a lightweight path for TS tests; otherwise add a small pure helper and verify through build plus manual behavior in later steps.

- [ ] **Step 2: Run the verification command**

Run: `npm.cmd run build`
Expected: PASS before changes, confirming the frontend baseline is clean.

- [ ] **Step 3: Write minimal implementation**

In `src/overlay.ts`:
- consume `NavigationResult` from `previous_step` / `next_step`
- keep a transient UI state with:
  - `statusMessage`
  - `statusKind`
  - `isBoundaryFlashActive`
- show default status text when idle
- on `AtFirstStep` / `AtLastStep`, keep current content but show a short-lived boundary message and flash state
- on command failure, show an error message without clearing the current rendered step

In `src/overlay.css`:
- add a dedicated status text style
- add an error modifier
- add a short boundary flash animation for the panel

In `src/overlay.html` or injected markup:
- make sure the footer has distinct button and status areas

- [ ] **Step 4: Run build to verify it passes**

Run: `npm.cmd run build`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src/overlay.ts src/overlay.css src/overlay.html
git commit -m "feat: add overlay status bar and boundary feedback"
```

### Task 4: Make exit behavior explicit and consistent

**Files:**
- Modify: `src/overlay.ts`
- Modify: `src-tauri/src/windows/mod.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Write the failing behavior check**

Add a Rust-side expectation that overlay window close still exits the app, and a frontend-side change so the close button no longer depends on `window.close()` semantics alone.

If no direct Rust test harness exists for window close callbacks, document the contract with a focused unit around the event payload path and verify the actual close behavior manually.

- [ ] **Step 2: Run current verification**

Run: `cmd /c '"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul && cargo test windows::tests'`
Expected: PASS or no new coverage yet; this is the baseline before the change.

- [ ] **Step 3: Write minimal implementation**

Prefer a Tauri command or app-handle-driven exit path for the close button so frontend and native close behavior converge on the same program exit outcome.

Possible minimal shape:

```rust
#[tauri::command]
pub fn exit_app(app: tauri::AppHandle) {
    app.exit(0);
}
```

Then call `invoke("exit_app")` from the close button in `src/overlay.ts`.

- [ ] **Step 4: Run verification**

Run: `cmd /c '"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul && cargo test'`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src/overlay.ts src-tauri/src/lib.rs src-tauri/src/windows/mod.rs src-tauri/src/commands/mod.rs
git commit -m "feat: unify overlay exit behavior"
```

## Chunk 3: Full Verification

### Task 5: Run full regression and manual Windows checks

**Files:**
- Modify: `README.md` (only if user-facing behavior notes need updating)

- [ ] **Step 1: Run Rust verification**

Run: `cmd /c '"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul && cargo test'`
Expected: PASS

- [ ] **Step 2: Run frontend verification**

Run: `npm.cmd run build`
Expected: PASS

- [ ] **Step 3: Run Windows manual app verification**

Run: `cmd /c '"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul && npm.cmd run tauri dev'`

Verify:
- overlay footer shows default status text
- `上一条` on the first step shows `已到第一条` and flashes the panel
- `下一条` on the last step shows `已到最后一条` and flashes the panel
- normal navigation updates both content and progress
- close button exits the whole app

- [ ] **Step 4: Update docs if behavior text changed**

If needed, update `README.md` to mention:
- overlay close exits the app
- footer buttons are the fallback control path

- [ ] **Step 5: Commit**

```bash
git add README.md src src-tauri
git commit -m "docs: finalize overlay interaction behavior"
```

Plan complete and saved to `docs/superpowers/plans/2026-03-13-overlay-behavior.md`. Ready to execute?

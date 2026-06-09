# Layout And Drag Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Redesign the initialization page for readable step selection and make the overlay render long text without scrollbars while supporting drag movement.

**Architecture:** Keep business data unchanged, but enrich the frontend rendering model so the init window can show preview and detail panes from the same guide data. For the overlay, use measured DOM layout plus a small Rust command bridge for native window dragging, while preventing browser default page scrolling from competing with navigation keys.

**Tech Stack:** Rust, Tauri 2, TypeScript, Vite, CSS

---

## File Structure

- Modify: `src/init.ts`
  Responsibility: render three-column init UI, derive step previews, and sync current selection with the new detail pane.
- Modify: `src/init.css`
  Responsibility: lay out chapter / preview / detail columns and control preview truncation.
- Modify: `src/overlay.ts`
  Responsibility: prevent page scroll keys, measure content, compute adaptive overlay sizing, and request native drag start.
- Modify: `src/overlay.css`
  Responsibility: remove overflow, support adaptive text sizing, and define draggable/non-draggable regions.
- Modify: `src-tauri/src/commands/mod.rs`
  Responsibility: expose a drag-start command if needed for the overlay.
- Modify: `src-tauri/src/lib.rs`
  Responsibility: register any new Tauri command needed by overlay dragging.

## Chunk 1: Init Window Redesign

### Task 1: Add step preview and detail data flow to the init window

**Files:**
- Modify: `src/init.ts`

- [ ] **Step 1: Write the failing render target**

Add a small pure helper in `src/init.ts` that turns a full step string into a two-line preview-ready value, for example:

```ts
function previewTextFor(step: string): string {
  return step;
}
```

Use it in a small, directly verifiable path so `npm.cmd run build` will fail if the helper contract is incomplete or the new render code is inconsistent.

- [ ] **Step 2: Run the baseline build**

Run: `npm.cmd run build`
Expected: PASS before changes.

- [ ] **Step 3: Write minimal implementation**

Update `src/init.ts` to:
- keep selected chapter and selected step as before
- render a three-column panel
- show two-line step previews in the middle column
- show full selected step text in a right-side detail pane
- reset detail pane to the first step when chapter changes

- [ ] **Step 4: Run build to verify it passes**

Run: `npm.cmd run build`
Expected: PASS

## Chunk 2: Overlay Overflow Removal

### Task 2: Remove browser scrollbars and add adaptive text fitting

**Files:**
- Modify: `src/overlay.ts`
- Modify: `src/overlay.css`

- [ ] **Step 1: Write the failing layout target**

Introduce a small pure sizing helper in `src/overlay.ts`, for example:

```ts
function fontSizeForOverflow(isOverflowing: boolean, currentSize: number): number {
  return currentSize;
}
```

Use it as the single place to drive adaptive text sizing.

- [ ] **Step 2: Run the baseline build**

Run: `npm.cmd run build`
Expected: PASS before changes.

- [ ] **Step 3: Write minimal implementation**

Update `src/overlay.ts` and `src/overlay.css` to:
- set page/root overflow to hidden
- prevent `PageUp` / `PageDown` default browser scrolling
- measure rendered text after each step change
- increase panel height until a max height
- then reduce font size down to a minimum if needed
- keep content visible without scrollbars

- [ ] **Step 4: Run build to verify it passes**

Run: `npm.cmd run build`
Expected: PASS

## Chunk 3: Drag Behavior

### Task 3: Make the overlay draggable without breaking buttons

**Files:**
- Modify: `src/overlay.ts`
- Modify: `src/overlay.css`
- Modify: `src-tauri/src/commands/mod.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Write the failing verification target**

Define the intended drag interaction in code by marking the panel header/body container as draggable and buttons as non-draggable. If a Rust command is needed, add a focused compile-time path for it first so the build fails before implementation.

- [ ] **Step 2: Run Rust and frontend baselines**

Run: `cmd /c '"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul && cargo test'`
Run: `npm.cmd run build`
Expected: PASS before changes.

- [ ] **Step 3: Write minimal implementation**

Prefer native window dragging. Add the smallest command bridge needed, then:
- start drag from non-interactive overlay regions
- keep action buttons clickable
- avoid introducing a visible title bar

- [ ] **Step 4: Run verification**

Run: `cmd /c '"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul && cargo test'`
Run: `npm.cmd run build`
Expected: PASS

## Chunk 4: Manual Windows Validation

### Task 4: Verify the new UI flow on Windows

**Files:**
- Modify: `README.md` only if behavior notes need updating

- [ ] **Step 1: Start the app**

Run: `cmd /c '"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul && npm.cmd run tauri dev'`

- [ ] **Step 2: Verify init window behavior**

Confirm:
- chapter list remains readable
- step list shows preview lines instead of bare numbering
- detail pane shows the full selected step

- [ ] **Step 3: Verify overlay behavior**

Confirm:
- no horizontal or vertical browser scrollbars
- `PageUp` / `PageDown` no longer scroll the page
- step changes still work
- the overlay can be dragged

- [ ] **Step 4: Update docs if needed**

If needed, document:
- init window now uses chapter / preview / detail layout
- overlay long-text behavior is adaptive, not scroll-based

Plan complete and saved to `docs/superpowers/plans/2026-03-13-layout-and-drag.md`. Ready to execute?

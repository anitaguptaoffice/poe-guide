import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { formatStepTextToHtml } from "./overlay-behavior.js";
import "./overlay.css";

type OverlayViewModel = {
  chapter_name: string;
  step_text: string;
  step_index: number;
  total_steps: number;
};

type NavigationStatus = "Moved" | "AtFirstStep" | "AtLastStep";

type NavigationResult = {
  view: OverlayViewModel;
  status: NavigationStatus;
};

type OverlayUiStatus = "default" | "boundary-start" | "boundary-end" | "command-error";

const overlayWindow = getCurrentWindow();
const PANEL_WIDTH = 360;
const PANEL_HEIGHT = 250;
const STEP_FONT_SIZE = 18;
const EMPTY_TEXT = "请先在初始化窗口选择起始步骤。";

function statusMessageFor(kind: OverlayUiStatus): string {
  switch (kind) {
    case "boundary-start":
      return "已到第一条";
    case "boundary-end":
      return "已到最后一条";
    case "command-error":
      return "当前步骤加载失败";
    default:
      return "PageUp / PageDown 切换";
  }
}

const root = document.querySelector<HTMLDivElement>("#overlay-app");

if (!root) {
  throw new Error("Overlay root not found");
}

root.innerHTML = `
  <section id="overlay-panel" class="overlay-panel" data-tauri-drag-region>
    <div class="overlay-body">
      <div id="overlay-header" class="overlay-header">
        <div class="header-copy">
          <p id="chapter" class="chapter">未选择章节</p>
          <p id="progress" class="progress">0 / 0</p>
        </div>
        <button id="close-app" class="ghost-button no-drag" type="button">关闭</button>
      </div>
      <p id="step-text" class="step-text">${EMPTY_TEXT}</p>
    </div>
    <div class="footer">
      <div class="footer-actions">
        <button id="prev-step" class="ghost-button no-drag" type="button">上一条</button>
        <button id="next-step" class="ghost-button no-drag" type="button">下一条</button>
      </div>
      <span id="status-text" class="status-text" data-kind="info">PageUp / PageDown 切换</span>
    </div>
  </section>
`;

const panel = document.querySelector<HTMLDivElement>("#overlay-panel")!;
const chapter = document.querySelector<HTMLParagraphElement>("#chapter")!;
const progress = document.querySelector<HTMLParagraphElement>("#progress")!;
const stepText = document.querySelector<HTMLParagraphElement>("#step-text")!;
const closeButton = document.querySelector<HTMLButtonElement>("#close-app")!;
const prevButton = document.querySelector<HTMLButtonElement>("#prev-step")!;
const nextButton = document.querySelector<HTMLButtonElement>("#next-step")!;
const statusText = document.querySelector<HTMLSpanElement>("#status-text")!;

let statusTimer: number | null = null;
let refreshRetryTimer: number | null = null;

function setStatus(kind: OverlayUiStatus, sticky = false) {
  statusText.textContent = statusMessageFor(kind);
  statusText.dataset.kind = kind === "command-error" ? "error" : "info";

  if (statusTimer !== null) {
    window.clearTimeout(statusTimer);
    statusTimer = null;
  }

  if (!sticky && kind !== "default") {
    statusTimer = window.setTimeout(() => {
      setStatus("default", true);
    }, 1800);
  }
}

function scheduleRefreshRetry() {
  if (refreshRetryTimer !== null) {
    return;
  }

  refreshRetryTimer = window.setTimeout(() => {
    refreshRetryTimer = null;
    void refreshCurrent();
  }, 300);
}

function triggerBoundaryFlash() {
  panel.classList.remove("boundary-flash");
  void panel.offsetWidth;
  panel.classList.add("boundary-flash");
}

function fitOverlayLayout() {
  panel.style.width = `${PANEL_WIDTH}px`;
  panel.style.height = `${PANEL_HEIGHT}px`;
  stepText.style.fontSize = `${STEP_FONT_SIZE}px`;
  panel.classList.remove("compact");
}

function render(view: OverlayViewModel) {
  chapter.textContent = view.chapter_name;
  progress.textContent = `${view.step_index + 1} / ${view.total_steps}`;
  stepText.innerHTML = formatStepTextToHtml(view.step_text);
  fitOverlayLayout();
}

function renderEmptyState() {
  chapter.textContent = "未选择章节";
  progress.textContent = "0 / 0";
  stepText.textContent = EMPTY_TEXT;
  fitOverlayLayout();
}

function applyNavigationResult(result: NavigationResult) {
  render(result.view);

  if (result.status === "AtFirstStep") {
    setStatus("boundary-start");
    triggerBoundaryFlash();
    return;
  }

  if (result.status === "AtLastStep") {
    setStatus("boundary-end");
    triggerBoundaryFlash();
    return;
  }

  setStatus("default", true);
}

async function refreshCurrent() {
  try {
    const current = await invoke<OverlayViewModel>("get_current_step");
    if (refreshRetryTimer !== null) {
      window.clearTimeout(refreshRetryTimer);
      refreshRetryTimer = null;
    }
    render(current);
    setStatus("default", true);
  } catch {
    renderEmptyState();
    setStatus("command-error");
    scheduleRefreshRetry();
  }
}

document.addEventListener(
  "keydown",
  (event) => {
    if (event.key === "PageUp") {
      event.preventDefault();
      void invoke<NavigationResult>("previous_step")
        .then(applyNavigationResult)
        .catch(() => {
          setStatus("command-error");
        });
      return;
    }

    if (event.key === "PageDown") {
      event.preventDefault();
      void invoke<NavigationResult>("next_step")
        .then(applyNavigationResult)
        .catch(() => {
          setStatus("command-error");
        });
    }
  },
  { capture: true },
);

closeButton.addEventListener("click", async () => {
  await invoke("exit_app");
});

prevButton.addEventListener("click", async () => {
  try {
    const result = await invoke<NavigationResult>("previous_step");
    applyNavigationResult(result);
  } catch {
    setStatus("command-error");
  }
});

nextButton.addEventListener("click", async () => {
  try {
    const result = await invoke<NavigationResult>("next_step");
    applyNavigationResult(result);
  } catch {
    setStatus("command-error");
  }
});

void listen<NavigationResult>("overlay-step-changed", (event) => {
  applyNavigationResult(event.payload);
});

void overlayWindow.listen("tauri://focus", () => {
  void refreshCurrent();
});

document.addEventListener("visibilitychange", () => {
  if (!document.hidden) {
    void refreshCurrent();
  }
});

void refreshCurrent();

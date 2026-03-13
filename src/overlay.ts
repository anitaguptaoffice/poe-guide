import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./overlay.css";

type OverlayViewModel = {
  chapter_name: string;
  step_text: string;
  step_index: number;
  total_steps: number;
};

const root = document.querySelector<HTMLDivElement>("#overlay-app");

if (!root) {
  throw new Error("Overlay root not found");
}

root.innerHTML = `
  <main class="overlay-shell">
    <section class="overlay-panel">
      <div class="overlay-header">
        <div>
          <p id="chapter" class="chapter">未选择章节</p>
          <p id="progress" class="progress">0 / 0</p>
        </div>
        <button id="close-app" class="ghost-button" type="button">关闭</button>
      </div>
      <p id="step-text" class="step-text">请先在初始化窗口选择起始步骤。</p>
      <div class="footer">
        <button id="prev-step" class="ghost-button" type="button">上一条</button>
        <button id="next-step" class="ghost-button" type="button">下一条</button>
        <span class="hint">PageUp / PageDown 将在 Windows 实测接入</span>
      </div>
    </section>
  </main>
`;

const chapter = document.querySelector<HTMLParagraphElement>("#chapter")!;
const progress = document.querySelector<HTMLParagraphElement>("#progress")!;
const stepText = document.querySelector<HTMLParagraphElement>("#step-text")!;
const closeButton = document.querySelector<HTMLButtonElement>("#close-app")!;
const prevButton = document.querySelector<HTMLButtonElement>("#prev-step")!;
const nextButton = document.querySelector<HTMLButtonElement>("#next-step")!;

function render(view: OverlayViewModel) {
  chapter.textContent = view.chapter_name;
  progress.textContent = `${view.step_index + 1} / ${view.total_steps}`;
  stepText.textContent = view.step_text;
}

async function refreshCurrent() {
  try {
    const current = await invoke<OverlayViewModel>("get_current_step");
    render(current);
  } catch {
    stepText.textContent = "请先在初始化窗口选择起始步骤。";
  }
}

closeButton.addEventListener("click", async () => {
  window.close();
});

prevButton.addEventListener("click", async () => {
  const current = await invoke<OverlayViewModel>("previous_step");
  render(current);
});

nextButton.addEventListener("click", async () => {
  const current = await invoke<OverlayViewModel>("next_step");
  render(current);
});

void listen<OverlayViewModel>("overlay-step-changed", (event) => {
  render(event.payload);
});

void refreshCurrent();

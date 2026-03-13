import { invoke } from "@tauri-apps/api/core";
import "./init.css";

type ChapterSummary = {
  index: number;
  id: string;
  name: string;
  step_count: number;
};

type GuideSummary = {
  title: string;
  chapters: ChapterSummary[];
};

type OverlayViewModel = {
  chapter_name: string;
  step_text: string;
  step_index: number;
  total_steps: number;
};

const state = {
  guide: null as GuideSummary | null,
  selectedChapter: 0,
  selectedStep: 0,
};

const app = document.querySelector<HTMLDivElement>("#app");

if (!app) {
  throw new Error("App root not found");
}

app.innerHTML = `
  <main class="layout">
    <section class="hero">
      <p class="eyebrow">PoE Overlay</p>
      <h1>开荒透明浮窗初始化</h1>
      <p class="summary">先加载 JSON 攻略，再选择章节和起始步骤。当前先走初始化窗口，透明悬浮窗下一步接入。</p>
    </section>
    <section class="panel">
      <label class="label" for="guide-path">攻略文件路径</label>
      <div class="path-row">
        <input id="guide-path" class="input" value="guide.sample.json" />
        <button id="load-guide" class="button">加载</button>
      </div>
      <p id="status" class="status">等待加载攻略文件</p>
      <div class="selectors">
        <div class="list-card">
          <div class="card-title">章节</div>
          <div id="chapter-list" class="list"></div>
        </div>
        <div class="list-card">
          <div class="card-title">步骤</div>
          <div id="step-list" class="list empty">先加载攻略文件</div>
        </div>
      </div>
      <button id="confirm" class="button button-primary" disabled>确认起点</button>
    </section>
  </main>
`;

const guidePathInput = document.querySelector<HTMLInputElement>("#guide-path")!;
const loadButton = document.querySelector<HTMLButtonElement>("#load-guide")!;
const confirmButton = document.querySelector<HTMLButtonElement>("#confirm")!;
const chapterList = document.querySelector<HTMLDivElement>("#chapter-list")!;
const stepList = document.querySelector<HTMLDivElement>("#step-list")!;
const status = document.querySelector<HTMLParagraphElement>("#status")!;

function setStatus(message: string, isError = false) {
  status.textContent = message;
  status.dataset.error = String(isError);
}

function renderChapters() {
  if (!state.guide) {
    chapterList.innerHTML = "";
    return;
  }

  chapterList.innerHTML = state.guide.chapters
    .map(
      (chapter) => `
        <button class="list-item ${chapter.index === state.selectedChapter ? "active" : ""}" data-chapter-index="${chapter.index}">
          <span>${chapter.name}</span>
          <span class="meta">${chapter.step_count} 条</span>
        </button>
      `,
    )
    .join("");

  chapterList.querySelectorAll<HTMLButtonElement>("[data-chapter-index]").forEach((button) => {
    button.addEventListener("click", () => {
      state.selectedChapter = Number(button.dataset.chapterIndex);
      state.selectedStep = 0;
      renderChapters();
      renderSteps();
    });
  });
}

function renderSteps() {
  if (!state.guide) {
    stepList.innerHTML = "先加载攻略文件";
    stepList.classList.add("empty");
    return;
  }

  const chapter = state.guide.chapters[state.selectedChapter];
  stepList.classList.remove("empty");
  stepList.innerHTML = Array.from({ length: chapter.step_count }, (_, index) => index)
    .map(
      (index) => `
        <button class="list-item ${index === state.selectedStep ? "active" : ""}" data-step-index="${index}">
          <span>${index + 1}. 第 ${index + 1} 条</span>
        </button>
      `,
    )
    .join("");

  stepList.querySelectorAll<HTMLButtonElement>("[data-step-index]").forEach((button) => {
    button.addEventListener("click", () => {
      state.selectedStep = Number(button.dataset.stepIndex);
      renderSteps();
    });
  });
}

async function loadGuide() {
  try {
    const summary = await invoke<GuideSummary>("load_guide", {
      path: guidePathInput.value.trim(),
    });
    state.guide = summary;
    state.selectedChapter = 0;
    state.selectedStep = 0;
    renderChapters();
    renderSteps();
    confirmButton.disabled = summary.chapters.length === 0;
    setStatus(`已加载 ${summary.title}，共 ${summary.chapters.length} 个章节`);
  } catch (error) {
    state.guide = null;
    renderChapters();
    renderSteps();
    confirmButton.disabled = true;
    setStatus(String(error), true);
  }
}

async function confirmStart() {
  try {
    const current = await invoke<OverlayViewModel>("select_start_step", {
      chapterIndex: state.selectedChapter,
      stepIndex: state.selectedStep,
    });
    await invoke("show_overlay");
    setStatus(
      `已选择 ${current.chapter_name} 第 ${current.step_index + 1}/${current.total_steps} 条：${current.step_text}`,
    );
  } catch (error) {
    setStatus(String(error), true);
  }
}

loadButton.addEventListener("click", () => {
  void loadGuide();
});

confirmButton.addEventListener("click", () => {
  void confirmStart();
});

void loadGuide();

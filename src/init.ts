import { invoke } from "@tauri-apps/api/core";
import "./init.css";

type ChapterSummary = {
  index: number;
  id: string;
  name: string;
  step_count: number;
  steps: string[];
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

function previewTextFor(step: string): string {
  return step.replace(/\s+/g, " ").trim();
}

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
      <p class="summary">程序会直接读取编译进应用的攻略内容。先在三栏中确认起点，再进入悬浮窗继续推进步骤。</p>
    </section>
    <section class="panel">
      <p id="status" class="status">正在读取内置攻略…</p>
      <div class="selectors">
        <div class="list-card">
          <div class="card-title">章节</div>
          <div id="chapter-list" class="list"></div>
        </div>
        <div class="list-card">
          <div class="card-title">步骤预览</div>
          <div id="step-list" class="list empty">正在读取内置攻略…</div>
        </div>
        <div class="detail-card">
          <div class="card-title">当前步骤详情</div>
          <p id="detail-heading" class="detail-heading">未选择步骤</p>
          <p id="detail-text" class="detail-text">读取完成后，在中间列表选择具体步骤，这里会显示完整正文。</p>
        </div>
      </div>
      <button id="confirm" class="button button-primary" disabled>确认起点</button>
    </section>
  </main>
`;

const confirmButton = document.querySelector<HTMLButtonElement>("#confirm")!;
const chapterList = document.querySelector<HTMLDivElement>("#chapter-list")!;
const stepList = document.querySelector<HTMLDivElement>("#step-list")!;
const status = document.querySelector<HTMLParagraphElement>("#status")!;
const detailHeading = document.querySelector<HTMLParagraphElement>("#detail-heading")!;
const detailText = document.querySelector<HTMLParagraphElement>("#detail-text")!;

function currentChapter() {
  return state.guide?.chapters[state.selectedChapter] ?? null;
}

function currentStepText() {
  const chapter = currentChapter();
  return chapter?.steps[state.selectedStep] ?? null;
}

function setStatus(message: string, isError = false) {
  status.textContent = message;
  status.dataset.error = String(isError);
}

function renderDetail() {
  const chapter = currentChapter();
  const stepText = currentStepText();

  if (!chapter || !stepText) {
    detailHeading.textContent = "未选择步骤";
    detailText.textContent = "读取完成后，在中间列表选择具体步骤，这里会显示完整正文。";
    return;
  }

  detailHeading.textContent = `${chapter.name} · 第 ${state.selectedStep + 1} 条`;
  detailText.textContent = stepText;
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
      renderDetail();
    });
  });
}

function renderSteps() {
  const chapter = currentChapter();

  if (!chapter) {
    stepList.innerHTML = "内置攻略不可用";
    stepList.classList.add("empty");
    return;
  }

  stepList.classList.remove("empty");
  stepList.innerHTML = chapter.steps
    .map(
      (step, index) => `
        <button class="step-item ${index === state.selectedStep ? "active" : ""}" data-step-index="${index}">
          <span class="step-index">第 ${index + 1} 条</span>
          <span class="step-preview">${previewTextFor(step)}</span>
        </button>
      `,
    )
    .join("");

  stepList.querySelectorAll<HTMLButtonElement>("[data-step-index]").forEach((button) => {
    button.addEventListener("click", () => {
      state.selectedStep = Number(button.dataset.stepIndex);
      renderSteps();
      renderDetail();
    });
  });
}

async function loadEmbeddedGuide() {
  try {
    const summary = await invoke<GuideSummary>("get_embedded_guide");
    state.guide = summary;
    state.selectedChapter = 0;
    state.selectedStep = 0;
    renderChapters();
    renderSteps();
    renderDetail();
    confirmButton.disabled = summary.chapters.length === 0;
    setStatus(`已载入 ${summary.title}，共 ${summary.chapters.length} 个章节`);
  } catch (error) {
    state.guide = null;
    renderChapters();
    renderSteps();
    renderDetail();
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
    setStatus(`已选择 ${current.chapter_name} 第 ${current.step_index + 1}/${current.total_steps} 条`);
  } catch (error) {
    setStatus(String(error), true);
  }
}

confirmButton.addEventListener("click", () => {
  void confirmStart();
});

void loadEmbeddedGuide();

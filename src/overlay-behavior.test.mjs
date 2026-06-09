import test from "node:test";
import assert from "node:assert/strict";

import {
  availableStepHeightFromMeasurements,
  fitStepFontSize,
  clampPanelHeight,
  formatStepTextToHtml,
  resolveAdaptivePanelMetrics,
  shouldStartDragging,
  windowSizeFromPanelRect,
} from "./overlay-behavior.js";

test("窗口尺寸直接跟随面板外框尺寸", () => {
  assert.deepEqual(windowSizeFromPanelRect({ width: 459.2, height: 220.1 }), {
    width: 460,
    height: 221,
  });
});

test("拖拽只允许左键且不能从 no-drag 区域开始", () => {
  assert.equal(shouldStartDragging({ button: 0, insideNoDrag: false }), true);
  assert.equal(shouldStartDragging({ button: 1, insideNoDrag: false }), false);
  assert.equal(shouldStartDragging({ button: 0, insideNoDrag: true }), false);
});

test("面板高度会被限制在最小值和最大值之间", () => {
  assert.equal(clampPanelHeight(180, { minHeight: 220, maxHeight: 420 }), 220);
  assert.equal(clampPanelHeight(320, { minHeight: 220, maxHeight: 420 }), 320);
  assert.equal(clampPanelHeight(560, { minHeight: 220, maxHeight: 420 }), 420);
});

test("长文本会在最小字号前逐步缩小", () => {
  const fontSize = fitStepFontSize({
    defaultFontSize: 24,
    minFontSize: 12,
    contentHeight: 320,
    availableHeight: 220,
  });

  assert.equal(fontSize, 16);
});

test("极长文本可以继续缩到更小的最小字号", () => {
  const fontSize = fitStepFontSize({
    defaultFontSize: 24,
    minFontSize: 12,
    contentHeight: 520,
    availableHeight: 220,
  });

  assert.equal(fontSize, 12);
});

test("正文空间足够时保持默认字号", () => {
  const fontSize = fitStepFontSize({
    defaultFontSize: 24,
    minFontSize: 12,
    contentHeight: 180,
    availableHeight: 220,
  });

  assert.equal(fontSize, 24);
});

test("正文可用高度按真实非正文占用计算", () => {
  assert.equal(
    availableStepHeightFromMeasurements({
      targetHeight: 420,
      fullContentHeight: 512,
      stepContentHeight: 296,
    }),
    204,
  );
});

test("长文本会先增宽而不是先缩字号", () => {
  const result = resolveAdaptivePanelMetrics({
    defaultWidth: 460,
    maxWidth: 620,
    widthStep: 40,
    defaultHeight: 220,
    maxHeight: 460,
    defaultFontSize: 24,
    minFontSize: 12,
    measure: ({ width, fontSize }) => ({
      reservedHeight: 136,
      textHeight: Math.ceil((195000 / width) * (fontSize / 24)),
    }),
  });

  assert.equal(result.width, 620);
  assert.equal(result.fontSize, 24);
  assert.equal(result.height, 451);
});

test("宽度到上限后才开始缩字号", () => {
  const result = resolveAdaptivePanelMetrics({
    defaultWidth: 460,
    maxWidth: 620,
    widthStep: 40,
    defaultHeight: 220,
    maxHeight: 460,
    defaultFontSize: 24,
    minFontSize: 12,
    measure: ({ width, fontSize }) => ({
      reservedHeight: 136,
      textHeight: Math.ceil((350000 / width) * (fontSize / 24)),
    }),
  });

  assert.equal(result.width, 620);
  assert.equal(result.fontSize, 13);
  assert.equal(result.height, 442);
});

test("双星号包裹文本会被格式化为高亮片段", () => {
  const html = formatStepTextToHtml("先走位，再处理 **危险词**，最后收尾");

  assert.equal(
    html,
    '先走位，再处理 <span class="step-highlight">危险词</span>，最后收尾',
  );
});

test("格式化会转义 HTML 并保留未闭合双星号原文", () => {
  const html = formatStepTextToHtml("A <b>标签</b> 与 **红字** 和未闭合 **xx");

  assert.equal(
    html,
    'A &lt;b&gt;标签&lt;/b&gt; 与 <span class="step-highlight">红字</span> 和未闭合 **xx',
  );
});

export function windowSizeFromPanelRect(rect: { width: number; height: number }): {
  width: number;
  height: number;
};

export function shouldStartDragging(input: {
  button: number;
  insideNoDrag: boolean;
}): boolean;

export function clampPanelHeight(
  contentHeight: number,
  limits: { minHeight: number; maxHeight: number },
): number;

export function fitStepFontSize(input: {
  defaultFontSize: number;
  minFontSize: number;
  contentHeight: number;
  availableHeight: number;
}): number;

export function availableStepHeightFromMeasurements(input: {
  targetHeight: number;
  fullContentHeight: number;
  stepContentHeight: number;
}): number;

export function resolveAdaptivePanelMetrics(input: {
  defaultWidth: number;
  maxWidth: number;
  widthStep: number;
  defaultHeight: number;
  maxHeight: number;
  defaultFontSize: number;
  minFontSize: number;
  measure: (input: { width: number; fontSize: number }) => {
    reservedHeight: number;
    textHeight: number;
  };
}): {
  width: number;
  height: number;
  fontSize: number;
};

export function formatStepTextToHtml(text: string): string;

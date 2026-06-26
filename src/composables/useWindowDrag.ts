// 桌宠窗拖动 + 单击/双击识别（WebView2 下 dblclick 与 startDragging 冲突，改用手动计数）
import { PhysicalPosition } from "@tauri-apps/api/dpi";
import { getCurrentWindow } from "@tauri-apps/api/window";

const DRAG_THRESHOLD_PX = 6;
const DOUBLE_CLICK_MS = 520;
const SINGLE_CLICK_DELAY_MS = 560;

let homePosition: PhysicalPosition | null = null;
let downX = 0;
let downY = 0;
let downOnAvatar = false;
let dragStarted = false;
let lastClickAt = 0;
let clickCount = 0;
let singleClickTimer: ReturnType<typeof setTimeout> | null = null;

function clearSingleClickTimer() {
  if (singleClickTimer) {
    clearTimeout(singleClickTimer);
    singleClickTimer = null;
  }
}

function onDocumentPointerMove(e: PointerEvent) {
  if (!downOnAvatar || dragStarted) return;
  const moved = Math.hypot(e.clientX - downX, e.clientY - downY);
  if (moved <= DRAG_THRESHOLD_PX) return;

  dragStarted = true;
  clickCount = 0;
  clearSingleClickTimer();
  removeDocumentPointerListeners();
  void getCurrentWindow().startDragging();
}

function onDocumentPointerUp() {
  removeDocumentPointerListeners();
}

function removeDocumentPointerListeners() {
  document.removeEventListener("pointermove", onDocumentPointerMove);
  document.removeEventListener("pointerup", onDocumentPointerUp);
  document.removeEventListener("pointercancel", onDocumentPointerUp);
}

export async function captureHomePosition() {
  homePosition = await getCurrentWindow().outerPosition();
}

export function onAvatarPointerDown(e: PointerEvent) {
  if (e.button !== 0) return;
  downX = e.clientX;
  downY = e.clientY;
  downOnAvatar = true;
  dragStarted = false;

  const target = e.currentTarget;
  if (target instanceof Element && "setPointerCapture" in target) {
    target.setPointerCapture(e.pointerId);
  }

  document.addEventListener("pointermove", onDocumentPointerMove);
  document.addEventListener("pointerup", onDocumentPointerUp);
  document.addEventListener("pointercancel", onDocumentPointerUp);
}

export function onAvatarPointerUp(
  e: PointerEvent,
  onSingleClick: () => void,
  onToggleChat: () => void,
) {
  removeDocumentPointerListeners();

  const target = e.currentTarget;
  if (target instanceof Element && target.hasPointerCapture(e.pointerId)) {
    target.releasePointerCapture(e.pointerId);
  }

  if (e.button !== 0 || !downOnAvatar) return;
  downOnAvatar = false;

  if (dragStarted) {
    dragStarted = false;
    return;
  }

  const moved = Math.hypot(e.clientX - downX, e.clientY - downY);
  if (moved > DRAG_THRESHOLD_PX) return;

  const now = Date.now();
  if (now - lastClickAt <= DOUBLE_CLICK_MS) {
    clickCount += 1;
  } else {
    clickCount = 1;
  }
  lastClickAt = now;

  if (clickCount >= 2) {
    clickCount = 0;
    clearSingleClickTimer();
    onToggleChat();
    return;
  }

  clearSingleClickTimer();
  singleClickTimer = setTimeout(() => {
    singleClickTimer = null;
    if (clickCount >= 1) {
      clickCount = 0;
      onSingleClick();
    }
  }, SINGLE_CLICK_DELAY_MS);
}

export async function resetWindowPosition() {
  const win = getCurrentWindow();
  if (homePosition) {
    await win.setPosition(homePosition);
  } else {
    await win.center();
  }
}

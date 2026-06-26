// 多窗协同：mascot 窗控制 chat 窗的显隐、跟随定位与气泡朝向广播
import { PhysicalPosition } from "@tauri-apps/api/dpi";
import { emit } from "@tauri-apps/api/event";
import { currentMonitor, Window } from "@tauri-apps/api/window";

// 气泡相对桌宠的朝向：above=在桌宠上方(尾巴朝下)，below=在下方(尾巴朝上)
export type ChatSide = "above" | "below";

const FOLLOW_INTERVAL_MS = 32; // ~30fps，足够跟手又不至于 IPC 过载
const OVERLAP_PX = 24; // 气泡与桌宠的重叠量，让尾巴指向桌宠身体

let followTimer: number | null = null;
let ticking = false;
let lastX = Number.NaN;
let lastY = Number.NaN;
let lastSide: ChatSide | "" = "";

async function byLabel(label: string): Promise<Window | null> {
  return Window.getByLabel(label);
}

// 根据桌宠位置计算气泡窗坐标与朝向；优先放上方，无空间则放下方
function placeChat(
  mPosX: number,
  mPosY: number,
  mW: number,
  mH: number,
  cW: number,
  cH: number,
  mon: Awaited<ReturnType<typeof currentMonitor>>,
): { x: number; y: number; side: ChatSide } {
  let x = Math.round(mPosX + mW / 2 - cW / 2);
  let y = Math.round(mPosY - cH + OVERLAP_PX);
  let side: ChatSide = "above";

  if (mon) {
    const left = mon.position.x;
    const top = mon.position.y;
    const right = mon.position.x + mon.size.width;
    x = Math.min(Math.max(x, left + 4), right - cW - 4);
    if (y < top + 4) {
      y = Math.round(mPosY + mH - OVERLAP_PX); // 上方没空间 → 放下方
      side = "below";
    }
  }
  return { x, y, side };
}

// 将 chat 窗放到 mascot 附近（一次性），并广播朝向
export async function positionChatNearMascot(): Promise<void> {
  const chat = await byLabel("chat");
  const mascot = await byLabel("mascot");
  if (!chat || !mascot) return;

  const [mPos, mSize, cSize, mon] = await Promise.all([
    mascot.outerPosition(),
    mascot.outerSize(),
    chat.outerSize(),
    currentMonitor(),
  ]);

  const { x, y, side } = placeChat(
    mPos.x,
    mPos.y,
    mSize.width,
    mSize.height,
    cSize.width,
    cSize.height,
    mon,
  );
  lastX = x;
  lastY = y;
  lastSide = side;
  await chat.setPosition(new PhysicalPosition(x, y));
  await emit("chat://placement", { side });
}

// 持续跟随：对话框可见期间，桌宠被拖动/移动时气泡自动粘住
export async function startChatFollow(): Promise<void> {
  stopChatFollow();
  const chat = await byLabel("chat");
  const mascot = await byLabel("mascot");
  if (!chat || !mascot) return;

  // 尺寸与显示器在跟随期间视为不变，仅每帧读取桌宠位置以降低 IPC
  const [mSize, cSize, mon] = await Promise.all([
    mascot.outerSize(),
    chat.outerSize(),
    currentMonitor(),
  ]);

  followTimer = window.setInterval(() => {
    if (ticking) return; // 避免上一帧 IPC 未完成时堆叠
    ticking = true;
    void (async () => {
      try {
        const mPos = await mascot.outerPosition();
        const { x, y, side } = placeChat(
          mPos.x,
          mPos.y,
          mSize.width,
          mSize.height,
          cSize.width,
          cSize.height,
          mon,
        );
        if (x !== lastX || y !== lastY) {
          lastX = x;
          lastY = y;
          await chat.setPosition(new PhysicalPosition(x, y));
        }
        if (side !== lastSide) {
          lastSide = side;
          await emit("chat://placement", { side });
        }
      } finally {
        ticking = false;
      }
    })();
  }, FOLLOW_INTERVAL_MS);
}

export function stopChatFollow(): void {
  if (followTimer !== null) {
    window.clearInterval(followTimer);
    followTimer = null;
  }
}

export async function showChat(visible: boolean): Promise<void> {
  const chat = await byLabel("chat");
  if (!chat) return;
  if (visible) {
    await positionChatNearMascot();
    await chat.show();
    await startChatFollow();
    try {
      await chat.setFocus(); // 抢焦点，键盘可直接落到输入框
    } catch {
      /* 某些平台/时序下 setFocus 可能失败，忽略不影响显示 */
    }
    await emit("chat://shown"); // 通知 chat 窗聚焦输入框
  } else {
    stopChatFollow();
    await chat.hide();
  }
}

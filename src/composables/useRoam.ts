// 桌面漫游引擎（可开关）：在当前显示器工作区内二维随机走动
// 借鉴 Shimeji（idle/walk + 边界感知），窗口移动经 Tauri 窗口 API
import { PhysicalPosition } from "@tauri-apps/api/dpi";
import { currentMonitor, getCurrentWindow } from "@tauri-apps/api/window";
import type { Facing } from "../avatar/AvatarRenderer";

interface RoamHooks {
  setFacing: (dir: Facing) => void;
  playMotion: (name: string) => void;
}

const SPEED = 72; // 物理像素/秒
const EDGE_MARGIN = 8; // 距屏幕边缘留白
const TASKBAR_RESERVE = 48; // 底部任务栏预留（逻辑像素 × scaleFactor）

export function createRoamEngine(hooks: RoamHooks) {
  let enabled = false;
  let paused = false;
  let running = false;
  let raf = 0;
  let last = 0;

  let state: "idle" | "walk" = "idle";
  let idleLeft = 0;
  let posX = 0;
  let posY = 0;
  let minX = 0;
  let maxX = 0;
  let minY = 0;
  let maxY = 0;
  let targetX = 0;
  let targetY = 0;

  async function measure(): Promise<boolean> {
    const win = getCurrentWindow();
    const mon = await currentMonitor();
    const size = await win.outerSize();
    const cur = await win.outerPosition();
    if (!mon) return false;
    const sf = mon.scaleFactor || 1;
    const bottomReserve = Math.round(TASKBAR_RESERVE * sf);

    minX = mon.position.x + EDGE_MARGIN;
    maxX = Math.max(minX, mon.position.x + mon.size.width - size.width - EDGE_MARGIN);
    minY = mon.position.y + EDGE_MARGIN;
    maxY = Math.max(
      minY,
      mon.position.y + mon.size.height - size.height - bottomReserve,
    );

    posX = Math.min(Math.max(cur.x, minX), maxX);
    posY = Math.min(Math.max(cur.y, minY), maxY);
    return true;
  }

  function pickTarget() {
    targetX = Math.round(minX + Math.random() * (maxX - minX));
    targetY = Math.round(minY + Math.random() * (maxY - minY));
    state = "walk";
    hooks.playMotion("walk");
    hooks.setFacing(targetX >= posX ? "right" : "left");
  }

  const loop = (ts: number) => {
    if (!running) return;
    const dt = last ? Math.min(0.05, (ts - last) / 1000) : 0;
    last = ts;

    if (!paused) {
      if (state === "idle") {
        idleLeft -= dt;
        if (idleLeft <= 0) pickTarget();
      } else {
        const dx = targetX - posX;
        const dy = targetY - posY;
        const dist = Math.hypot(dx, dy);
        const step = SPEED * dt;

        if (dist <= step || dist < 2) {
          posX = targetX;
          posY = targetY;
          state = "idle";
          idleLeft = 1.2 + Math.random() * 2.8;
          hooks.playMotion("idle");
        } else {
          const r = step / dist;
          posX += dx * r;
          posY += dy * r;
          if (Math.abs(dx) > 1) {
            hooks.setFacing(dx >= 0 ? "right" : "left");
          }
        }

        void getCurrentWindow().setPosition(
          new PhysicalPosition(Math.round(posX), Math.round(posY)),
        );
      }
    }
    raf = requestAnimationFrame(loop);
  };

  async function enable() {
    if (enabled) return;
    const ok = await measure();
    if (!ok) return;
    enabled = true;
    running = true;
    state = "idle";
    idleLeft = 0.4;
    last = 0;
    raf = requestAnimationFrame(loop);
  }

  function disable() {
    enabled = false;
    running = false;
    cancelAnimationFrame(raf);
    hooks.playMotion("idle");
  }

  return {
    isEnabled: () => enabled,
    enable,
    disable,
    setPaused: (v: boolean) => {
      paused = v;
      if (!v && enabled) {
        void measure();
        hooks.playMotion(state === "walk" ? "walk" : "idle");
      }
    },
    destroy: disable,
  };
}

// 监听 avatar://action：LLM 动作标签 → 桌宠转身/走动/伸手/坐下
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Facing } from "../avatar/AvatarRenderer";
import type { AvatarActionPayload } from "../types";

export interface AvatarActionCtx {
  setFacing: (dir: Facing) => void;
  playMotion: (name: string) => void;
  enableRoam: () => void | Promise<void>;
  disableRoam: () => void;
  pauseRoam: (paused: boolean) => void;
}

/** 执行单个动作标签（LLM 决策，前端仅映射，无意图分支） */
export function applyAvatarAction(action: string, ctx: AvatarActionCtx): void {
  switch (action.trim().toLowerCase()) {
    case "action:turn_left":
      ctx.setFacing("left");
      break;
    case "action:turn_right":
      ctx.setFacing("right");
      break;
    case "action:walk":
    case "action:walk_on":
      void ctx.enableRoam();
      break;
    case "action:walk_off":
    case "action:stop":
      ctx.disableRoam();
      ctx.playMotion("idle");
      break;
    case "action:wave":
    case "action:reach":
      ctx.playMotion("wave");
      break;
    case "action:sit":
      ctx.disableRoam();
      ctx.pauseRoam(true);
      ctx.playMotion("sit");
      break;
    case "action:stand":
    case "action:idle":
      ctx.playMotion("idle");
      ctx.pauseRoam(false);
      break;
    default:
      console.warn("未知 avatar 动作标签:", action);
  }
}

export async function listenAvatarActions(ctx: AvatarActionCtx): Promise<UnlistenFn> {
  return listen<AvatarActionPayload>("avatar://action", (event) => {
    for (const act of event.payload?.actions ?? []) {
      applyAvatarAction(act, ctx);
    }
  });
}

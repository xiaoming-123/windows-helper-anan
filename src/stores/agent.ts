// Agent 会话：OpenClaw Gateway 对话桥接
// 多窗架构：对话生命周期经全局事件（agent://stream / ui://turn / avatar://expression）驱动，
// 使 mascot 与 chat 两个独立 webview 的状态自动同步。
import { defineStore } from "pinia";
import { ref } from "vue";
import { emit, listen } from "@tauri-apps/api/event";
import { listenAgentStream } from "../composables/useAgentStream";
import { listenGatewayStatus } from "../composables/useGatewayStatus";
import { listenAvatarExpression } from "../composables/useAvatarEvents";
import { backend } from "../composables/useBackend";
import { prepareSpeakText } from "../composables/useTts";
import type { ChatReply, GatewayStatusPayload, StreamChunkPayload } from "../types";

const defaultGatewayStatus = (): GatewayStatusPayload => ({
  phase: "starting",
  message: "正在初始化 OpenClaw…",
  agent_id: "desktop-helper",
});

const GREET_PROMPT =
  "用户刚刚点击了桌宠向你打招呼。请用一句简短、自然的中文回复，可以带一点可爱桌宠的语气。";

interface TurnEvent {
  state: "begin" | "end";
}

interface TtsSpeakEvent {
  text: string;
}

let initDone = false;

export const useAgentStore = defineStore("agent", () => {
  const visibleReply = ref("");
  const busy = ref(false);
  const speaking = ref(false);
  const greeted = ref(false);
  const expression = ref("neutral");
  const gatewayStatus = ref<GatewayStatusPayload>(defaultGatewayStatus());
  let settleTimer = 0;

  async function init() {
    if (initDone) return;
    initDone = true;
    try {
      await backend.setThinkingMode(true);
      await syncVisibleFromHistory();
      gatewayStatus.value = await backend.getGatewayStatus();
      await listenGatewayStatus((payload) => {
        gatewayStatus.value = payload;
      });
      await listenAvatarExpression((payload) => {
        const last = payload.sequence[payload.sequence.length - 1];
        if (last) expression.value = last;
      });
      await listenAgentStream(onStreamChunk);
      await listen<TurnEvent>("ui://turn", (e) => onTurnEvent(e.payload));
    } catch (e) {
      initDone = false;
      console.error("初始化失败", e);
      gatewayStatus.value = {
        phase: "error",
        message: String(e),
        agent_id: "desktop-helper",
      };
    }
  }

  function onStreamChunk(chunk: StreamChunkPayload) {
    if (chunk.content_delta) {
      visibleReply.value += chunk.content_delta;
      speaking.value = true;
    } else if (chunk.thinking_delta && !visibleReply.value) {
      visibleReply.value += chunk.thinking_delta;
    }
    if (chunk.error) visibleReply.value = `出错了：${chunk.error}`;
    if (chunk.done) scheduleSettle();
  }

  // 回合开始/结束的跨窗信号：begin 清空并进入“思考”，end 收尾
  function onTurnEvent(payload: TurnEvent) {
    if (payload?.state === "begin") {
      window.clearTimeout(settleTimer);
      visibleReply.value = "";
      busy.value = true;
      speaking.value = true;
      expression.value = "think";
    } else if (payload?.state === "end") {
      scheduleSettle();
    }
  }

  function scheduleSettle() {
    busy.value = false;
    window.clearTimeout(settleTimer);
    settleTimer = window.setTimeout(() => {
      speaking.value = false;
      expression.value = "neutral";
    }, 1800);
  }

  async function syncVisibleFromHistory() {
    const history = await backend.getChatHistory();
    const lastAssistant = [...history].reverse().find((m) => m.role === "assistant");
    if (lastAssistant?.content) {
      visibleReply.value = lastAssistant.content;
      greeted.value = true;
    }
  }

  async function restartGateway() {
    gatewayStatus.value = {
      phase: "starting",
      message: "正在重新启动 Gateway…",
      agent_id: "desktop-helper",
    };
    try {
      await backend.restartGateway();
      gatewayStatus.value = await backend.getGatewayStatus();
    } catch (e) {
      gatewayStatus.value = {
        phase: "error",
        message: String(e),
        agent_id: "desktop-helper",
      };
    }
  }

  // 一次对话/互动回合：begin/end 经全局事件广播，两个窗口同步表情/口型/忙碌态
  async function runTurn(invokeReply: () => Promise<ChatReply>) {
    if (busy.value) return;
    if (gatewayStatus.value.phase !== "ready") {
      visibleReply.value = "OpenClaw 尚未就绪，请稍候…";
      return;
    }
    busy.value = true; // 本窗口即时去重，避免重复发送
    await emit("ui://turn", { state: "begin" } satisfies TurnEvent);
    await emit("tts://stop");
    try {
      const reply = await invokeReply();
      const textOut = reply.content.trim();
      if (textOut) visibleReply.value = textOut;
    } catch (e) {
      visibleReply.value = `出错了：${e}`;
    } finally {
      await emit("ui://turn", { state: "end" } satisfies TurnEvent);
      const ttsText = prepareSpeakText(visibleReply.value);
      if (ttsText && !visibleReply.value.startsWith("出错了")) {
        await emit("tts://speak", { text: ttsText } satisfies TtsSpeakEvent);
      }
    }
  }

  async function greet() {
    const prompt = greeted.value ? "你好" : GREET_PROMPT;
    greeted.value = true;
    await runTurn(() => backend.sendMessage(prompt));
  }

  async function send(text: string) {
    if (!text.trim()) return;
    await runTurn(() => backend.sendMessage(text));
  }

  // 分区触碰 → LLM 反馈（本地即时反馈在组件侧先行）
  async function interact(region: string, gesture: string) {
    await runTurn(() => backend.sendInteraction(region, gesture));
  }

  return {
    visibleReply,
    busy,
    speaking,
    expression,
    gatewayStatus,
    init,
    greet,
    send,
    interact,
    restartGateway,
  };
});

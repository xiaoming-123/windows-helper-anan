<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useAgentStore } from "../stores/agent";

const store = useAgentStore();
const input = ref("");
const inputEl = ref<HTMLInputElement | null>(null);
const unlisteners: UnlistenFn[] = [];

const canSend = computed(
  () => !store.busy && store.gatewayStatus.phase === "ready",
);

const replyText = computed(() => {
  if (store.visibleReply) return store.visibleReply;
  if (store.busy) return "思考中…";
  if (store.gatewayStatus.phase !== "ready") {
    return store.gatewayStatus.message || "OpenClaw 连接中…";
  }
  return "点击安安打招呼，或在下方输入";
});

async function focusInput() {
  await nextTick();
  inputEl.value?.focus();
}

async function onSend() {
  const text = input.value.trim();
  if (!text || !canSend.value) return;
  input.value = "";
  await store.send(text);
  void focusInput();
}

onMounted(async () => {
  // 气泡显示时聚焦输入框，键盘可直接打字
  unlisteners.push(await listen("chat://shown", () => void focusInput()));
});

onUnmounted(() => {
  for (const u of unlisteners) u();
});
</script>

<template>
  <div class="bubbles">
    <div class="reply">
      <p class="bubble-text">
        {{ replyText }}<span
          v-if="store.busy && store.visibleReply"
          class="cursor"
          >▍</span
        >
      </p>
    </div>

    <form class="input" data-no-drag @submit.prevent="onSend">
      <input
        ref="inputEl"
        v-model="input"
        type="text"
        placeholder="输入消息，Enter 发送"
        :disabled="!canSend"
        autocomplete="off"
      />
      <button type="submit" class="send-btn" :disabled="!canSend || !input.trim()">
        发送
      </button>
    </form>
  </div>
</template>

<style scoped>
.bubbles {
  width: 100%;
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 6px;
  box-sizing: border-box;
}

.reply {
  flex: 1;
  min-height: 32px;
  max-height: 100%;
  overflow-x: hidden;
  overflow-y: auto;
  cursor: default;
  user-select: text;
  padding: 2px 4px;
}

.bubble-text {
  margin: 0;
  font-size: 13px;
  line-height: 1.5;
  color: #1b2a41;
  white-space: pre-wrap;
  word-break: break-word;
}

.input {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 4px 4px 10px;
  background: rgba(240, 245, 252, 0.9);
  border: 1px solid rgba(74, 144, 226, 0.35);
  border-radius: 12px;
}

.input input {
  flex: 1;
  min-width: 0;
  border: none;
  background: transparent;
  font-size: 13px;
  color: #1b2a41;
  outline: none;
}

.input input::placeholder {
  color: #9ca3af;
}

.input input:disabled {
  opacity: 0.55;
}

.send-btn {
  flex-shrink: 0;
  border: none;
  border-radius: 10px;
  padding: 5px 12px;
  font-size: 12px;
  background: #4a90e2;
  color: #fff;
  cursor: pointer;
}

.send-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.cursor {
  animation: blink 1s step-end infinite;
}

@keyframes blink {
  50% {
    opacity: 0;
  }
}
</style>

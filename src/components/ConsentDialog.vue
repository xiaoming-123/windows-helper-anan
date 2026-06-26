<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { backend } from "../composables/useBackend";
import type { ConsentRequestPayload } from "../types";

const pending = ref<ConsentRequestPayload | null>(null);
const busy = ref(false);
const unlisteners: UnlistenFn[] = [];

const riskLabel: Record<string, string> = {
  READ_ONLY: "只读",
  WRITE: "写入",
  EXECUTE: "执行",
  SYSTEM: "系统",
};

function riskText(level: string) {
  return riskLabel[level] ?? level;
}

async function respond(approved: boolean) {
  if (!pending.value || busy.value) return;
  busy.value = true;
  const id = pending.value.approval_id;
  try {
    await backend.respondOpenclawApproval(id, approved);
  } catch (e) {
    console.error("审批回传失败", e);
  } finally {
    busy.value = false;
    pending.value = null;
  }
}

onMounted(async () => {
  unlisteners.push(
    await listen<ConsentRequestPayload>("tool://consent", (e) => {
      pending.value = e.payload;
      busy.value = false;
    }),
  );
  unlisteners.push(
    await listen<{ approval_id: string }>("tool://consent-resolved", (e) => {
      if (pending.value?.approval_id === e.payload.approval_id) {
        pending.value = null;
        busy.value = false;
      }
    }),
  );
});

onUnmounted(() => {
  for (const u of unlisteners) u();
});
</script>

<template>
  <Teleport to="body">
    <div v-if="pending" class="overlay" data-no-drag>
      <div class="dialog" role="alertdialog" aria-modal="true">
        <header class="header">
          <span class="badge" :data-risk="pending.risk_level">{{
            riskText(pending.risk_level)
          }}</span>
          <h2>需要你的确认</h2>
        </header>
        <p class="summary">{{ pending.summary }}</p>
        <pre v-if="pending.preview" class="preview">{{ pending.preview }}</pre>
        <footer class="actions">
          <button type="button" class="deny" :disabled="busy" @click="respond(false)">
            拒绝
          </button>
          <button type="button" class="allow" :disabled="busy" @click="respond(true)">
            允许一次
          </button>
        </footer>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.overlay {
  position: fixed;
  inset: 0;
  z-index: 9999;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(0, 0, 0, 0.45);
  padding: 16px;
  box-sizing: border-box;
}

.dialog {
  width: min(420px, 100%);
  background: #fff8f5;
  border: 1px solid rgba(255, 140, 120, 0.35);
  border-radius: 16px;
  padding: 16px 18px;
  box-shadow: 0 12px 40px rgba(0, 0, 0, 0.18);
  font-family: system-ui, sans-serif;
}

.header {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
}

.header h2 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
  color: #3d2a28;
}

.badge {
  font-size: 11px;
  font-weight: 600;
  padding: 2px 8px;
  border-radius: 999px;
  background: #e8f4ea;
  color: #2d6a3e;
}

.badge[data-risk="WRITE"] {
  background: #fff3e0;
  color: #b45309;
}

.badge[data-risk="EXECUTE"],
.badge[data-risk="SYSTEM"] {
  background: #fde8e8;
  color: #b91c1c;
}

.summary {
  margin: 0 0 10px;
  font-size: 14px;
  line-height: 1.5;
  color: #4a3532;
}

.preview {
  margin: 0 0 14px;
  padding: 10px 12px;
  max-height: 160px;
  overflow: auto;
  font-size: 12px;
  line-height: 1.45;
  background: rgba(255, 255, 255, 0.7);
  border-radius: 8px;
  white-space: pre-wrap;
  word-break: break-all;
  color: #5c4542;
}

.actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
}

button {
  border: none;
  border-radius: 10px;
  padding: 8px 16px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

button:disabled {
  opacity: 0.55;
  cursor: not-allowed;
}

.deny {
  background: #f3f4f6;
  color: #374151;
}

.allow {
  background: linear-gradient(135deg, #ff8a75, #ff6b6b);
  color: #fff;
}
</style>

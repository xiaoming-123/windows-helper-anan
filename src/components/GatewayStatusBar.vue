<script setup lang="ts">
import { computed } from "vue";
import type { GatewayStatusPayload } from "../types";

const props = defineProps<{
  status: GatewayStatusPayload;
}>();

const emit = defineEmits<{
  restart: [];
}>();

const phaseLabel = computed(() => {
  switch (props.status.phase) {
    case "ready":
      return "OpenClaw 就绪";
    case "starting":
      return "OpenClaw 启动中…";
    case "connecting":
      return "OpenClaw 连接中…";
    case "error":
      return "OpenClaw 异常";
    default:
      return "OpenClaw 未运行";
  }
});

const dotClass = computed(() => props.status.phase);
</script>

<template>
  <div class="gateway-bar" :class="dotClass">
    <span class="dot" :class="dotClass"></span>
    <span class="label">{{ status.message || phaseLabel }}</span>
    <button
      v-if="status.phase === 'error' || status.phase === 'stopped'"
      type="button"
      class="retry"
      @click="emit('restart')"
    >
      重试
    </button>
  </div>
</template>

<style scoped>
.gateway-bar {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 8px;
  font-size: 11px;
  border-bottom: 1px solid #eef1f6;
  background: #fafbfc;
  color: #6b7280;
}
.dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  flex: 0 0 auto;
  background: #9ca3af;
}
.dot.starting,
.dot.connecting {
  background: #f59e0b;
  animation: pulse 1.2s ease-in-out infinite;
}
.dot.ready {
  background: #22c55e;
}
.dot.error,
.dot.stopped {
  background: #ef4444;
}
.label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.retry {
  border: none;
  background: #eef1f6;
  border-radius: 6px;
  padding: 2px 8px;
  font-size: 10px;
  cursor: pointer;
}
@keyframes pulse {
  50% {
    opacity: 0.45;
  }
}
</style>

<script setup lang="ts">
import { computed } from "vue";
import type { EffectiveStatus } from "../types";
import { STATUS_HINTS } from "../types";

const props = defineProps<{
  status: EffectiveStatus;
}>();

const hint = computed(() => {
  const base = STATUS_HINTS[props.status.status];
  const extra = props.status.reason ? ` · ${props.status.reason}` : "";
  return `${base}${extra}`;
});

const redOn = computed(
  () => props.status.status === "waiting" && props.status.cursorRunning,
);
const yellowOn = computed(
  () => props.status.status === "working" && props.status.cursorRunning,
);
const greenOn = computed(
  () => props.status.status === "done" && props.status.cursorRunning,
);
</script>

<template>
  <div class="traffic-light" :title="hint">
    <div class="housing">
      <div
        class="lamp red"
        :class="{
          on: redOn && !status.isBlinking,
          blink: redOn && status.isBlinking,
        }"
      />
      <div class="lamp yellow" :class="{ on: yellowOn }" />
      <div class="lamp green" :class="{ on: greenOn }" />
    </div>
  </div>
</template>

<style scoped>
.traffic-light {
  display: flex;
  justify-content: center;
  padding: 8px;
  user-select: none;
  cursor: grab;
}

.traffic-light:active {
  cursor: grabbing;
}

.housing {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 12px 14px;
  border-radius: 18px;
  background: linear-gradient(180deg, #2a2a2a 0%, #141414 100%);
  box-shadow:
    0 8px 24px rgba(0, 0, 0, 0.45),
    inset 0 1px 0 rgba(255, 255, 255, 0.08);
}

.lamp {
  width: 34px;
  height: 34px;
  border-radius: 50%;
  background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
  box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  transition: box-shadow 0.2s ease;
}

.lamp.red.on,
.lamp.red.blink {
  background: radial-gradient(circle at 35% 30%, #ff8a80, #d32f2f 65%);
  box-shadow:
    0 0 16px rgba(244, 67, 54, 0.85),
    inset 0 1px 2px rgba(255, 255, 255, 0.35);
}

.lamp.red.blink {
  animation: blink 1s step-end infinite;
}

.lamp.yellow.on {
  background: radial-gradient(circle at 35% 30%, #fff176, #f9a825 65%);
  box-shadow:
    0 0 16px rgba(255, 193, 7, 0.85),
    inset 0 1px 2px rgba(255, 255, 255, 0.35);
}

.lamp.green.on {
  background: radial-gradient(circle at 35% 30%, #b9f6ca, #2e7d32 65%);
  box-shadow:
    0 0 16px rgba(76, 175, 80, 0.85),
    inset 0 1px 2px rgba(255, 255, 255, 0.35);
}

@keyframes blink {
  50% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
}
</style>

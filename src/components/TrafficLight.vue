<script setup lang="ts">
import { computed } from "vue";
import type { EffectiveStatus, WorkingPhase } from "../types";
import { STATUS_HINTS, WORKING_PHASE_HINTS } from "../types";

const props = defineProps<{
  status: EffectiveStatus;
  showMarquee?: boolean;
  marqueeStartAt?: number;
}>();

const marqueeStyle = computed(() => {
  if (!props.showMarquee || !props.marqueeStartAt) return undefined;
  const elapsedSec = (Date.now() - props.marqueeStartAt) / 1000;
  return { "--marquee-offset": `${elapsedSec}s` };
});

const workingPhase = computed<WorkingPhase | null>(() => {
  if (props.status.status !== "working" || !props.status.cursorRunning) {
    return null;
  }
  return props.status.workingPhase ?? "thinking";
});

const hint = computed(() => {
  if (workingPhase.value) {
    const base = WORKING_PHASE_HINTS[workingPhase.value];
    const extra = props.status.reason ? ` · ${props.status.reason}` : "";
    return `${base}${extra}`;
  }
  const base = STATUS_HINTS[props.status.status];
  const extra = props.status.reason ? ` · ${props.status.reason}` : "";
  return `${base}${extra}`;
});

const redOn = computed(
  () => props.status.status === "waiting" && props.status.cursorRunning,
);
const greenOn = computed(
  () => props.status.status === "done" && props.status.cursorRunning,
);

const phaseClass = computed(() => {
  if (props.showMarquee || !workingPhase.value) return null;
  return `phase-${workingPhase.value}`;
});
</script>

<template>
  <div class="traffic-light" :title="hint">
    <div
      class="housing"
      :class="{ marquee: showMarquee, [phaseClass ?? '']: !!phaseClass }"
      :style="marqueeStyle"
    >
      <div
        class="lamp red"
        :class="{
          on: !showMarquee && !phaseClass && redOn && !status.isBlinking,
          blink: !showMarquee && !phaseClass && redOn && status.isBlinking,
        }"
      />
      <div class="lamp yellow" />
      <div
        class="lamp green"
        :class="{ on: !showMarquee && !phaseClass && greenOn }"
      />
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

.housing.phase-thinking .lamp.yellow {
  animation: phase-thinking-yellow 1s step-end infinite;
}

.housing.phase-thinking .lamp.green {
  animation: phase-thinking-green 1s step-end infinite;
}

.housing.phase-generating .lamp.yellow {
  animation: phase-generating-yellow 0.35s step-end infinite;
}

.housing.phase-tooling .lamp.red {
  animation: phase-tooling-red 0.7s step-end infinite;
}

.housing.phase-tooling .lamp.green {
  animation: phase-tooling-green 0.7s step-end infinite;
}

@keyframes phase-thinking-yellow {
  0%,
  49% {
    background: radial-gradient(circle at 35% 30%, #fff176, #f9a825 65%);
    box-shadow:
      0 0 16px rgba(255, 193, 7, 0.85),
      inset 0 1px 2px rgba(255, 255, 255, 0.35);
  }
  50%,
  100% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
}

@keyframes phase-thinking-green {
  0%,
  49% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
  50%,
  100% {
    background: radial-gradient(circle at 35% 30%, #b9f6ca, #2e7d32 65%);
    box-shadow:
      0 0 16px rgba(76, 175, 80, 0.85),
      inset 0 1px 2px rgba(255, 255, 255, 0.35);
  }
}

@keyframes phase-generating-yellow {
  0%,
  49% {
    background: radial-gradient(circle at 35% 30%, #fff176, #f9a825 65%);
    box-shadow:
      0 0 16px rgba(255, 193, 7, 0.85),
      inset 0 1px 2px rgba(255, 255, 255, 0.35);
  }
  50%,
  100% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
}

@keyframes phase-tooling-red {
  0%,
  49% {
    background: radial-gradient(circle at 35% 30%, #ff8a80, #d32f2f 65%);
    box-shadow:
      0 0 16px rgba(244, 67, 54, 0.85),
      inset 0 1px 2px rgba(255, 255, 255, 0.35);
  }
  50%,
  100% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
}

@keyframes phase-tooling-green {
  0%,
  49% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
  50%,
  100% {
    background: radial-gradient(circle at 35% 30%, #b9f6ca, #2e7d32 65%);
    box-shadow:
      0 0 16px rgba(76, 175, 80, 0.85),
      inset 0 1px 2px rgba(255, 255, 255, 0.35);
  }
}

.housing.marquee .lamp.red {
  animation: marquee-red 1.2s ease-in-out infinite;
  animation-delay: calc(-1 * var(--marquee-offset, 0s));
}

.housing.marquee .lamp.yellow {
  animation: marquee-yellow 1.2s ease-in-out infinite;
  animation-delay: calc(-1 * var(--marquee-offset, 0s));
}

.housing.marquee .lamp.green {
  animation: marquee-green 1.2s ease-in-out infinite;
  animation-delay: calc(-1 * var(--marquee-offset, 0s));
}

@keyframes marquee-red {
  0%,
  8% {
    background: radial-gradient(circle at 35% 30%, #ff8a80, #d32f2f 65%);
    box-shadow:
      0 0 16px rgba(244, 67, 54, 0.85),
      inset 0 1px 2px rgba(255, 255, 255, 0.35);
  }
  25%,
  100% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
}

@keyframes marquee-yellow {
  0%,
  25% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
  33%,
  41% {
    background: radial-gradient(circle at 35% 30%, #fff176, #f9a825 65%);
    box-shadow:
      0 0 16px rgba(255, 193, 7, 0.85),
      inset 0 1px 2px rgba(255, 255, 255, 0.35);
  }
  58%,
  100% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
}

@keyframes marquee-green {
  0%,
  58% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
  66%,
  74% {
    background: radial-gradient(circle at 35% 30%, #b9f6ca, #2e7d32 65%);
    box-shadow:
      0 0 16px rgba(76, 175, 80, 0.85),
      inset 0 1px 2px rgba(255, 255, 255, 0.35);
  }
  91%,
  100% {
    background: radial-gradient(circle at 35% 30%, #3a3a3a, #1a1a1a 70%);
    box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.6);
  }
}
</style>

<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import TrafficLight from "./components/TrafficLight.vue";
import type { EffectiveStatus } from "./types";

const MARQUEE_DURATION_MS = 15_000;
const MARQUEE_STORAGE_KEY = "trafficlight-marquee-until";

const defaultStatus: EffectiveStatus = {
  status: "idle",
  reason: "",
  workingPhase: null,
  isBlinking: false,
  cursorRunning: false,
  updatedAt: null,
};

const status = ref<EffectiveStatus>({ ...defaultStatus });
const showMarquee = ref(false);
const marqueeStartAt = ref(0);
let unlisten: (() => void) | null = null;
let unlistenWindowShown: (() => void) | null = null;
let marqueeTimer: ReturnType<typeof setTimeout> | null = null;

function clearMarqueeTimer() {
  if (marqueeTimer) {
    clearTimeout(marqueeTimer);
    marqueeTimer = null;
  }
}

function finishMarquee() {
  showMarquee.value = false;
  marqueeStartAt.value = 0;
  sessionStorage.removeItem(MARQUEE_STORAGE_KEY);
  clearMarqueeTimer();
}

function scheduleMarqueeEnd(remainingMs: number) {
  clearMarqueeTimer();
  marqueeTimer = setTimeout(finishMarquee, remainingMs);
}

function restoreMarqueeFromStorage() {
  const until = Number(sessionStorage.getItem(MARQUEE_STORAGE_KEY) || 0);
  const now = Date.now();
  if (!until || until <= now) {
    sessionStorage.removeItem(MARQUEE_STORAGE_KEY);
    return;
  }

  marqueeStartAt.value = until - MARQUEE_DURATION_MS;
  showMarquee.value = true;
  scheduleMarqueeEnd(until - now);
}

function startMarquee() {
  const now = Date.now();
  clearMarqueeTimer();
  marqueeStartAt.value = now;
  showMarquee.value = true;
  sessionStorage.setItem(
    MARQUEE_STORAGE_KEY,
    String(now + MARQUEE_DURATION_MS),
  );
  scheduleMarqueeEnd(MARQUEE_DURATION_MS);
}

async function refreshStatus() {
  status.value = await invoke<EffectiveStatus>("get_status");
}

function onDragRegionMouseDown(event: MouseEvent) {
  if (event.button !== 0) return;
  const target = event.target as HTMLElement | null;
  if (target?.closest("[data-tauri-drag-region]")) {
    getCurrentWindow().startDragging();
  }
}

onMounted(async () => {
  restoreMarqueeFromStorage();
  await refreshStatus();
  unlisten = await listen<EffectiveStatus>("status-changed", (event) => {
    status.value = event.payload;
  });
  unlistenWindowShown = await listen("window-shown", () => {
    startMarquee();
  });
  window.addEventListener("mousedown", onDragRegionMouseDown);
});

onUnmounted(() => {
  unlisten?.();
  unlistenWindowShown?.();
  clearMarqueeTimer();
  window.removeEventListener("mousedown", onDragRegionMouseDown);
});
</script>

<template>
  <div class="app" data-tauri-drag-region>
    <TrafficLight
      :status="status"
      :show-marquee="showMarquee"
      :marquee-start-at="marqueeStartAt"
    />
  </div>
</template>

<style>
html,
body,
#app {
  margin: 0;
  width: 100%;
  height: 100%;
  overflow: hidden;
  background: transparent;
}

.app {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  background: transparent;
}
</style>

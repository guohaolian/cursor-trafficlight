<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import TrafficLight from "./components/TrafficLight.vue";
import type { EffectiveStatus } from "./types";

const defaultStatus: EffectiveStatus = {
  status: "idle",
  reason: "",
  isBlinking: false,
  cursorRunning: false,
  updatedAt: null,
};

const status = ref<EffectiveStatus>({ ...defaultStatus });
let unlisten: (() => void) | null = null;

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
  await refreshStatus();
  unlisten = await listen<EffectiveStatus>("status-changed", (event) => {
    status.value = event.payload;
  });
  window.addEventListener("mousedown", onDragRegionMouseDown);
});

onUnmounted(() => {
  unlisten?.();
  window.removeEventListener("mousedown", onDragRegionMouseDown);
});
</script>

<template>
  <div class="app" data-tauri-drag-region>
    <TrafficLight :status="status" />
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

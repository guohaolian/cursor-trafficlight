export type TrafficStatus = "idle" | "working" | "done" | "waiting";

export interface EffectiveStatus {
  status: TrafficStatus;
  reason: string;
  isBlinking: boolean;
  cursorRunning: boolean;
  updatedAt: string | null;
}

export const STATUS_HINTS: Record<TrafficStatus, string> = {
  idle: "空闲",
  working: "Codex 正在干活，先别催",
  done: "任务完成，可以验收",
  waiting: "等你回复、确认、授权或补文件",
};

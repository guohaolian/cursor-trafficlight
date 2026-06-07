export type TrafficStatus = "idle" | "working" | "done" | "waiting";

export type WorkingPhase = "thinking" | "generating" | "tooling";

export interface EffectiveStatus {
  status: TrafficStatus;
  reason: string;
  workingPhase: WorkingPhase | null;
  isBlinking: boolean;
  cursorRunning: boolean;
  updatedAt: string | null;
}

export const STATUS_HINTS: Record<TrafficStatus, string> = {
  idle: "空闲",
  working: "Agent 正在工作",
  done: "任务完成，可以验收",
  waiting: "等你回复、确认、授权或补文件",
};

export const WORKING_PHASE_HINTS: Record<WorkingPhase, string> = {
  thinking: "AI 正在思考",
  generating: "AI 正在生成",
  tooling: "正在调用工具",
};

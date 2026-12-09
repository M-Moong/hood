import { invoke } from "@tauri-apps/api/core";

export interface AppInfo {
  name: string;
  version: string;
}
export interface Lesson {
  id: string;
  title: string;
  minutes: number;
}
export interface Course {
  id: string;
  title: string;
  description: string;
  lessons: Lesson[];
}
export interface Entry {
  lessonId: string;
  /** Unix epoch 밀리초 */
  at: number;
}
export interface Learning {
  courses: Course[];
  completions: Entry[];
  recent: Entry[];
}
export interface Settings {
  theme: "dark" | "light";
  fontSize: "small" | "medium" | "large";
}

export const getAppInfo = () => invoke<AppInfo>("app_info");
export const getLearning = () => invoke<Learning>("get_learning");
export const openLesson = (lessonId: string) => invoke<string>("open_lesson", { lessonId });
export const completeLesson = (lessonId: string) => invoke<void>("complete_lesson", { lessonId });
export const getSettings = () => invoke<Settings>("get_settings");
export const setSettings = (settings: Settings) => invoke<void>("set_settings", { settings });
export const exportProgress = () => invoke<string>("export_progress");
export const resetAll = () => invoke<void>("reset_all");

export interface LabSummary {
  id: string;
  title: string;
  summary: string;
  minutes: number;
  goals: number;
  completed: boolean;
  /** 처음 완료한 시각(Unix epoch 밀리초). 미완료면 null */
  completedAt: number | null;
}
export interface LabStarted {
  session: string;
  labId: string;
  title: string;
  intro: string;
  goals: { id: string; text: string }[];
  done: boolean[];
  hintsTotal: number;
  prompt: string;
}
export interface LabReply {
  output: string;
  clear: boolean;
  prompt: string;
  done: boolean[];
  completed: boolean;
  /** 완료했는데 진행도를 저장하지 못했다. */
  saveFailed: boolean;
}
export interface HintReply {
  hint: string | null;
  shown: number;
  total: number;
}

export const listLabs = () => invoke<LabSummary[]>("list_labs");
export const startLab = (labId: string) => invoke<LabStarted>("start_lab", { labId });
export const labInput = (session: string, line: string) =>
  invoke<LabReply>("lab_input", { session, line });
export const labHint = (session: string) => invoke<HintReply>("lab_hint", { session });
export const resetLab = (session: string) => invoke<LabStarted>("reset_lab", { session });
export const stopLab = (session: string) => invoke<void>("stop_lab", { session });

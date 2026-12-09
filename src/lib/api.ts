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

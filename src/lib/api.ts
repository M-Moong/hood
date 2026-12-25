import { invoke } from "@tauri-apps/api/core";

export interface AppInfo {
  name: string;
  version: string;
}
export interface Settings {
  /** 화면 배율(%). */
  zoom: number;
  progressView: "cards" | "path";
  /** HoodMan 말투. 저장값이 없으면 "hoodman". */
  tone?: "hoodman" | "senior" | "host";
}

export const getAppInfo = () => invoke<AppInfo>("app_info");
export const getSettings = () => invoke<Settings>("get_settings");
export const setSettings = (settings: Settings) => invoke<void>("set_settings", { settings });
export const exportProgress = () => invoke<string>("export_progress");
export const resetAll = () => invoke<void>("reset_all");
export const importProgress = (content: string) => invoke<void>("import_progress", { content });
export const getLogDir = () => invoke<string>("log_dir");
export interface StartupNotice {
  kind: "recovered" | "newer" | "unavailable";
  path: string;
}
export const getStartupNotice = () => invoke<StartupNotice | null>("startup_notice");
/** 새 버전이 있으면 그 버전, 없으면 null. */
export const checkUpdate = () => invoke<string | null>("check_update");
export const installUpdate = () => invoke<void>("install_update");

export interface Piece {
  text: string;
  label: string;
  /** 그림마다 하나. */
  accent: boolean;
}
export interface Card {
  id: string;
  title: string;
  body: string;
  /** 도감 카드에 보이는 대표 명령 한 줄. */
  command: string;
  figure: Piece[];
  /** "더 보기" 본문(마크다운). */
  more: string | null;
}
export interface Mission {
  id: string;
  title: string;
  minutes: number;
  /** 보스: 일반 미션을 모두 끝내야 열린다. */
  placement: boolean;
  cards: Card[];
}
export interface Track {
  id: string;
  title: string;
  description: string;
  /** 보스가 맨 뒤. 비어 있으면 준비 중. */
  missions: Mission[];
}
export interface Completion {
  missionId: string;
  /** Unix epoch 밀리초 */
  at: number;
  assisted: boolean;
}
export interface Overview {
  tracks: Track[];
  completions: Completion[];
  introSeen: boolean;
}
export interface LogEntry {
  prompt: string;
  line: string;
  output: string;
  clear: boolean;
}

export interface MissionStarted {
  session: string;
  missionId: string;
  briefing: string;
  goals: { id: string; text: string }[];
  done: boolean[];
  prompt: string;
  nudge: string;
  /** 보스: 힌트·목표 달성 표시가 없고 `checkMission`으로 채점한다. */
  placement: boolean;
  /** 저장된 진행을 이어 받았다(시작 연출 생략). */
  resumed: boolean;
  /** 이어 받은 입력과 그때의 출력. */
  log: LogEntry[];
  hints: Hint[];
  /** 남은 목표에 필요한 파일을 잃은 상태. */
  missing: boolean;
}
/** 목표 하나(한 줄로 여럿을 이루면 그 묶음)의 비교. */
export interface ResultSection {
  /** 목표 순번(0부터). */
  goals: number[];
  commands: string[];
  answer: string[];
}
export interface MissionResult {
  assisted: boolean;
  /** 이 스테이지에 쓴 시간(초). 앱을 닫아 둔 시간은 빠진다. */
  secs: number;
  /** 목표 순서대로, 내가 친 명령과 모범 답안. */
  sections: ResultSection[];
  line: string;
  explain: string[];
  /** 끝냈는데 진행도를 저장하지 못했다. */
  saveFailed: boolean;
}
export interface MissionReply {
  output: string;
  clear: boolean;
  screens: Screen[];
  prompt: string;
  done: boolean[];
  failed: boolean;
  /** 흔한 실수일 때 HoodMan의 한마디. */
  mistake: string | null;
  /** 남은 목표에 필요한 파일을 잃은 상태. */
  missing: boolean;
  /** 이번 입력으로 끝냈을 때만 있다. */
  result: MissionResult | null;
  /** 보스: 이번 입력으로 되돌릴 수 없는 실수를 했다. */
  gameOver: boolean;
  /** 게임오버에서, 왜 파일을 잃었는지 설명할 수 있을 때. */
  reason: string | null;
}
export type Checked =
  | { type: "cleared"; result: MissionResult }
  /** 새 환경에서 처음부터. */
  | { type: "failed"; line: string; met: number; restarted: MissionStarted };
export interface Hint {
  /** 목표 순번(0부터) */
  goal: number;
  /** 1 방향, 2 명령 이름, 3 정답 명령 */
  level: number;
  text: string;
}

export const getMissions = () => invoke<Overview>("get_missions");
export const markIntroSeen = () => invoke<void>("mark_intro_seen");
export const startMission = (missionId: string) =>
  invoke<MissionStarted>("start_mission", { missionId });
/** 전체 화면으로 열 것. */
export type Screen =
  | { kind: "less"; name: string | null; text: string; numbers: boolean; chop: boolean }
  | { kind: "more"; text: string }
  | { kind: "nano"; name: string | null; text: string; message: string };

/** nano의 저장은 `\0이름\0내용` 줄로 보낸다. 채점과 진행 저장이 다른 명령과 같다. */
export const saveLine = (name: string, text: string) => `\0${name}\0${text}`;

export const missionInput = (session: string, line: string) =>
  invoke<MissionReply>("mission_input", { session, line });
/** Tab 완성: 커서 자리에 넣을 글자와, 후보가 여럿일 때 보여 줄 이름. */
export interface TabCompletion {
  insert: string;
  options: string[];
}
export const missionComplete = (line: string) =>
  invoke<TabCompletion>("mission_complete", { line });
export const missionHint = (session: string) => invoke<Hint | null>("mission_hint", { session });
export const checkMission = (session: string) => invoke<Checked>("check_mission", { session });
export const resetMission = (session: string) =>
  invoke<MissionStarted>("reset_mission", { session });
export const stopMission = (session: string) => invoke<void>("stop_mission", { session });

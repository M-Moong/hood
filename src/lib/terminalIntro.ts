const CRIMSON = "\x1b[38;2;229;56;59m";
const DIM = "\x1b[2m";
const RESET = "\x1b[0m";
const red = (s: string) => `${CRIMSON}${s}${RESET}`;

/** 가로가 이 값 미만이면 그림 없이 한 줄 인사만 쓴다. */
export const MIN_ART_COLS = 60;
/** 그림 옆에 인사를 나란히 놓을 수 있는 가로 폭. */
const SIDE_COLS = 72;

const art = (eye: string, hood: string) => [
  "    /\\       /\\",
  "   /  \\_____/  \\",
  `  |   ${eye}   ${eye}   |`,
  "  |    ___    |",
  " /|___________|\\",
  `| |  [ ${hood} ] | |`,
  " '-------------'",
];

/** HoodMan 배너. 눈과 Hood 글자만 진홍색. */
export function hoodmanBanner(cols: number, greeting: string, short: string): string {
  if (cols < MIN_ART_COLS) return `${red(short)}\r\n`;
  const lines = art(red("◉"), red("Hood"));
  if (cols >= SIDE_COLS) lines[2] += `     ${greeting}`;
  else lines.push("", greeting);
  return `${lines.join("\r\n")}\r\n`;
}

export interface Step {
  delay: number;
  text: string;
}

/** 깜빡임 → 부팅 줄 → 배너 → 인사. 합계 약 1.5초. */
export function introSteps(boot: readonly string[], banner: string, hello: string): Step[] {
  return [
    { delay: 0, text: "\x1b[?25l█" },
    { delay: 250, text: "\b \b" },
    { delay: 150, text: "█" },
    { delay: 250, text: "\b \b\x1b[?25h" },
    ...boot.map((l) => ({ delay: 130, text: `${DIM}${l}${RESET}\r\n` })),
    { delay: 150, text: `\r\n${banner}` },
    { delay: 120, text: `${hello}\r\n` },
  ];
}

/** 연출을 생략할 때: 부팅 줄 없이 배너와 인사만. */
export const introInstant = (banner: string, hello: string) => `${banner}${hello}\r\n`;

/** 프롬프트 `user@host:path$ `를 색으로 구분한다. 모르는 모양이면 그대로 둔다. */
export function paintPrompt(prompt: string): string {
  const m = /^([^@\s]+@[^:\s]+):(\S*?)([$#] )$/.exec(prompt);
  return m ? `\x1b[1;32m${m[1]}${RESET}:\x1b[34m${m[2]}${RESET}${m[3]}` : prompt;
}

/** 프롬프트를 화면에 쓰기 전에 사용자 설정·빌드 종류로 연출 여부를 정한다. */
export const skipIntro = () =>
  import.meta.env.VITE_E2E === "1" ||
  !!window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;

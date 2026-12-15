import { cells } from "./lineEditor";

// 미션 시작 연출. [직전 조각 뒤 대기(ms), 화면에 쓸 글자] 목록을 만드는 순수 함수.
export type Step = [delay: number, text: string];

const LOGO = [
  "██╗  ██╗ ██████╗  ██████╗ ██████╗",
  "██║  ██║██╔═══██╗██╔═══██╗██╔══██╗",
  "███████║██║   ██║██║   ██║██║  ██║",
  "██╔══██║██║   ██║██║   ██║██║  ██║",
  "██║  ██║╚██████╔╝╚██████╔╝██████╔╝",
  "╚═╝  ╚═╝ ╚═════╝  ╚═════╝ ╚═════╝",
];
const LOGO_WIDTH = Math.max(...LOGO.map((l) => l.length));
const SMALL_LOGO = ["[ HOOD ]"];

const CONNECT = ["connecting to hoodlab", "loading mission", "mounting sandbox"];

const RED = "\x1b[31m";
const OFF = "\x1b[0m";

const stageLabel = (stage: number) => `STAGE ${String(stage).padStart(2, "0")}`;

/** 진홍 박스: 라벨 줄 아래에 제목을 타자 치듯 찍는다. */
function boxSteps(label: string, title: string, boss: boolean): Step[] {
  const steps: Step[] = [];
  // 스테이지 박스. 한글은 2칸이라 오른쪽 테두리는 `cells`로 맞춘다.
  const inner = Math.max(cells(label), cells(title)) + 4;
  const edge = `${RED}│${OFF}`;
  const rest = (used: number) => `${" ".repeat(inner - used)}${edge}\r\n`;
  // 보스는 진홍 배경. 배경 여백 한 칸씩이 있어도 글자는 제목과 같은 열에서 시작한다.
  const head = !boss ? `  \x1b[1;31m${label}${OFF}` : ` \x1b[1;41m ${label} ${OFF}`;
  steps.push([120, `${RED}┌${"─".repeat(inner)}┐${OFF}\r\n`]);
  steps.push([120, `${edge}${head}${rest(cells(label) + (boss ? 3 : 2))}`], [120, `${edge}  `]);
  const letters = Array.from(title);
  const typing = Math.min(50, 800 / letters.length);
  letters.forEach((ch, i) => steps.push([i ? typing : 0, ch]));
  steps.push([0, rest(cells(title) + 2)], [120, `${RED}└${"─".repeat(inner)}┘${OFF}\r\n`]);
  return steps;
}

/** 일반 스테이지 클리어 연출: "STAGE NN CLEAR" 박스와 HoodMan 한마디, 그리고 프롬프트. */
export function clearSteps(stage: number, title: string, quip: string, prompt: string): Step[] {
  return [
    [0, "\x1b[?25l\r\n"],
    ...boxSteps(`${stageLabel(stage)} CLEAR`, title, false),
    [250, `\r\n${RED}HoodMan${OFF}: ${quip}\r\n`],
    [120, `\r\n${prompt}\x1b[?25h`],
  ];
}

/** `stage`는 트랙 안 순서, 0이면 보스(BOSS STAGE). `cols`가 좁으면 작은 로고를 쓴다. 마지막 조각까지 다 쓰면 프롬프트와 커서가 남는다. */
export function introSteps(cols: number, stage: number, title: string, prompt: string): Step[] {
  const steps: Step[] = [[0, "\x1b[?25l"]];
  CONNECT.forEach((line, i) => {
    steps.push([i ? 130 : 350, `[*] ${line}...`], [220, " [ok]\r\n"]);
  });
  const logo = cols > LOGO_WIDTH ? LOGO : SMALL_LOGO;
  steps.push([250, `\r\n\x1b[31m${logo.join("\r\n")}\x1b[0m\r\n\r\n`]);
  const label = stage ? stageLabel(stage) : "BOSS STAGE";
  steps.push(...boxSteps(label, title, !stage));
  steps.push([120, `\r\n${prompt}\x1b[?25h`]);
  return steps;
}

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

const CONNECT = ["connecting to hood", "loading mission", "mounting sandbox"];

/** `cols`가 좁으면 작은 로고를 쓴다. 마지막 조각까지 다 쓰면 프롬프트와 커서가 남는다. */
export function introSteps(cols: number, title: string, prompt: string): Step[] {
  const steps: Step[] = [[0, "\x1b[?25l"]];
  CONNECT.forEach((line, i) => {
    steps.push([i ? 130 : 350, `[*] ${line}...`], [220, " [ok]\r\n"]);
  });
  const logo = cols > LOGO_WIDTH ? LOGO : SMALL_LOGO;
  steps.push([250, `\r\n\x1b[31m${logo.join("\r\n")}\x1b[0m\r\n\r\n`]);
  const letters = Array.from(title);
  const typing = Math.min(50, 900 / letters.length);
  letters.forEach((ch, i) => steps.push([i ? typing : 300, ch]));
  steps.push([250, `\r\n\r\n${prompt}\x1b[?25h`]);
  return steps;
}

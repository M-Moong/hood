import engine from "../../crates/core-lab-engine/src/cmds.rs?raw";
import { ko } from "./ko";

test("화면에 적는 명령 목록이 실습 엔진이 지원하는 명령과 같다", () => {
  const list = engine.match(/pub const COMMANDS: &\[&str\] = &\[([^\]]*)\]/)![1]!;
  const exec = engine.slice(engine.indexOf("fn exec("), engine.indexOf("fn unknown("));
  // COMMANDS 밖에서 미션에 따라 열리는 명령(`"curl" if …`).
  const gated = [...exec.matchAll(/"(\w+)" if /g)].map((m) => m[1]!);
  const supported = [...[...list.matchAll(/"(\w+)"/g)].map((m) => m[1]!), ...gated];
  const shown = Object.values(ko.home.commandGroups)
    .flatMap((groups) => Object.values(groups).flat())
    .flatMap(([command]) => command.split(/, | \/ /))
    .map((c) => c.split(" ")[0]!)
    // 옵션 조각(-I)과 연산자(|, >, *, a && b)는 명령 이름이 아니다.
    .filter((name) => /^[a-z][a-z0-9]+$/.test(name));
  expect([...new Set(shown)].sort()).toEqual(supported.sort());
});

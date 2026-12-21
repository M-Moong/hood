import engine from "../../crates/core-lab-engine/src/cmds.rs?raw";
import opts from "../../crates/core-lab-engine/src/opts.rs?raw";
import net from "../../crates/core-lab-engine/src/net.rs?raw";
import examples from "../pages/commands.json";
import { ko } from "./ko";

test("화면에 적는 명령 목록이 실습 엔진이 지원하는 명령과 같다", () => {
  const list = engine.match(/pub const COMMANDS: &\[&str\] = &\[([^\]]*)\]/)![1]!;
  const exec = engine.slice(engine.indexOf("fn exec("), engine.indexOf("fn unknown("));
  // COMMANDS 밖에서 미션에 따라 열리는 명령(`"curl" if …`).
  const gated = [...exec.matchAll(/"(\w+)" if /g)].map((m) => m[1]!);
  // net: 블록이 있는 미션에서 열리는 명령(net.rs의 COMMANDS).
  const netList = net.match(/pub\(crate\) const COMMANDS: &\[&str\] = &\[([^\]]*)\]/)![1]!;
  const supported = [
    ...new Set([
      ...[...list.matchAll(/"(\w+)"/g)].map((m) => m[1]!),
      ...gated,
      ...[...netList.matchAll(/"(\w+)"/g)].map((m) => m[1]!),
    ]),
  ];
  const shown = ko.commandPage.groups
    .flatMap((group) => group.rows)
    .flatMap(([command]) => command.split(/, | \/ /))
    .map((c) => c.split(" ")[0]!)
    // 옵션 조각(-I)과 연산자(|, >, *, a && b)는 명령 이름이 아니다.
    .filter((name) => /^[a-z][a-z0-9]+$/.test(name));
  expect([...new Set(shown)].sort()).toEqual(supported.sort());
});

test("명령어 페이지의 모든 줄에 예시가 있다", () => {
  const rows = ko.commandPage.groups.flatMap((group) => group.rows).map(([command]) => command);
  expect(Object.keys(examples.examples).sort()).toEqual([...rows].sort());
});

test("옵션 뜻에 적은 옵션은 모두 엔진 도움말(help_of)이 적은 옵션이다", () => {
  const help = opts.slice(opts.indexOf("fn help_of("), opts.indexOf("#[cfg(test)]"));
  // `"이름" =>` 또는 `"a" | "b" =>`부터 다음 명령 줄(들여쓰기 8칸 따옴표)까지가 그 명령의 도움말.
  const helpOf = (name: string) => {
    const at = help.search(new RegExp(`\\n {8}(?:"\\w+" \\| )*"${name}"`));
    const rest = help.slice(at + 1);
    return rest.slice(0, rest.search(/\n {8}"(?!\w+" \|)/) + 1 || undefined);
  };
  const withOptions = ko.commandPage.groups.flatMap((g) => g.rows).filter((row) => row[2]);
  expect(withOptions.length).toBeGreaterThan(0);
  for (const [command, , options] of withOptions) {
    const texts = command.split(" / ").map((part) => helpOf(part.split(/[ ,]/)[0]!));
    for (const [flag] of options!) {
      const found = new RegExp(`(?<![\\w-])${flag}(?![\\w-])`);
      expect(
        texts.some((t) => found.test(t)),
        `${command}의 ${flag}`,
      ).toBe(true);
    }
  }
});

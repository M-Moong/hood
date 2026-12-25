import { readdirSync, readFileSync, realpathSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { render } from "@testing-library/react";
import { Inline, Markdown } from "./Markdown";

// shortcut: scripts/ui.mjs처럼 vite가 이미 깐 yaml을 빌려 쓴다. 안 잡히면 devDependency로 추가.
const { parse } = createRequire(
  realpathSync(createRequire(import.meta.url).resolve("vite/package.json")),
)("yaml");
const root = path.resolve("content/missions");
const read = (file: string) => parse(readFileSync(path.join(root, file), "utf8"));

interface Mission {
  briefing: string;
  nudge?: string;
  fail_lines?: string[];
  mistakes?: { line: string }[];
  goals: { text: string; hint?: { direction: string; command: string } }[];
  success: { line: string; assisted?: string; explain: string[] };
}
const missions: Mission[] = readdirSync(root, { recursive: true, encoding: "utf8" })
  .filter((f) => f.includes(path.sep) && f.endsWith(".yaml"))
  .map(read);

test("모든 미션의 목표, 실수 안내, 힌트, 결과 창 문구에 백틱이 글자로 남지 않는다", () => {
  expect(missions).toHaveLength(71);
  // 화면이 Inline으로 그리는 문구
  const plain = missions.flatMap((m) => [
    ...m.goals.map((g) => g.text),
    ...(m.mistakes ?? []).map((x) => x.line),
    ...(m.fail_lines ?? []),
    m.nudge ?? "",
    m.success.line,
    m.success.assisted ?? "",
  ]);
  plain.push(...(read("fail-lines.yaml") as string[]));
  // 화면이 Markdown으로 그리는 문구
  const markdown = missions.flatMap((m) => [
    m.briefing,
    ...m.success.explain,
    ...m.goals.flatMap((g) => (g.hint ? [g.hint.direction, g.hint.command] : [])),
  ]);
  const { container } = render(
    <>
      {plain.map((s, i) => (
        <Inline key={i}>{s}</Inline>
      ))}
      {markdown.map((s, i) => (
        <Markdown key={i}>{s}</Markdown>
      ))}
    </>,
  );
  expect(container.textContent).not.toContain("`");
});

test("짝 없는 백틱과 $( )는 그대로 둔다", () => {
  const { container } = render(<Inline>{"`echo $(id)` 와 ` 하나, app/*"}</Inline>);
  expect(container.textContent).toBe("echo $(id) 와 ` 하나, app/*");
  expect(container.querySelector("code")).toHaveTextContent("echo $(id)");
});

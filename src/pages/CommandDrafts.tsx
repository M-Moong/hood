// 홈 "명령어 설명" 배치 시안 3가지. 개발 빌드에서만 보인다(?commands=a|b|c).
// shortcut: 고르기 전 시안이라 글을 여기 둔다. 고른 안만 남기고 글은 i18n/ko.ts로 옮긴다.
import { ChevronDown, Search } from "lucide-react";
import { useState, type ReactNode } from "react";
import { Command } from "@/components/Command";
import { Figure } from "@/components/Figure";
import { ko } from "@/i18n/ko";
import { cn } from "@/lib/utils";
// 예시 명령과 출력. crates/core-content/tests/home_guide.rs가 실습 엔진과 대조한다.
import data from "./commands.json";

type Group = { title: string; only?: string; rows: readonly (readonly [string, string])[] };
const groups: readonly Group[] = ko.home.commandGroups;

function example(key: string) {
  const { pieces, output } = data.examples[key as keyof typeof data.examples];
  return {
    pieces: pieces.map((p) => ({ accent: false, ...p })),
    command: pieces.map((p) => p.text).join(" "),
    output: output.trimEnd(),
  };
}

const drafts = [
  ["", "현재"],
  ["a", "A 목록+상세"],
  ["b", "B 카드"],
  ["c", "C 치트시트"],
] as const;

export function CommandDrafts({ children }: { children: ReactNode }) {
  // 처음 값만 주소에서 읽는다. 앱 창에는 주소창이 없어 버튼으로 바꾼다.
  const [draft, setDraft] = useState(
    () => new URLSearchParams(location.search).get("commands") ?? "",
  );
  const Draft = { a: MasterDetail, b: Cards, c: CheatSheet }[draft];
  return (
    <>
      <div role="group" aria-label="배치 시안(개발용)" className="mb-4 flex flex-wrap gap-1">
        {drafts.map(([id, label]) => (
          <button
            key={id}
            type="button"
            aria-pressed={draft === id}
            onClick={() => setDraft(id)}
            className={cn(
              "rounded-md border border-dashed px-2 py-0.5 text-[0.75rem]",
              draft === id ? "border-warning text-warning" : "border-border text-muted",
            )}
          >
            {label}
          </button>
        ))}
      </div>
      {Draft ? <Draft /> : children}
    </>
  );
}

function Output({ command, output }: { command: string; output: string }) {
  return (
    <div className="min-w-0">
      <Command>{command}</Command>
      <Pre>{output}</Pre>
    </div>
  );
}

/** 터미널 출력: 칸 맞춤을 지키려고 줄을 바꾸지 않고 가로로 민다. */
function Pre({ children }: { children: string }) {
  return (
    <pre tabIndex={0} className="overflow-x-auto font-mono text-[0.8125rem] text-secondary">
      {children}
    </pre>
  );
}

function GroupTitle({ n, group }: { n: number; group: Group }) {
  return (
    <span className="flex flex-wrap items-baseline gap-x-2 font-semibold">
      <span aria-hidden className="font-mono text-accent-hover">
        {String(n).padStart(2, "0")}
      </span>
      {group.title}
      {group.only && <span className="text-[0.75rem] font-normal text-warning">{group.only}</span>}
    </span>
  );
}

/* ── A: 왼쪽 용도별 명령 칩, 오른쪽에 고른 명령의 조각 그림과 출력 ── */

function MasterDetail() {
  const [picked, setPicked] = useState("find 폴더 -name '*.txt'");
  const meaning = groups.flatMap((g) => g.rows).find(([command]) => command === picked)![1];
  const shown = example(picked);
  return (
    // 좁으면 flex: 상세가 화면 아래에 붙는다(grid 칸 안에서는 sticky가 안 먹는다).
    <div className="flex flex-col gap-6 @3xl:grid @3xl:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
      <ol className="grid content-start gap-4">
        {groups.map((group, i) => (
          <li key={group.title}>
            <h3 className="mb-1.5">
              <GroupTitle n={i + 1} group={group} />
            </h3>
            <ul className="flex flex-wrap gap-1.5">
              {group.rows.map(([command]) => (
                <li key={command}>
                  <button
                    type="button"
                    aria-pressed={picked === command}
                    onClick={() => setPicked(command)}
                    className={cn(
                      "rounded-md border px-2 py-1 text-left font-mono text-[0.8125rem]",
                      picked === command
                        ? "border-accent bg-accent/25 text-primary"
                        : "border-border text-secondary hover:bg-raised hover:text-primary",
                    )}
                  >
                    {command}
                  </button>
                </li>
              ))}
            </ul>
          </li>
        ))}
      </ol>
      <div
        aria-live="polite"
        className="sticky -bottom-4 max-h-[55vh] overflow-y-auto border-t border-accent bg-bg py-3 sm:-bottom-6 @3xl:top-0 @3xl:bottom-auto @3xl:max-h-screen @3xl:self-start @3xl:border-t-0 @3xl:border-l @3xl:border-l-border @3xl:pl-6"
      >
        <code className="font-mono text-[0.8125rem] text-danger">{picked}</code>
        <p className="text-[1.0625rem] font-semibold break-keep">{meaning}</p>
        <Figure pieces={shown.pieces} />
        <div className="rounded-md bg-panel p-3">
          <Output command={shown.command} output={shown.output} />
        </div>
      </div>
    </div>
  );
}

/* ── B: 용도별 스테이지 카드. 누르면 그 자리에서 명령마다 예시와 출력이 펼쳐진다 ── */

/** 접힌 카드에 미리 보여 줄 명령(용도마다 하나). */
const showcase = new Set([
  "find 폴더 -name '*.txt'",
  "mkdir [-p] 폴더",
  "uniq [-c -d -u]",
  "chmod 모드 파일",
  "a | b",
  "curl 주소",
  "sqlite3 -column 파일 …",
]);

/** 명령 이름만(연산자·옵션 조각은 뺀다). */
const names = (group: Group) => [
  ...new Set(
    group.rows
      .flatMap(([command]) => command.split(/, | \/ /))
      .map((c) => c.split(" ")[0]!)
      .filter((name) => /^[a-z][a-z0-9]+$/.test(name)),
  ),
];

function Cards() {
  const [open, setOpen] = useState<string | null>(null);
  return (
    // dense: 펼친 카드가 한 줄을 다 써도 빈칸은 뒤 카드가 채운다.
    <ol className="grid grid-flow-row-dense items-start gap-3 @xl:grid-cols-2 @4xl:grid-cols-4">
      {groups.map((group, i) => {
        const isOpen = open === group.title;
        const sample = example(group.rows.find(([command]) => showcase.has(command))![0]);
        return (
          <li
            key={group.title}
            className={cn(
              "min-w-0 self-stretch rounded-lg border bg-panel",
              isOpen ? "col-span-full border-accent" : "border-border hover:border-control",
            )}
          >
            <button
              type="button"
              aria-expanded={isOpen}
              onClick={() => setOpen(isOpen ? null : group.title)}
              className={cn("flex w-full flex-col gap-2 p-3 text-left", !isOpen && "h-full")}
            >
              <span className="flex w-full items-start justify-between gap-2">
                <GroupTitle n={i + 1} group={group} />
                <ChevronDown
                  aria-hidden
                  className={cn("size-4 shrink-0 text-muted", isOpen && "rotate-180")}
                />
              </span>
              {!isOpen && (
                <>
                  <span className="block w-full min-w-0 overflow-hidden">
                    <Command>{sample.command}</Command>
                    <span className="line-clamp-4 font-mono text-[0.8125rem] break-all whitespace-pre-wrap text-secondary">
                      {sample.output}
                    </span>
                  </span>
                  <span className="mt-auto line-clamp-2 font-mono text-[0.75rem] text-muted">
                    {names(group).join(" · ")}
                  </span>
                </>
              )}
            </button>
            {isOpen && (
              <ul className="columns-[18rem] gap-6 border-t border-border px-3 pt-3 pb-1">
                {group.rows.map(([command, meaning]) => (
                  <li key={command} className="mb-4 break-inside-avoid">
                    <p className="flex flex-wrap items-baseline gap-x-2 break-keep">
                      <code className="font-mono text-[0.8125rem] text-danger">{command}</code>
                      <span className="text-[0.75rem] text-muted">{meaning}</span>
                    </p>
                    <div className="mt-1 border-l-2 border-border pl-2">
                      <Output {...example(command)} />
                    </div>
                  </li>
                ))}
              </ul>
            )}
          </li>
        );
      })}
    </ol>
  );
}

/* ── C: 치트시트. 검색창과 용도별 표(명령 | 뜻 | 예시) ── */

function CheatSheet() {
  const [query, setQuery] = useState("");
  const needle = query.trim().toLowerCase();
  const found = groups
    .map((group, i) => ({
      n: i + 1,
      group,
      rows: group.rows.filter(([command, meaning]) =>
        [group.title, command, meaning, example(command).command]
          .join("\n")
          .toLowerCase()
          .includes(needle),
      ),
    }))
    .filter(({ rows }) => rows.length);
  return (
    <div>
      <label className="sticky -top-4 z-10 mb-3 sm:-top-6 flex items-center gap-2 border-b border-control bg-bg py-2 focus-within:border-accent">
        <Search aria-hidden className="size-4 text-muted" />
        <input
          type="search"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          aria-label="명령 검색"
          placeholder="명령이나 뜻으로 찾기 (예: 삭제, grep)"
          className="min-w-0 flex-1 bg-transparent placeholder:text-muted"
        />
        <span role="status" className="text-[0.75rem] text-muted">
          {found.reduce((sum, { rows }) => sum + rows.length, 0)}개
        </span>
      </label>
      {!found.length && <p className="text-muted">맞는 명령이 없어요.</p>}
      {found.map(({ n, group, rows }) => (
        <table
          key={group.title}
          className="mb-5 block w-full text-left @2xl:table @2xl:table-fixed"
        >
          <caption className="block border-b border-control pb-1 text-left @2xl:table-caption">
            <GroupTitle n={n} group={group} />
          </caption>
          {/* 표마다 칸 폭이 같게. sr-only 머리글은 폭을 못 정한다. */}
          <colgroup>
            <col className="w-[24%]" />
            <col className="w-[22%]" />
            <col />
          </colgroup>
          <thead className="sr-only">
            <tr>
              <th>명령</th>
              <th>뜻</th>
              <th>예시</th>
            </tr>
          </thead>
          <tbody className="block @2xl:table-row-group">
            {rows.map(([command, meaning]) => {
              const sample = example(command);
              const lines = sample.output.split("\n").length;
              return (
                <tr
                  key={command}
                  className="block border-b border-border py-1 hover:bg-panel @2xl:table-row @2xl:py-0"
                >
                  <td className="block pr-3 align-top @2xl:table-cell @2xl:py-1.5">
                    <code className="font-mono text-[0.8125rem] text-danger">{command}</code>
                  </td>
                  <td className="block pr-3 align-top break-keep text-secondary @2xl:table-cell @2xl:py-1.5">
                    {meaning}
                  </td>
                  <td className="block align-top @2xl:table-cell @2xl:py-1.5">
                    <Command>{sample.command}</Command>
                    {lines === 1 ? (
                      <Pre>{sample.output}</Pre>
                    ) : (
                      <details>
                        <summary className="cursor-pointer text-[0.75rem] text-muted hover:text-primary">
                          출력 {lines}줄
                        </summary>
                        <Pre>{sample.output}</Pre>
                      </details>
                    )}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      ))}
    </div>
  );
}

import { ChevronDown, Search } from "lucide-react";
import { Fragment, useState } from "react";
import { Command, mono } from "@/components/Command";
import { ko } from "@/i18n/ko";
import { cn } from "@/lib/utils";
// 예시 명령과 출력. crates/core-content/tests/home_guide.rs가 실습 엔진과 대조한다.
import data from "@/pages/commands.json";

type Group = {
  title: string;
  chapter: string;
  only?: string;
  rows: readonly (readonly [string, string, (readonly [string, string])[]?])[];
};
const groups: readonly Group[] = ko.commandPage.groups;
const example = (key: string) => data.examples[key as keyof typeof data.examples];
const t = ko.commandPage.sheet;

/** 명령어 탭: 검색창과 용도별 묶음. 한 줄은 명령, 뜻, 예시. */
export function Commands() {
  const [query, setQuery] = useState("");
  const needle = query.trim().toLowerCase();
  const found = groups
    .map((group) => ({
      group,
      rows: group.rows.filter(([command, meaning, options]) =>
        [
          group.title,
          group.chapter,
          command,
          meaning,
          example(command).command,
          ...(options ?? []).flat(),
        ]
          .join("\n")
          .toLowerCase()
          .includes(needle),
      ),
    }))
    .filter(({ rows }) => rows.length);
  return (
    <div className="@container mx-auto w-full max-w-[68rem]">
      <h1 className="text-[1.25rem] font-semibold">{ko.nav.commands}</h1>
      <p className="mt-0.5 text-muted break-keep">{ko.commandPage.note}</p>
      {/* 음수 top: main의 안쪽 여백만큼 올려 화면 맨 위에 붙인다. */}
      <div className="sticky -top-4 z-10 bg-bg py-3 sm:-top-6">
        <label className="flex items-center gap-2 rounded-md border border-border bg-panel px-3 py-2 focus-within:border-accent">
          <Search aria-hidden className="size-4 text-muted" />
          <input
            type="search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            aria-label={t.search}
            placeholder={t.placeholder}
            // 초점 표시는 감싼 칸의 테두리. index.css의 전역 outline을 이겨야 해서 !를 붙인다.
            className="min-w-0 flex-1 bg-transparent outline-none! placeholder:text-muted"
          />
          {/* role="status"는 오늘의 한 문제 결과 몫이라 aria-live만 둔다. */}
          <span aria-live="polite" className="text-[0.75rem] text-muted">
            {t.count(found.reduce((sum, { rows }) => sum + rows.length, 0))}
          </span>
        </label>
      </div>
      {!found.length && <p className="text-muted">{t.none}</p>}
      <ol className="mt-3">
        {found.map(({ group, rows }) => (
          <li key={group.title} className="pb-8 last:pb-0">
            <h2 className="mb-3 flex flex-wrap items-baseline gap-x-3 border-b border-border pb-2 text-[1.0625rem] leading-snug font-semibold">
              {group.title}
              <span className="font-mono text-[0.75rem] font-normal text-muted">
                {group.chapter}
              </span>
              {group.only && (
                <span className="text-[0.75rem] font-normal text-warning">{group.only}</span>
              )}
            </h2>
            <ul className="grid gap-1.5">
              {rows.map(([command, meaning, options]) => (
                <li
                  key={command}
                  className="grid items-start gap-x-4 gap-y-1 @2xl:grid-cols-[15.5rem_14rem_minmax(0,1fr)]"
                >
                  <code className="w-fit rounded-md border border-border bg-panel px-2 py-1 font-mono text-[0.8125rem] whitespace-nowrap">
                    <Syntax text={command} />
                  </code>
                  <div className="break-keep text-secondary @2xl:py-1">
                    {meaning}
                    {options && (
                      <ul className="mt-0.5 flex flex-wrap gap-x-2.5 text-[0.75rem] leading-snug text-muted">
                        {options.map(([flag, what]) => (
                          <li key={flag}>
                            <code className="font-mono text-primary">{flag}</code> {what}
                          </li>
                        ))}
                      </ul>
                    )}
                  </div>
                  <Example {...example(command)} />
                </li>
              ))}
            </ul>
          </li>
        ))}
      </ol>
    </div>
  );
}

/** 명령 이름만 밝게, 인자와 자리표시는 흐리게. */
function Syntax({ text }: { text: string }) {
  return text.split(/(, | \/ )/).map((part, i) => {
    const words = part.split(" ");
    // "a | b", "명령 --help"는 앞 낱말이 자리표시라 다음 낱말이 이름이다. 홀수 칸은 구분자.
    // "-i / -I"의 뒤쪽처럼 옵션만 남은 조각은 이름이 아니다.
    const name =
      i % 2 || (i > 0 && part.startsWith("-"))
        ? -1
        : words[0] === "a" || words[0] === "명령"
          ? 1
          : 0;
    return words.map((word, at) => (
      <Fragment key={`${i}-${at}`}>
        {at > 0 && " "}
        <span className={at === name ? "font-semibold text-primary" : "text-muted"}>{word}</span>
      </Fragment>
    ));
  });
}

/** 터미널 블록 모양. 여러 줄 출력은 접어 둔다. */
function Example({ command, output }: { command: string; output: string }) {
  const text = output.trimEnd();
  const lines = text.split("\n").length;
  const pre = <pre className={cn(mono, "text-secondary")}>{text}</pre>;
  return (
    <div className="min-w-0 rounded-md border border-border bg-panel px-3 py-1">
      <Command>{command}</Command>
      {lines === 1 ? (
        pre
      ) : (
        <details className="group/out">
          <summary className="flex w-fit cursor-pointer list-none items-center gap-1 text-[0.75rem] text-muted hover:text-primary [&::-webkit-details-marker]:hidden">
            {t.output(lines)}
            <ChevronDown aria-hidden className="size-3 group-open/out:rotate-180" />
          </summary>
          {pre}
        </details>
      )}
    </div>
  );
}

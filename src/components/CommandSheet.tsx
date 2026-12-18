import { ChevronDown, Search } from "lucide-react";
import { Fragment, useState } from "react";
import { Command, mono } from "@/components/Command";
import { ko } from "@/i18n/ko";
import { cn } from "@/lib/utils";
// 예시 명령과 출력. crates/core-content/tests/home_guide.rs가 실습 엔진과 대조한다.
import data from "@/pages/commands.json";

type Group = { title: string; only?: string; rows: readonly (readonly [string, string])[] };
const groups: readonly Group[] = ko.home.commandGroups;
const example = (key: string) => data.examples[key as keyof typeof data.examples];
const t = ko.home.sheet;

/** 홈 흐름의 번호 마디와 다음 칸으로 잇는 세로선. 부모는 `group relative pl-12`. */
export function StepMark({ n }: { n: number }) {
  return (
    <>
      <span
        aria-hidden
        className="absolute top-0 left-0 grid size-8 place-items-center rounded-full border-2 border-accent font-mono font-semibold"
      >
        {n}
      </span>
      <span
        aria-hidden
        className="absolute top-9 bottom-1 left-[0.9375rem] w-0.5 bg-border group-last:hidden"
      />
    </>
  );
}

/** 치트시트: 검색창과 용도별 묶음. 한 줄은 명령, 뜻, 예시. */
export function CommandSheet() {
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
        {found.map(({ n, group, rows }) => (
          <li key={group.title} className="group relative pb-10 pl-12 last:pb-0">
            <StepMark n={n} />
            <h3 className="mb-3 flex min-h-8 flex-wrap items-center gap-x-3 text-[1.0625rem] leading-snug font-semibold">
              {group.title}
              {group.only && (
                <span className="text-[0.75rem] font-normal text-warning">{group.only}</span>
              )}
            </h3>
            <ul className="grid gap-2">
              {rows.map(([command, meaning]) => (
                <li
                  key={command}
                  className="grid items-start gap-x-4 gap-y-1 @2xl:grid-cols-[13rem_11rem_minmax(0,1fr)]"
                >
                  <code className="font-mono text-[0.8125rem] break-words @2xl:py-2">
                    <Syntax text={command} />
                  </code>
                  <span className="break-keep text-secondary @2xl:py-2">{meaning}</span>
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

/** 홈 위쪽의 터미널 블록과 같은 모양. 여러 줄 출력은 접어 둔다. */
function Example({ command, output }: { command: string; output: string }) {
  const text = output.trimEnd();
  const lines = text.split("\n").length;
  const pre = <pre className={cn(mono, "text-secondary")}>{text}</pre>;
  return (
    <div className="min-w-0 rounded-md bg-panel px-3 py-2">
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

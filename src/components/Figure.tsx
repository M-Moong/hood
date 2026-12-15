import { ko } from "@/i18n/ko";
import type { Piece } from "@/lib/api";
import { cn } from "@/lib/utils";

/** 조각 그림: 한 줄을 조각내 괄호선과 뜻을 붙인다. 좁으면 조각 단위로 줄을 바꾼다. */
export function Figure({ pieces }: { pieces: Piece[] }) {
  const length = pieces.reduce((n, p) => n + p.text.length, 0);
  return (
    <ul
      aria-label={ko.codex.figure}
      className={cn(
        "flex flex-wrap items-start justify-center gap-x-2 gap-y-4 rounded-md bg-bg px-4 py-5 leading-tight",
        length <= 14 ? "text-[2.25rem]" : length <= 32 ? "text-[1.375rem]" : "text-[1.0625rem]",
      )}
    >
      {pieces.map((p, i) => (
        <li key={i} className="flex max-w-full min-w-0 flex-col items-center text-center">
          <span
            className={cn(
              "max-w-full font-mono break-words whitespace-pre-wrap",
              p.accent && "text-accent-hover",
            )}
          >
            {p.text}
          </span>{" "}
          <span
            aria-hidden
            className={cn(
              "mt-1.5 h-2 w-full min-w-4 border-[1.5px] border-t-0",
              p.accent ? "border-accent" : "border-control",
            )}
          />
          <span
            className={cn(
              "pt-1.5 text-[0.8125rem]",
              p.accent ? "font-semibold text-primary" : "text-secondary",
            )}
          >
            {p.label}
          </span>
        </li>
      ))}
    </ul>
  );
}

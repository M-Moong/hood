import { BookOpen, ChevronRight } from "lucide-react";
import { useState, type ReactNode } from "react";
import { Markdown } from "@/components/Markdown";
import { ko } from "@/i18n/ko";
import type { Card } from "@/lib/api";
import { cn } from "@/lib/utils";

/** 높이·투명도 전환으로 접는다. reduced-motion은 index.css가 전환을 끈다. */
function Fold({ open, children }: { open: boolean; children: ReactNode }) {
  return (
    <div
      className={cn(
        "grid transition-[grid-template-rows,opacity,visibility] duration-200",
        open ? "grid-rows-[1fr] opacity-100" : "invisible grid-rows-[0fr] opacity-0",
      )}
    >
      <div className="min-h-0 min-w-0 overflow-hidden">{children}</div>
    </div>
  );
}

/** 미션 패널의 개념 카드 접기 행. */
export function CardToggle({ cards }: { cards: Card[] }) {
  const [open, setOpen] = useState(false);
  return (
    <div
      className={cn(
        "mt-5 rounded-md border transition-colors duration-200",
        open ? "border-control" : "border-border",
      )}
    >
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
        className="flex h-11 w-full cursor-pointer items-center gap-2 rounded-[5px] px-4 text-[0.875rem] font-semibold whitespace-nowrap hover:bg-raised"
      >
        <BookOpen className="size-4 shrink-0" aria-hidden />
        {ko.mission.cards}
        <span className="ml-auto text-[0.6875rem] font-normal text-muted">
          {ko.mission.cardsCount(cards.length)}
        </span>
        <ChevronRight
          className={cn(
            "size-4 shrink-0 text-muted transition-transform duration-200",
            open && "rotate-90",
          )}
          aria-hidden
        />
      </button>
      <Fold open={open}>
        <div className="grid gap-6 border-t border-border p-4">
          {cards.map((c) => (
            <ConceptCard key={c.id} card={c} bare />
          ))}
        </div>
      </Fold>
    </div>
  );
}

/** 개념 카드 한 장. "더 보기"는 예전 레슨 본문이다. bare는 접기 행 안: 상자 없이, 더 보기도 전환으로 연다. */
export function ConceptCard({ card, bare }: { card: Card; bare?: boolean }) {
  const [open, setOpen] = useState(false);
  const more = card.more && (
    <div className="mt-2 border-t border-border pt-2">
      <Markdown>{card.more}</Markdown>
    </div>
  );
  return (
    <article
      className={cn(
        "min-w-0",
        bare
          ? "text-[0.9375rem] leading-relaxed text-secondary"
          : "rounded-md border border-border bg-raised p-3",
      )}
    >
      <h3
        className={cn(
          "font-semibold",
          bare ? "mb-2 text-[1.0625rem] leading-snug text-primary" : "mb-1 text-[0.9375rem]",
        )}
      >
        {card.title}
      </h3>
      <Markdown>{card.body}</Markdown>
      {more &&
        (bare ? (
          <>
            <button
              type="button"
              aria-expanded={open}
              onClick={() => setOpen(!open)}
              className="mt-2 flex cursor-pointer items-center gap-1 text-secondary hover:text-primary"
            >
              <ChevronRight
                className={cn("size-4 transition-transform duration-200", open && "rotate-90")}
                aria-hidden
              />
              {ko.codex.more}
            </button>
            <Fold open={open}>{more}</Fold>
          </>
        ) : (
          <details className="mt-2">
            <summary className="cursor-pointer text-secondary hover:text-primary">
              {ko.codex.more}
            </summary>
            {more}
          </details>
        ))}
    </article>
  );
}

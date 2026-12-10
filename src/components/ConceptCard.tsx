import { Markdown } from "@/components/Markdown";
import { ko } from "@/i18n/ko";
import type { Card } from "@/lib/api";

/** 개념 카드 한 장. "더 보기"는 예전 레슨 본문이다. */
export function ConceptCard({ card }: { card: Card }) {
  return (
    <article className="min-w-0 rounded-md border border-border bg-raised p-3">
      <h3 className="mb-1 text-[0.9375rem] font-semibold">{card.title}</h3>
      <Markdown>{card.body}</Markdown>
      {card.more && (
        <details className="mt-2">
          <summary className="cursor-pointer text-secondary hover:text-primary">
            {ko.codex.more}
          </summary>
          <div className="mt-2 border-t border-border pt-2">
            <Markdown>{card.more}</Markdown>
          </div>
        </details>
      )}
    </article>
  );
}

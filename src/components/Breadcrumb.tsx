import { ChevronRight } from "lucide-react";
import { Link } from "react-router";
import { ko } from "@/i18n/ko";

/** 현재 위치. 마지막 항목은 현재 화면이라 링크가 아니다. */
export function Breadcrumb({ items }: { items: { label: string; to?: string }[] }) {
  return (
    <nav
      aria-label={ko.learning.breadcrumb}
      className="mb-4 flex flex-wrap items-center gap-1 text-muted"
    >
      {items.map((item, i) => (
        <span key={item.label} className="flex min-w-0 items-center gap-1">
          {i > 0 && <ChevronRight className="size-3.5 shrink-0" aria-hidden />}
          {item.to ? (
            <Link to={item.to} className="rounded-sm hover:text-primary hover:underline">
              {item.label}
            </Link>
          ) : (
            <span aria-current="page" className="truncate text-secondary">
              {item.label}
            </span>
          )}
        </span>
      ))}
    </nav>
  );
}

import {
  BookOpen,
  House,
  PanelLeftClose,
  PanelLeftOpen,
  Settings,
  SquareTerminal,
  TrendingUp,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { useRef, useState } from "react";
import { NavLink, Outlet, useLocation } from "react-router";
import { ko } from "@/i18n/ko";
import { useApplySettings } from "@/lib/settings";
import { cn } from "@/lib/utils";

/** short: 레일 아이콘 밑 라벨. label: 제목 바·접근성 이름. */
type Item = { to: string; label: string; short: string; icon: LucideIcon };
const groups: Item[][] = [
  [{ to: "/", label: ko.nav.home, short: ko.navShort.home, icon: House }],
  [
    { to: "/missions", label: ko.nav.missions, short: ko.navShort.missions, icon: SquareTerminal },
    { to: "/codex", label: ko.nav.codex, short: ko.navShort.codex, icon: BookOpen },
    { to: "/progress", label: ko.nav.progress, short: ko.navShort.progress, icon: TrendingUp },
  ],
  [{ to: "/settings", label: ko.nav.settings, short: ko.navShort.settings, icon: Settings }],
];
const items = groups.flat();

export function Layout() {
  useApplySettings();
  const main = useRef<HTMLElement>(null);
  const { pathname } = useLocation();
  const inMission = pathname.startsWith("/missions/");
  // undefined: 아직 누른 적 없음. 누른 뒤에는 반대쪽 버튼으로 포커스를 옮긴다.
  const [hidden, setHidden] = useState<boolean>();
  const here = items.find((i) => (i.to === "/" ? pathname === "/" : pathname.startsWith(i.to)));
  return (
    <div className="flex h-full">
      {/* 키보드 사용자가 사이드바를 매번 지나지 않게 한다. 링크 대신 버튼: 주소를 바꾸지 않고 포커스만 옮긴다. */}
      <button
        type="button"
        onClick={() => main.current?.focus()}
        className="sr-only focus:not-sr-only focus:absolute focus:z-10 focus:m-2 focus:rounded-md focus:bg-accent-solid focus:px-3 focus:py-1.5 focus:text-white"
      >
        {ko.skipToMain}
      </button>
      <nav
        hidden={hidden}
        aria-label={ko.sidebarLabel}
        className={cn(
          "w-14 shrink-0 flex-col overflow-y-auto border-r border-border bg-panel p-1",
          !hidden && "flex",
        )}
      >
        <div className="mb-1 border-b border-border pb-1">
          <div className="flex justify-center rounded-lg border border-border bg-bg p-0.5">
            <img src="/hoodman-icon.svg" alt={ko.appName} className="size-8 shrink-0" />
          </div>
        </div>
        {groups.map((g, i) => (
          <div
            key={i}
            className={cn("flex flex-col gap-1", i > 0 && "mt-1 border-t border-border pt-1")}
          >
            {g.map(({ to, label, short, icon: Icon }) => (
              <NavLink
                key={to}
                to={to}
                end={to === "/"}
                title={label}
                aria-label={label}
                className={({ isActive }) =>
                  cn(
                    "flex h-11 shrink-0 flex-col items-center justify-center gap-0.5 rounded-md text-[0.6875rem] leading-tight text-secondary hover:bg-raised hover:text-primary focus-visible:outline-2 focus-visible:outline-accent",
                    isActive &&
                      "bg-raised font-semibold text-primary shadow-[inset_3px_0_0_var(--accent)]",
                  )
                }
              >
                <Icon className="size-4 shrink-0" aria-hidden />
                <span>{short}</span>
              </NavLink>
            ))}
          </div>
        ))}
        <button
          // key: 다시 보일 때 새로 만들어 autoFocus가 걸리게 한다.
          key={String(hidden)}
          type="button"
          autoFocus={hidden === false}
          onClick={() => setHidden(true)}
          aria-label={ko.nav.collapse}
          aria-expanded
          title={ko.nav.collapse}
          className="mt-auto flex h-8 shrink-0 items-center justify-center rounded-md text-muted hover:bg-raised hover:text-primary"
        >
          <PanelLeftClose className="size-4" aria-hidden />
        </button>
      </nav>
      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex h-11 shrink-0 items-center gap-2 border-b border-border bg-panel px-4 sm:px-6">
          {hidden && (
            <button
              type="button"
              autoFocus
              onClick={() => setHidden(false)}
              aria-label={ko.nav.expand}
              aria-expanded={false}
              title={ko.nav.expand}
              className="-ml-2 rounded-md p-1.5 text-muted hover:bg-raised hover:text-primary"
            >
              <PanelLeftOpen className="size-4" aria-hidden />
            </button>
          )}
          <span className="text-muted">{ko.appName}</span>
          <span aria-hidden className="text-muted">
            /
          </span>
          <span className="truncate font-semibold text-primary">{here?.label}</span>
        </div>
        <main
          id="main"
          ref={main}
          tabIndex={-1}
          className={cn(
            "min-h-0 min-w-0 flex-1 outline-none",
            !inMission && "overflow-auto p-4 sm:p-6",
          )}
        >
          {inMission ? (
            <Outlet />
          ) : (
            <div className="mx-auto w-full max-w-[90rem]">
              <Outlet />
            </div>
          )}
        </main>
      </div>
    </div>
  );
}

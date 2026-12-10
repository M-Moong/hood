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
import { useCallback, useRef, useState, useSyncExternalStore } from "react";
import { NavLink, Outlet, useLocation } from "react-router";
import { ko } from "@/i18n/ko";
import { useApplySettings } from "@/lib/settings";
import { cn } from "@/lib/utils";

type Item = { to: string; label: string; icon: LucideIcon };
const groups: Item[][] = [
  [{ to: "/", label: ko.nav.home, icon: House }],
  [
    { to: "/missions", label: ko.nav.missions, icon: SquareTerminal },
    { to: "/codex", label: ko.nav.codex, icon: BookOpen },
    { to: "/progress", label: ko.nav.progress, icon: TrendingUp },
  ],
  [{ to: "/settings", label: ko.nav.settings, icon: Settings }],
];
const items = groups.flat();

/** 좁은 창에서는 사이드바를 아이콘만 남긴다. 미션 화면은 터미널이 넓도록 더 일찍 접는다. 버튼으로 직접 바꿀 수도 있다. */
function useCollapsed(query: string) {
  const subscribe = useCallback(
    (on: () => void) => {
      const mq = window.matchMedia(query);
      mq.addEventListener("change", on);
      return () => mq.removeEventListener("change", on);
    },
    [query],
  );
  const auto = useSyncExternalStore(subscribe, () => window.matchMedia(query).matches);
  // 직접 바꾼 값은 화면 조건이 그대로인 동안만 유지한다.
  const [manual, setManual] = useState<{ query: string; auto: boolean; value: boolean }>();
  const collapsed = manual?.query === query && manual.auto === auto ? manual.value : auto;
  return [collapsed, (value: boolean) => setManual({ query, auto, value })] as const;
}

export function Layout() {
  useApplySettings();
  const main = useRef<HTMLElement>(null);
  const { pathname } = useLocation();
  const inMission = pathname.startsWith("/missions/");
  const [collapsed, setCollapsed] = useCollapsed(
    inMission ? "(max-width: 1279px)" : "(max-width: 1023px)",
  );
  const here = items.find((i) => (i.to === "/" ? pathname === "/" : pathname.startsWith(i.to)));
  const Toggle = collapsed ? PanelLeftOpen : PanelLeftClose;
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
        aria-label={ko.sidebarLabel}
        className={cn(
          "flex shrink-0 flex-col border-r border-border bg-panel p-2",
          collapsed ? "w-14" : "w-52",
        )}
      >
        <div className="mb-2 border-b border-border pb-2">
          <div
            className={cn(
              "flex items-center gap-2.5 rounded-lg border border-border bg-bg p-1.5",
              collapsed && "justify-center p-0.5",
            )}
          >
            <img src="/hoodman-icon.svg" alt="" className="size-8 shrink-0" />
            {!collapsed && (
              <span className="text-[1.25rem] font-bold tracking-tight text-primary">
                {ko.appName}
              </span>
            )}
          </div>
        </div>
        {groups.map((g, i) => (
          <div
            key={i}
            className={cn("flex flex-col gap-1", i > 0 && "mt-2 border-t border-border pt-2")}
          >
            {g.map(({ to, label, icon: Icon }) => (
              <NavLink
                key={to}
                to={to}
                end={to === "/"}
                title={collapsed ? label : undefined}
                className={({ isActive }) =>
                  cn(
                    "flex h-8 items-center gap-2 rounded-md px-2 text-secondary hover:bg-raised hover:text-primary focus-visible:outline-2 focus-visible:outline-accent",
                    collapsed && "justify-center px-0",
                    isActive &&
                      "bg-raised font-semibold text-primary shadow-[inset_3px_0_0_var(--accent)]",
                  )
                }
              >
                <Icon className="size-4 shrink-0" aria-hidden />
                <span className={cn(collapsed && "sr-only")}>{label}</span>
              </NavLink>
            ))}
          </div>
        ))}
        <button
          type="button"
          onClick={() => setCollapsed(!collapsed)}
          aria-label={collapsed ? ko.nav.expand : ko.nav.collapse}
          aria-expanded={!collapsed}
          title={collapsed ? ko.nav.expand : ko.nav.collapse}
          className={cn(
            "mt-auto flex h-8 items-center gap-2 rounded-md px-2 text-muted hover:bg-raised hover:text-primary",
            collapsed && "justify-center px-0",
          )}
        >
          <Toggle className="size-4 shrink-0" aria-hidden />
          {!collapsed && <span>{ko.nav.collapse}</span>}
        </button>
      </nav>
      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex h-11 shrink-0 items-center gap-2 border-b border-border bg-panel px-4 sm:px-6">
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

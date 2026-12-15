import { useQuery } from "@tanstack/react-query";
import { BookOpen, House, Settings, SquareTerminal } from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { useRef, useState } from "react";
import { Link, NavLink, Outlet, useLocation } from "react-router";
import { StartupBlocked, StartupRecovered } from "@/components/Startup";
import { UpdateToast } from "@/components/UpdateToast";
import { ZoomToast } from "@/components/ZoomToast";
import { ko } from "@/i18n/ko";
import { getAppInfo, getStartupNotice } from "@/lib/api";
import { findMission, stageNumber, useMissions } from "@/lib/missions";
import { useApplySettings } from "@/lib/settings";
import { cn } from "@/lib/utils";

/** short: 레일 아이콘 밑 라벨. label: 제목 바·접근성 이름. */
type Item = { to: string; label: string; short: string; icon: LucideIcon };
const items: Item[] = [
  { to: "/", label: ko.nav.home, short: ko.navShort.home, icon: House },
  { to: "/missions", label: ko.nav.missions, short: ko.navShort.missions, icon: SquareTerminal },
  { to: "/codex", label: ko.nav.codex, short: ko.navShort.codex, icon: BookOpen },
  { to: "/settings", label: ko.nav.settings, short: ko.navShort.settings, icon: Settings },
];

export function Layout() {
  const zoomed = useApplySettings();
  const info = useQuery({ queryKey: ["app_info"], queryFn: getAppInfo });
  const startup = useQuery({
    queryKey: ["startup_notice"],
    queryFn: getStartupNotice,
    staleTime: Infinity,
  });
  const [dismissed, setDismissed] = useState(false);
  const main = useRef<HTMLElement>(null);
  const { pathname } = useLocation();
  const inMission = pathname.startsWith("/missions/");
  const here = items.find((i) => (i.to === "/" ? pathname === "/" : pathname.startsWith(i.to)));
  const notice = startup.data;
  // 저장할 수 없는 상태에서는 진행하게 두지 않는다.
  if (notice && notice.kind !== "recovered") return <StartupBlocked notice={notice} />;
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
      {/* 폭의 1px은 오른쪽 경계선 몫: 안쪽 4rem의 정중앙에 항목이 온다. */}
      <nav
        aria-label={ko.sidebarLabel}
        className="flex w-[calc(4rem+1px)] shrink-0 flex-col items-center gap-1 overflow-y-auto border-r border-border bg-panel py-2 [scrollbar-width:none]"
      >
        <img src="/hoodman-icon.svg" alt={ko.appName} className="mb-2 size-8 shrink-0" />
        {items.map(({ to, label, short, icon: Icon }) => (
          <NavLink
            key={to}
            to={to}
            end={to === "/"}
            title={label}
            aria-label={label}
            className={({ isActive }) =>
              cn(
                "relative flex size-14 shrink-0 flex-col items-center justify-center gap-1 rounded-md text-[0.6875rem] leading-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent",
                // 설정은 맨 아래에 둬 구분선 없이 나눈다.
                to === "/settings" && "mt-auto",
                isActive
                  ? "bg-raised font-semibold text-primary before:absolute before:inset-y-2 before:-left-1 before:w-0.5 before:bg-accent"
                  : "text-secondary hover:bg-raised/50 hover:text-primary",
              )
            }
          >
            <Icon className="size-6 shrink-0" aria-hidden />
            <span>{short}</span>
          </NavLink>
        ))}
        {info.data && (
          <p
            data-testid="app-info"
            className="mt-1 shrink-0 text-center text-[0.625rem] leading-tight text-muted"
          >
            <span className="block">{info.data.name}</span>
            <span className="block">v{info.data.version}</span>
          </p>
        )}
      </nav>
      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex h-11 shrink-0 items-center gap-2 border-b border-border bg-panel px-4 sm:px-6">
          <span className="text-muted">{ko.appName}</span>
          <span aria-hidden className="text-muted">
            /
          </span>
          {inMission ? (
            <MissionCrumb id={pathname.slice("/missions/".length)} />
          ) : (
            <span className="truncate font-semibold text-primary">{here?.label}</span>
          )}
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
          {notice && !dismissed && (
            <StartupRecovered notice={notice} onDismiss={() => setDismissed(true)} />
          )}
          {inMission ? (
            <Outlet />
          ) : (
            <div
              className={cn(
                "mx-auto w-full",
                // 미션 지도는 창 크기에 맞춘다(폭 제한 없음, 높이 채움).
                pathname === "/missions" ? "h-full" : "max-w-[90rem]",
              )}
            >
              <Outlet />
            </div>
          )}
        </main>
      </div>
      {/* 설정 화면에는 같은 내용이 있어 겹쳐 띄우지 않는다. */}
      <UpdateToast hidden={pathname === "/settings"} />
      <ZoomToast changed={zoomed} />
    </div>
  );
}

/** 플레이 중 상단 경로: 지도로 가는 "미션" 링크와 지금 스테이지. */
function MissionCrumb({ id }: { id: string }) {
  const { data } = useMissions();
  const stage = data && stageNumber(data, id);
  const label = stage
    ? ko.mission.stage(stage)
    : data && findMission(data, id)?.placement && ko.mission.boss;
  return (
    <>
      <Link to="/missions" className="shrink-0 text-secondary hover:text-primary hover:underline">
        {ko.nav.missions}
      </Link>
      {label && (
        <>
          <span aria-hidden className="text-muted">
            /
          </span>
          <span className="truncate font-semibold text-primary">{label}</span>
        </>
      )}
    </>
  );
}

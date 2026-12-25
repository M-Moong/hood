import { useMutation, useQueryClient } from "@tanstack/react-query";
import { LayoutGrid, Route } from "lucide-react";
import type { ReactNode } from "react";
import { Link, useNavigate } from "react-router";
import { Icon as BossIcon } from "@/components/Boss";
import { ChapterCards, ChapterPath } from "@/components/Chapters";
import { QueryState } from "@/components/QueryState";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { voices } from "@/i18n/tones";
import { markIntroSeen, setSettings, type Overview, type Settings } from "@/lib/api";
import { nextMission, stageNumber, useMissions } from "@/lib/missions";
import { useSettings } from "@/lib/settings";
import { cn } from "@/lib/utils";

const views = [
  { value: "cards", label: ko.chapter.cards, icon: LayoutGrid },
  { value: "path", label: ko.chapter.path, icon: Route },
] as const;

export function Missions() {
  const client = useQueryClient();
  const { data, isError, refetch } = useMissions();
  const settings = useSettings().data;
  const save = useMutation({
    mutationFn: setSettings,
    onSuccess: (_, values: Settings) => client.setQueryData(["settings"], values),
  });

  if (!data) return <QueryState isError={isError} retry={refetch} />;

  // 첫 실행에는 지도 대신 HoodMan 소개만 보여 준다.
  if (!data.introSeen && data.completions.length === 0) return <Intro data={data} />;

  const view = settings?.progressView ?? "cards";
  const View = view === "path" ? ChapterPath : ChapterCards;

  return (
    <section className="flex h-full flex-col">
      <h1 className="sr-only">{ko.nav.missions}</h1>
      <Resume data={data}>
        <div
          role="radiogroup"
          aria-label={ko.chapter.view}
          className="relative flex h-12 shrink-0 rounded-lg border border-border bg-bg p-1"
        >
          {/* 설정을 읽은 뒤에 그려야 저장된 보기로 열 때 손잡이가 미끄러지지 않는다. */}
          {settings && (
            <span
              aria-hidden
              className={cn(
                "absolute inset-y-1 left-1 w-10 rounded-md border border-control bg-overlay transition-transform duration-150",
                view === "path" && "translate-x-full",
              )}
            />
          )}
          {views.map(({ value, label, icon: Icon }) => (
            <label
              key={value}
              title={label}
              className={cn(
                "relative grid w-10 cursor-pointer place-items-center rounded-md has-focus-visible:outline-2 has-focus-visible:outline-primary",
                view === value ? "text-primary" : "text-muted hover:text-primary",
              )}
            >
              <input
                type="radio"
                name="progress-view"
                aria-label={label}
                className="sr-only"
                checked={view === value}
                disabled={!settings}
                onChange={() => settings && save.mutate({ ...settings, progressView: value })}
              />
              <Icon className="size-4" aria-hidden />
            </label>
          ))}
        </div>
      </Resume>
      {save.isError && (
        <p role="alert" className="mb-2 text-danger">
          {ko.settings.saveError}
        </p>
      )}
      <View data={data} />
    </section>
  );
}

const face = (className: string) => (
  <img src="/hoodman-icon.svg" alt="HoodMan" className={cn("shrink-0", className)} />
);

/** 지도 위 한 줄: 다음에 할 것과 이어하기. `children`은 보기 전환 버튼. */
function Resume({ data, children }: { data: Overview; children: ReactNode }) {
  const next = nextMission(data);
  const stage = next && stageNumber(data, next.mission.id);
  return (
    <div className="mb-4 flex items-center gap-3">
      {next?.mission.placement ? (
        <BossIcon id={next.track.id} className="size-12 shrink-0" />
      ) : (
        face("size-12")
      )}
      {next ? (
        <div className="min-w-0 flex-1 leading-tight">
          <p className="truncate text-secondary">
            {next.track.title} {stage ? ko.mission.stage(stage) : ko.mission.boss},{" "}
            {ko.common.minutes(next.mission.minutes)}
          </p>
          <h2 className="truncate text-[1.25rem] font-semibold">
            {(next.mission.placement && ko.chapter.boss[next.track.id]) || next.mission.title}
          </h2>
        </div>
      ) : (
        <p className="min-w-0 flex-1 break-keep">{ko.home.allDone}</p>
      )}
      {children}
      {next && (
        <Button asChild size="lg">
          <Link to={`/missions/${next.mission.id}`}>{ko.home.resume}</Link>
        </Button>
      )}
    </div>
  );
}

/** 첫 실행: HoodMan이 짧게 나타나고 바로 첫 미션으로 간다. */
function Intro({ data }: { data: Overview }) {
  const client = useQueryClient();
  const navigate = useNavigate();
  const first = nextMission(data)?.mission;
  const lines = voices[useSettings().data?.tone ?? "hoodman"].intro;
  const go = useMutation({
    mutationFn: ({ missionId }: { missionId: string }) => markIntroSeen().then(() => missionId),
    // 표시를 저장하지 못해도 시작은 한다(다음 실행에 소개가 한 번 더 나올 뿐이다).
    onSettled: (_data, _error, { missionId }) => {
      void client.invalidateQueries({ queryKey: ["missions"] });
      void navigate(`/missions/${missionId}`);
    },
  });

  return (
    <div className="grid justify-items-start gap-4 rounded-md border border-accent bg-panel p-6">
      <h1 className="sr-only">{ko.nav.missions}</h1>
      {face("size-24")}
      <div className="text-[1.125rem] leading-relaxed">
        {lines.map((line) => (
          <p key={line}>{line}</p>
        ))}
      </div>
      <p className="text-muted break-keep">{ko.legal}</p>
      <div className="flex flex-wrap gap-3">
        {first && (
          <Button size="lg" autoFocus onClick={() => go.mutate({ missionId: first.id })}>
            {ko.intro.start}
          </Button>
        )}
      </div>
    </div>
  );
}

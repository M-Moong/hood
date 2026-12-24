import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Check, ChevronLeft, ChevronRight, Circle, Lightbulb, RotateCcw } from "lucide-react";
import { Fragment, useEffect, useRef, useState, type CSSProperties } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { CardToggle, ConceptCard } from "@/components/ConceptCard";
import { Markdown } from "@/components/Markdown";
import { PanelResizer, usePanelWidth } from "@/components/PanelResizer";
import { Terminal, type TerminalReply } from "@/components/Terminal";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import {
  checkMission,
  missionHint,
  missionInput,
  resetMission,
  startMission,
  stopMission,
  type Hint,
  type MissionResult,
  type MissionStarted,
} from "@/lib/api";
import { useJustCleared } from "@/lib/justCleared";
import { findMission, nextMission, stageNumber, useMissions } from "@/lib/missions";
import { terminalFontSize, useSettings } from "@/lib/settings";
import { HollowCheck } from "@/components/HollowCheck";
import { cn } from "@/lib/utils";

/** 같은 목표에서 오류 난 명령이 이만큼 쌓이면 힌트를 권한다. */
const NUDGE_ERRORS = 3;
/** 이 시간 동안 새로 달성한 목표가 없으면 힌트를 권한다. */
const NUDGE_IDLE_MS = 60_000;
/** 보스 CLEAR 연출을 보여 주는 시간. */
const BOSS_CLEAR_MS = 1400;

const stop = (session: string) => void Promise.resolve(stopMission(session)).catch(() => {});

export function Mission() {
  const { missionId = "" } = useParams();
  // key: 미션이 바뀌면 이전 세션 상태를 모두 버린다.
  return <MissionView key={missionId} missionId={missionId} />;
}

function MissionView({ missionId }: { missionId: string }) {
  const client = useQueryClient();
  const { data: overview, isError: overviewFailed } = useMissions();
  const settings = useSettings().data;
  const [attempt, setAttempt] = useState(0);
  const [mission, setMission] = useState<MissionStarted | null>(null);
  const [startFailed, setStartFailed] = useState(false);
  const [done, setDone] = useState<boolean[]>([]);
  const [hints, setHints] = useState<Hint[]>([]);
  /** 브리핑 아래에 덧붙는 HoodMan의 최근 반응. */
  const [reaction, setReaction] = useState<string | null>(null);
  const [nudged, setNudged] = useState(false);
  /** 남은 목표에 필요한 파일을 잃었다: 다시하기를 권한다. */
  const [missing, setMissing] = useState(false);
  const [result, setResult] = useState<MissionResult | null>(null);
  const [generation, setGeneration] = useState(0);
  /** 세션을 더 쓸 수 없는 까닭. 다시 시작 버튼과 함께 보여 준다. */
  const [lost, setLost] = useState<string | null>(null);
  const [over, setOver] = useState(false);
  const [overReason, setOverReason] = useState<string | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [asking, setAsking] = useState(false);
  const [summary, setSummary] = useState(false);
  /** 지금 목표의 힌트 중 최신에서 몇 장 앞을 보는가. */
  const [back, setBack] = useState(0);
  /** 보스를 깨고 저장까지 끝났다: CLEAR 연출 뒤 지도로 간다. */
  const [leaving, setLeaving] = useState(false);
  const navigate = useNavigate();
  const [width, setWidth] = usePanelWidth();
  const panel = useRef<HTMLElement>(null);
  const errors = useRef(0);
  const goalsHeading = useRef<HTMLHeadingElement>(null);
  const resetTrigger = useRef<HTMLButtonElement>(null);
  const body = useRef<HTMLDivElement>(null);

  const fresh = (s: MissionStarted) => {
    setMission(s);
    setDone(s.done);
    setHints(s.hints);
    setReaction(s.missing ? ko.mission.lostFile : null);
    setMissing(s.missing);
    setNudged(false);
    setResult(null);
    setLost(null);
    setOver(false);
    setConfirming(false);
    setAsking(false);
    setSummary(false);
    setBack(0);
    setLeaving(false);
    errors.current = 0;
  };

  // 화면에 있는 동안만 세션을 둔다. 떠나면 종료한다(StrictMode의 두 번 실행에도 안전).
  useEffect(() => {
    let cancelled = false;
    let session: string | undefined;
    startMission(missionId).then(
      (s) => {
        if (cancelled) return stop(s.session);
        session = s.session;
        fresh(s);
      },
      () => {
        if (!cancelled) setStartFailed(true);
      },
    );
    return () => {
      cancelled = true;
      if (session) stop(session);
    };
  }, [missionId, attempt]);

  const doneCount = done.filter(Boolean).length;
  const completed = result !== null;
  useEffect(() => {
    if (!mission || completed || missing || mission.placement) return;
    const timer = setTimeout(() => {
      setReaction(mission.nudge);
      setNudged(true);
    }, NUDGE_IDLE_MS);
    return () => clearTimeout(timer);
  }, [mission, doneCount, completed, missing]);

  useEffect(() => {
    if (!leaving) return;
    const timer = setTimeout(() => void navigate("/missions"), BOSS_CLEAR_MS);
    return () => clearTimeout(timer);
  }, [leaving, navigate]);

  // 30분 넘게 쓰지 않으면 코어가 세션을 버린다.
  const expired = (e: unknown) => {
    if (e !== "unknown_session") return false;
    setLost(ko.mission.expired);
    return true;
  };

  const hint = useMutation({
    mutationFn: () => missionHint(mission!.session),
    onSuccess: (h) => {
      if (h) setHints((prev) => [...prev, h]);
      setBack(0);
    },
    onError: expired,
  });
  const reset = useMutation({
    mutationFn: () => resetMission(mission!.session),
    onSuccess: (s) => {
      fresh(s);
      setGeneration((g) => g + 1);
    },
    // 게임오버 화면에는 알림 자리가 없고 저장된 진행도 이미 지워졌으니 바로 새로 시작한다.
    onError: (e) => {
      if (expired(e) && over) restart();
    },
  });
  const check = useMutation({
    mutationFn: () => checkMission(mission!.session),
    onSuccess: (c) => {
      if (c.type === "cleared") {
        // 채점 응답에는 목표 상태가 없다. 통과는 모두 달성이라는 뜻이다.
        setDone((prev) => prev.map(() => true));
        setResult(c.result);
        setReaction(null);
        const refreshed = client.invalidateQueries({ queryKey: ["missions"] });
        // 저장에 실패하면 남아서 알린다.
        if (!c.result.saveFailed) void refreshed.then(() => setLeaving(true));
      } else {
        fresh(c.restarted);
        setReaction(`${ko.mission.bossScore(c.restarted.goals.length, c.met)} ${c.line}`);
        setGeneration((g) => g + 1);
      }
      body.current?.scrollTo?.({ top: 0 });
    },
    onError: expired,
  });
  const restart = () => {
    hint.reset();
    check.reset();
    reset.reset();
    setMission(null);
    setAttempt((a) => a + 1);
  };
  const cancelReset = () => {
    setConfirming(false);
    // 확인 칸이 사라지면 포커스가 잃히므로 처음 누른 버튼으로 돌려보낸다.
    requestAnimationFrame(() => resetTrigger.current?.focus());
  };

  const focusTerminal = () =>
    requestAnimationFrame(() =>
      document.querySelector<HTMLElement>(".xterm-helper-textarea")?.focus(),
    );
  const keepGoing = () => {
    setAsking(false);
    focusTerminal();
  };
  // 결과 창은 버튼으로만 닫는다.
  const closeSummary = () => {
    setSummary(false);
    focusTerminal();
  };

  if (startFailed) {
    return (
      <div className="flex items-center gap-3 p-4">
        <p role="alert" className="text-danger">
          {ko.mission.startError}
        </p>
        <Button
          onClick={() => {
            setStartFailed(false);
            setAttempt((a) => a + 1);
          }}
        >
          {ko.common.retry}
        </Button>
      </div>
    );
  }
  if (!mission) return <p className="p-4 text-muted">{ko.mission.starting}</p>;
  if (over) {
    return (
      <GameOver
        reason={overReason}
        retry={() => reset.mutate()}
        pending={reset.isPending}
        failed={reset.isError}
      />
    );
  }
  const boss = mission.placement;

  const info = overview && findMission(overview, missionId);
  const track = overview?.tracks.find((t) => t.missions.some((m) => m.id === missionId));
  // 다음 스테이지는 지금 챕터 안에서만 찾는다: 다른 챕터로 튀지 않는다.
  const next = overview && track && nextMission({ ...overview, tracks: [track] })?.mission;
  const bossName = track && ko.chapter.boss[track.id];
  const gate = overview ? stageNumber(overview, missionId) : 0;
  const current = done.findIndex((d) => !d);
  const shown = hints.filter((h) => h.goal === current);
  const at = Math.max(shown.length - 1 - back, 0);
  const open = shown[at];

  const run = async (line: string): Promise<TerminalReply> => {
    try {
      const r = await missionInput(mission.session, line);
      const progressed = r.done.some((d, i) => d && !done[i]);
      setDone(r.done);
      if (progressed) {
        errors.current = 0;
        setNudged(false);
        setReaction(null);
      } else if (r.failed) {
        errors.current += 1;
      }
      setMissing(r.missing);
      // 파일을 잃은 순간에만 한 번 말한다. 되찾으면 그 말을 거둔다.
      if (r.missing && !missing) {
        setReaction(ko.mission.lostFile);
      } else if (!r.missing && missing) {
        setReaction(r.mistake);
      } else if (r.mistake) setReaction(r.mistake);
      else if (!boss && !r.missing && r.failed && errors.current >= NUDGE_ERRORS && !nudged) {
        setReaction(mission.nudge);
        setNudged(true);
      }
      if (r.gameOver) {
        setOver(true);
        setOverReason(r.reason);
      }
      if (r.result) {
        setResult(r.result);
        setReaction(null);
        body.current?.scrollTo?.({ top: 0 });
        void client.invalidateQueries({ queryKey: ["missions"] });
      }
      if (!r.result || boss) return r;
      const first = !overview?.completions.some((c) => c.missionId === missionId);
      useJustCleared.setState({ id: missionId, first });
      const lines = ko.mission.clearLines;
      const quip = lines[Math.floor(Math.random() * lines.length)]!;
      // 왼쪽 HoodMan 칸과 터미널이 같은 한마디를 한다.
      setResult({ ...r.result, line: quip });
      return { ...r, cleared: { quip, done: () => setSummary(true) } };
    } catch (e) {
      if (!expired(e)) setLost(ko.mission.connectionLost);
      return { output: `${ko.mission.inputError}\n`, clear: false, failed: true };
    }
  };

  return (
    <div className="@container h-full">
      {/* 넓으면 왼쪽 안내 + 오른쪽 터미널, 좁으면 위아래. 컨테이너 기준이라 화면 크기 확대에도 맞는다. */}
      <div className="flex h-full flex-col overflow-y-auto @min-[56rem]:flex-row @min-[56rem]:overflow-hidden">
        <aside
          ref={panel}
          style={width ? ({ "--panel-w": `${width}px` } as CSSProperties) : undefined}
          aria-label={ko.mission.panel}
          className={cn(
            "flex min-h-0 min-w-0 shrink-0 flex-col border-b border-border bg-panel @min-[56rem]:border-r @min-[56rem]:border-b-0",
            "@min-[56rem]:max-h-none @min-[56rem]:w-[var(--panel-w,var(--ls-panel))] @min-[56rem]:max-w-[min(60%,48rem,calc(100%-var(--term-min)))] @min-[56rem]:min-w-[max(17rem,min(var(--ls-panel),calc(100%-var(--term-min))))]",
            // 위아래로 쌓일 때만: 해설이 나오면 안내 쪽을 더 넓힌다.
            result ? "max-h-[65%]" : "max-h-[45%]",
          )}
        >
          <div className="flex shrink-0 items-center gap-2 px-4 pt-2.5 pb-1.5 @min-[56rem]:pt-4 @min-[56rem]:pb-3">
            <div className="min-w-0 flex-1">
              {(info?.placement || gate > 0) && (
                <p
                  className={cn(
                    "truncate text-[0.6875rem] font-semibold text-accent-hover",
                    info?.placement && "text-[0.8125rem] font-bold tracking-widest",
                  )}
                >
                  {info?.placement
                    ? [ko.mission.boss, bossName].filter(Boolean).join(" · ")
                    : ko.mission.stage(gate)}
                </p>
              )}
              <h1 className="truncate text-[1rem] font-semibold">{info?.title}</h1>
            </div>
            {/* 목표 달성을 스크린리더에 알린다. */}
            <span role="status" className="sr-only">
              {boss
                ? ko.mission.bossGoals(done.length)
                : ko.mission.goalsCount(doneCount, done.length)}
            </span>
          </div>

          <div
            ref={body}
            className="min-h-0 flex-1 overflow-y-auto px-4 pb-4 break-keep wrap-break-word"
          >
            {/* 위아래로 쌓였고 폭이 되면 말풍선과 목표를 나란히 둬 목표가 가려지지 않게 한다. */}
            <div
              className={cn(
                !result &&
                  "gap-3 @min-[30rem]:@max-[56rem]:grid @min-[30rem]:@max-[56rem]:grid-cols-2",
              )}
            >
              <div
                aria-live="polite"
                className="min-w-0 self-start rounded-lg border border-border bg-raised px-3 py-2 text-[0.9375rem] leading-relaxed"
              >
                <p className="text-[0.6875rem] font-semibold text-accent-hover">HoodMan</p>
                {result ? (
                  <p data-testid="hoodman-success">{result.line}</p>
                ) : (
                  <>
                    <Markdown>{mission.briefing.trim().replace(/\n/g, "  \n")}</Markdown>
                    {reaction && (
                      <p
                        data-testid="hoodman-reaction"
                        className="mt-2 border-t border-border pt-2 font-semibold text-warning"
                      >
                        {reaction}
                      </p>
                    )}
                  </>
                )}
              </div>

              {result && (
                <section
                  className={cn(
                    "mt-3 rounded-md border p-3",
                    result.assisted ? "border-sage" : "border-success",
                  )}
                >
                  <h2
                    className={cn(
                      "mb-2 text-[1rem] font-semibold",
                      result.assisted ? "text-sage" : "text-success",
                    )}
                  >
                    {result.assisted && <HollowCheck className="mr-1 inline size-4" />}
                    {boss
                      ? ko.mission.bossCleared
                      : ko.track.status[result.assisted ? "assisted" : "solo"]}
                  </h2>
                  <div className="mb-3 flex flex-wrap gap-2">
                    {/* 일반 스테이지는 결과 창이 다음으로 보낸다. */}
                    {boss && (
                      <Button asChild>
                        <Link to="/missions">{ko.nav.missions}</Link>
                      </Button>
                    )}
                    <Button variant="outline" onClick={() => reset.mutate()}>
                      {ko.mission.again}
                    </Button>
                  </div>
                  {result.saveFailed && (
                    <p role="alert" className="mb-2 text-danger">
                      {ko.mission.saveError}
                    </p>
                  )}
                  <h3 className="font-semibold">{ko.mission.explain}</h3>
                  <ol className="list-decimal pl-5 text-[0.9375rem]">
                    {result.explain.map((line) => (
                      <li key={line}>
                        <Markdown>{line}</Markdown>
                      </li>
                    ))}
                  </ol>
                  {info && (
                    <>
                      <h3 className="mt-3 mb-2 font-semibold">{ko.mission.newCards}</h3>
                      <div className="grid gap-2">
                        {info.cards.map((c) => (
                          <ConceptCard key={c.id} card={c} />
                        ))}
                      </div>
                    </>
                  )}
                </section>
              )}

              <div>
                <h2
                  ref={goalsHeading}
                  tabIndex={-1}
                  className={cn(
                    "mt-7 mb-1 text-[1.125rem] font-semibold",
                    !result && "@min-[30rem]:@max-[56rem]:mt-0",
                  )}
                >
                  {boss
                    ? ko.mission.bossGoals(done.length)
                    : ko.mission.goalsCount(doneCount, done.length)}
                </h2>
                {boss && !completed && (
                  <p className="mb-2 text-[0.875rem] text-muted">{ko.mission.bossGoalsNote}</p>
                )}
                <ul className="text-[0.9375rem]">
                  {mission.goals.map((g, i) => (
                    <li
                      key={g.id}
                      className={cn(
                        "flex items-start gap-2 rounded-md px-2 py-1",
                        !boss && i === current && "bg-raised",
                      )}
                    >
                      {done[i] ? (
                        <Check className="mt-1 size-4 shrink-0 text-success" aria-hidden />
                      ) : (
                        <Circle className="mt-1 size-4 shrink-0 text-muted" aria-hidden />
                      )}
                      <span className={done[i] ? "text-muted line-through" : undefined}>
                        {g.text}
                        {!boss && (
                          <span className="sr-only">
                            {" "}
                            ({done[i] ? ko.mission.achieved : ko.mission.notAchieved})
                          </span>
                        )}
                      </span>
                    </li>
                  ))}
                </ul>
              </div>
            </div>

            {!completed && (
              <>
                {!boss && (
                  // 한 장만 보여 줘 아래 개념 카드를 밀어내지 않는다.
                  <ol
                    aria-live="polite"
                    aria-label={ko.mission.hint}
                    className={cn(open && "mt-6")}
                  >
                    {open && (
                      <li className="rounded-md border border-warning px-4 py-3 text-[0.9375rem] leading-relaxed">
                        <div className="flex items-center gap-1">
                          <span className="mr-auto font-semibold text-warning">
                            {ko.mission.hintLevels[open.level - 1]} {open.level}/3
                          </span>
                          {shown.length > 1 && (
                            <>
                              <Button
                                variant="ghost"
                                className="size-7 p-0"
                                aria-label={ko.mission.hintPrev}
                                disabled={at === 0}
                                onClick={() => setBack(back + 1)}
                              >
                                <ChevronLeft className="size-4" aria-hidden />
                              </Button>
                              <Button
                                variant="ghost"
                                className="size-7 p-0"
                                aria-label={ko.mission.hintNext}
                                disabled={back === 0}
                                onClick={() => setBack(back - 1)}
                              >
                                <ChevronRight className="size-4" aria-hidden />
                              </Button>
                            </>
                          )}
                        </div>
                        {open.level === 3 ? (
                          <pre className="mt-1 font-mono text-[0.9375rem] break-all whitespace-pre-wrap select-text">
                            {open.text}
                          </pre>
                        ) : (
                          <Markdown>{open.text}</Markdown>
                        )}
                      </li>
                    )}
                  </ol>
                )}
                {/* 주 동작은 왼쪽, 다시하기는 오른쪽 끝. 아래 안내 문구는 주 동작의 설명이다. */}
                <div
                  className={cn(
                    "flex items-center gap-2 whitespace-nowrap",
                    shown.length > 0 && !boss ? "mt-4" : "mt-6",
                  )}
                >
                  {boss ? (
                    <Button
                      className="h-10 px-12 text-[0.9375rem]"
                      onClick={() => setAsking(true)}
                      disabled={check.isPending}
                    >
                      {ko.mission.bossCheck}
                    </Button>
                  ) : (
                    <Button
                      className="h-10 px-6"
                      variant={nudged && !missing && shown.length === 0 ? "default" : "outline"}
                      onClick={(e) => {
                        hint.mutate();
                        // 마우스로 눌렀으면 바로 이어 입력할 수 있게 터미널로 돌아간다(키보드는 제자리).
                        if (e.detail > 0)
                          document.querySelector<HTMLElement>(".xterm-helper-textarea")?.focus();
                      }}
                      disabled={hint.isPending || shown.length >= 3}
                    >
                      <Lightbulb className="size-4" aria-hidden />
                      {ko.mission.hintButton}
                    </Button>
                  )}
                  {!confirming && (
                    <Button
                      ref={resetTrigger}
                      variant={missing ? "default" : "ghost"}
                      className="ml-auto h-10"
                      onClick={() => setConfirming(true)}
                    >
                      <RotateCcw className="size-4" aria-hidden />
                      {ko.mission.reset}
                    </Button>
                  )}
                </div>
                {boss && (
                  <>
                    <p className="mt-2 text-muted">{ko.mission.bossCheckNote}</p>
                    {check.isError && !lost && (
                      <p role="alert" className="mt-1 text-danger">
                        {ko.mission.bossCheckError}
                      </p>
                    )}
                  </>
                )}
                {!boss && !result && hints.length === 0 && (
                  <p className="mt-2 text-muted">{ko.mission.hintNote}</p>
                )}
                {!boss && hint.isError && !lost && (
                  <p role="alert" className="mt-1 text-danger">
                    {ko.mission.hintError}
                  </p>
                )}
                {confirming && (
                  <div
                    role="group"
                    aria-label={ko.mission.reset}
                    className="mt-3 rounded-md border border-danger p-3"
                    onKeyDown={(e) => e.key === "Escape" && cancelReset()}
                  >
                    <p className="mb-2">
                      {boss ? ko.mission.bossResetConfirm : ko.mission.resetConfirm}
                    </p>
                    <div className="flex gap-2">
                      {/* 취소에 포커스: Enter 연타로 초기화되지 않게 한다. */}
                      <Button variant="ghost" autoFocus onClick={cancelReset}>
                        {ko.mission.cancel}
                      </Button>
                      <Button onClick={() => reset.mutate()} disabled={reset.isPending}>
                        {ko.mission.resetDo}
                      </Button>
                    </div>
                  </div>
                )}
                {!boss && info && <CardToggle cards={info.cards} />}
                <details className="mt-3 rounded-md border border-border">
                  <summary className="cursor-pointer px-4 py-3 font-semibold">
                    {ko.mission.commandList}
                  </summary>
                  <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 px-4 pb-3 text-[0.875rem]">
                    {[
                      ...(track?.id === "web" ? ko.mission.webCommandHelp : []),
                      ...(track?.id === "sqli" ? ko.mission.sqlCommandHelp : []),
                      ...(track?.id === "network" ? ko.mission.netCommandHelp : []),
                      ...(track?.id === "crypto" ? ko.mission.cryptoCommandHelp : []),
                      ...(track?.id === "auth" ? ko.mission.authCommandHelp : []),
                      ...(track?.id === "server" ? ko.mission.serverCommandHelp : []),
                      ...(track?.id === "foothold" ? ko.mission.footholdCommandHelp : []),
                      ...ko.mission.commandHelp,
                    ].map(([cmd, desc]) => (
                      <Fragment key={cmd}>
                        <dt className="font-mono">{cmd}</dt>
                        <dd className="text-muted">{desc}</dd>
                      </Fragment>
                    ))}
                  </dl>
                </details>
              </>
            )}
            {reset.isError && !lost && (
              <p role="alert" className="mt-2 text-danger">
                {ko.mission.resetError}
              </p>
            )}
          </div>
          {/* 스크롤 밖: 패널 오른쪽 아래에 고정하는 캡션. */}
          <p className="shrink-0 px-4 py-1.5 text-right text-[0.6875rem] break-keep text-muted/70">
            {ko.mission.safety}
          </p>
        </aside>

        <PanelResizer panel={panel} onResize={setWidth} />

        <section
          aria-label={ko.mission.terminal}
          className="flex min-h-[14rem] min-w-0 flex-1 flex-col @min-[56rem]:min-h-0"
        >
          {lost && (
            <div className="flex items-center gap-3 border-b border-danger bg-panel p-2">
              <p role="alert" className="text-danger">
                {lost}
              </p>
              <Button onClick={restart}>{ko.mission.restart}</Button>
            </div>
          )}
          {asking && (
            <dialog
              // showModal: 뒤 화면을 막고 포커스를 창 안에 가둔다. 첫 버튼(계속하기)이 포커스를 받는다.
              ref={(el) => el?.showModal()}
              aria-labelledby="boss-ask"
              className="m-auto max-w-[22rem] rounded-lg border border-border bg-panel p-4 text-primary break-keep backdrop:bg-bg/60"
              onKeyDown={(e) => {
                if (e.key !== "Escape") return;
                e.preventDefault();
                keepGoing();
              }}
              onClose={keepGoing}
            >
              <p id="boss-ask" className="mb-3 font-semibold">
                {ko.mission.bossAsk}
              </p>
              <div className="flex justify-end gap-2">
                <Button variant="outline" onClick={keepGoing}>
                  {ko.mission.bossAskCancel}
                </Button>
                <Button
                  onClick={() => {
                    setAsking(false);
                    check.mutate();
                  }}
                >
                  {ko.mission.bossAskDo}
                </Button>
              </div>
            </dialog>
          )}
          {summary && result && (
            <dialog
              ref={(el) => el?.showModal()}
              aria-labelledby="stage-clear"
              className="m-auto w-[30rem] rounded-lg border border-accent bg-panel p-4 text-primary break-keep backdrop:bg-bg/60"
              onKeyDown={(e) => e.key === "Escape" && e.preventDefault()}
              onCancel={(e) => e.preventDefault()}
            >
              <h2 id="stage-clear" className="mb-3 text-[1.125rem] font-bold text-accent-hover">
                {ko.mission.resultTitle(gate)}
              </h2>
              <dl className="mb-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
                <dt className="text-muted">{ko.mission.resultTime}</dt>
                <dd>{ko.mission.duration(result.secs)}</dd>
                <dt className="text-muted">{ko.mission.resultHints}</dt>
                <dd>{ko.mission.hintCount(hints.length)}</dd>
              </dl>
              {[
                [ko.mission.resultCommands, result.commands],
                [ko.mission.resultAnswer, result.answer],
              ].map(([title, lines]) => (
                <div key={title as string} className="mb-3">
                  <h3 className="mb-1 font-semibold">{title}</h3>
                  <ol className="max-h-24 overflow-y-auto rounded border border-border bg-raised px-2 py-1 font-mono select-text">
                    {(lines as string[]).map((line, i) => (
                      <li key={i} className="flex gap-2">
                        {(lines as string[]).length > 1 && (
                          <span
                            aria-hidden
                            className="min-w-[2ch] shrink-0 text-right text-[0.75rem] leading-[1.5rem] text-muted"
                          >
                            {i + 1}
                          </span>
                        )}
                        <code className="min-w-0 break-all whitespace-pre-wrap">{line}</code>
                      </li>
                    ))}
                  </ol>
                </div>
              ))}
              {result.saveFailed && (
                <p role="alert" className="mb-3 text-danger">
                  {ko.mission.saveError}
                </p>
              )}
              {/* 첫 버튼이 포커스를 받아 Enter의 기본이 된다. */}
              <div className="flex flex-row-reverse gap-2 pt-2">
                {next && (
                  <Button onClick={() => void navigate(`/missions/${next.id}`)}>
                    {ko.mission.nextStage}
                  </Button>
                )}
                <Button variant="ghost" onClick={closeSummary}>
                  {ko.mission.close}
                </Button>
              </div>
            </dialog>
          )}
          {leaving && (
            <div
              role="status"
              className="fixed inset-0 z-50 grid place-content-center justify-items-center bg-bg/80"
            >
              <p className="stamp-slam rounded-md border-4 border-accent px-8 py-2 font-mono text-[2.5rem] font-bold tracking-widest text-accent-hover">
                {ko.chapter.clear}
              </p>
            </div>
          )}
          <div className="min-h-0 flex-1">
            {/* 연출에 제목이 필요해 목록을 받은 뒤(또는 실패한 뒤) 그린다. */}
            {(overview || overviewFailed) && (
              <Terminal
                key={`${mission.session}-${generation}`}
                label={ko.mission.terminal}
                stage={gate}
                title={info?.title ?? ""}
                resumed={mission.resumed}
                log={mission.log}
                prompt={mission.prompt}
                fontSize={terminalFontSize(settings?.zoom)}
                run={run}
              />
            )}
          </div>
        </section>
      </div>
    </div>
  );
}

/** 보스에서 되돌릴 수 없는 실수를 했을 때의 엔딩 화면. */
function GameOver(props: {
  reason: string | null;
  retry: () => void;
  pending: boolean;
  failed: boolean;
}) {
  const heading = useRef<HTMLHeadingElement>(null);
  // 버튼이 아니라 제목에 포커스: 터미널에서 누르던 Enter가 바로 다시 시작하지 않게 한다.
  useEffect(() => heading.current?.focus(), []);
  return (
    <div className="grid h-full place-content-center justify-items-center gap-4 p-6 text-center break-keep">
      <img src="/hoodman-icon.svg" alt="HoodMan" className="size-32" />
      <h2
        ref={heading}
        tabIndex={-1}
        // 화면 읽기용 포커스라 윤곽선은 숨긴다. index.css의 :focus-visible이 이기지 않게 `!`.
        className="font-mono text-[2.5rem] font-bold tracking-widest text-accent-hover outline-none!"
      >
        {ko.mission.gameOver}
      </h2>
      <p className="text-[1.125rem]">{ko.mission.gameOverLine}</p>
      {props.reason && <p className="max-w-[36rem]">{props.reason}</p>}
      <Button size="lg" onClick={props.retry} disabled={props.pending}>
        {ko.mission.gameOverRetry}
      </Button>
      {props.failed && (
        <p role="alert" className="text-danger">
          {ko.mission.resetError}
        </p>
      )}
    </div>
  );
}

import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Check, Circle, Lightbulb, PanelLeftClose, PanelLeftOpen, RotateCcw } from "lucide-react";
import { useEffect, useRef, useState, type CSSProperties } from "react";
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
  const [confirming, setConfirming] = useState(false);
  const [asking, setAsking] = useState(false);
  const [open, setOpen] = useState(true);
  const [summary, setSummary] = useState(false);
  const navigate = useNavigate();
  const [width, setWidth] = usePanelWidth();
  const panel = useRef<HTMLElement>(null);
  const errors = useRef(0);
  const goalsHeading = useRef<HTMLHeadingElement>(null);
  const toggle = useRef<HTMLButtonElement>(null);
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
        void client.invalidateQueries({ queryKey: ["missions"] });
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
      <GameOver retry={() => reset.mutate()} pending={reset.isPending} failed={reset.isError} />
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
        setOpen(true);
      } else if (!r.missing && missing) {
        setReaction(r.mistake);
      } else if (r.mistake) setReaction(r.mistake);
      else if (!boss && !r.missing && r.failed && errors.current >= NUDGE_ERRORS && !nudged) {
        setReaction(mission.nudge);
        setNudged(true);
      }
      if (r.gameOver) setOver(true);
      if (r.result) {
        setResult(r.result);
        setReaction(null);
        setOpen(true);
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
      return { output: `${ko.mission.inputError}\n`, clear: false };
    }
  };

  const Toggle = open ? PanelLeftClose : PanelLeftOpen;
  const toggleLabel = open ? ko.mission.hidePanel : ko.mission.showPanel;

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
            open
              ? "@min-[56rem]:max-h-none @min-[56rem]:w-[var(--panel-w,var(--ls-panel))] @min-[56rem]:max-w-[min(60%,48rem,calc(100%-var(--term-min)))] @min-[56rem]:min-w-[max(17rem,min(var(--ls-panel),calc(100%-var(--term-min))))]"
              : "@min-[56rem]:w-12",
            // 위아래로 쌓일 때만: 해설이 나오면 안내 쪽을 더 넓힌다.
            open && (result ? "max-h-[65%]" : "max-h-[45%]"),
          )}
        >
          <div className="flex shrink-0 items-center gap-2 px-2 py-1.5">
            <div className={cn("min-w-0 flex-1 pl-2", !open && "@min-[56rem]:sr-only")}>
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
            {/* 목표 달성을 스크린리더에 알린다. 접힌 좁은 화면에서는 눈에도 보인다. */}
            <span
              role="status"
              className={open ? "sr-only" : "shrink-0 text-secondary @min-[56rem]:sr-only"}
            >
              {boss
                ? ko.mission.bossGoals(done.length)
                : ko.mission.goalsCount(doneCount, done.length)}
            </span>
            <Button
              ref={toggle}
              variant="ghost"
              size="icon"
              aria-label={toggleLabel}
              title={toggleLabel}
              aria-expanded={open}
              onClick={() => setOpen(!open)}
            >
              <Toggle className="size-4" aria-hidden />
            </Button>
          </div>

          <div
            ref={body}
            className={cn(
              "min-h-0 flex-1 overflow-y-auto px-4 pb-4 break-keep wrap-break-word",
              !open && "hidden",
            )}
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
                    "mt-4 mb-1 font-semibold",
                    !result && "@min-[30rem]:@max-[56rem]:mt-0",
                  )}
                >
                  {boss
                    ? ko.mission.bossGoals(done.length)
                    : ko.mission.goalsCount(doneCount, done.length)}
                </h2>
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
                {boss ? (
                  <>
                    <Button
                      className="mt-3"
                      onClick={() => setAsking(true)}
                      disabled={check.isPending}
                    >
                      {ko.mission.bossCheck}
                    </Button>
                    <p className="mt-1 text-muted">{ko.mission.bossCheckNote}</p>
                    {check.isError && !lost && (
                      <p role="alert" className="mt-1 text-danger">
                        {ko.mission.bossCheckError}
                      </p>
                    )}
                  </>
                ) : (
                  <ol aria-live="polite" aria-label={ko.mission.hint} className="mt-3 grid gap-2">
                    {shown.map((h) => (
                      <li key={h.level} className="rounded-md border border-warning px-3 py-2">
                        <span className="mr-2 font-semibold text-warning">
                          {ko.mission.hintLevels[h.level - 1]}
                        </span>
                        {h.level === 3 ? (
                          <pre className="mt-1 font-mono text-[0.9375rem] break-all whitespace-pre-wrap select-text">
                            {h.text}
                          </pre>
                        ) : (
                          <Markdown>{h.text}</Markdown>
                        )}
                      </li>
                    ))}
                  </ol>
                )}
                <div className="mt-3 flex gap-2 whitespace-nowrap">
                  {!boss && (
                    <Button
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
                      variant={missing ? "default" : "outline"}
                      onClick={() => setConfirming(true)}
                    >
                      <RotateCcw className="size-4" aria-hidden />
                      {ko.mission.reset}
                    </Button>
                  )}
                </div>
                {confirming && (
                  <div
                    role="group"
                    aria-label={ko.mission.reset}
                    className="mt-2 rounded-md border border-danger p-3"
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
                {!boss && (
                  <>
                    {!result && hints.length === 0 && (
                      <p className="mt-1 text-muted">{ko.mission.hintNote}</p>
                    )}
                    {hint.isError && !lost && (
                      <p role="alert" className="mt-1 text-danger">
                        {ko.mission.hintError}
                      </p>
                    )}

                    {info && <CardToggle cards={info.cards} />}
                  </>
                )}
              </>
            )}
            {reset.isError && !lost && (
              <p role="alert" className="mt-2 text-danger">
                {ko.mission.resetError}
              </p>
            )}
          </div>
          {/* 스크롤 밖: 패널 오른쪽 아래에 고정하는 캡션. */}
          <p
            className={cn(
              "shrink-0 px-4 py-1.5 text-right text-[0.6875rem] break-keep text-muted/70",
              !open && "hidden",
            )}
          >
            {ko.mission.safety}
          </p>
        </aside>

        {open && <PanelResizer panel={panel} onResize={setWidth} />}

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
              className="m-auto w-[22rem] rounded-lg border border-accent bg-panel p-4 text-primary break-keep backdrop:bg-bg/60"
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
              <h3 className="font-semibold">{ko.mission.resultCommands}</h3>
              <ul className="mt-1 mb-3 flex flex-wrap gap-1.5">
                {result.commands.map((c) => (
                  <li key={c}>
                    <code className="rounded border border-border bg-raised px-1.5 py-0.5 font-mono">
                      {c}
                    </code>
                  </li>
                ))}
              </ul>
              {result.saveFailed ? (
                <p role="alert" className="mb-3 text-danger">
                  {ko.mission.saveError}
                </p>
              ) : (
                info && (
                  <p className="mb-3 text-success">
                    {ko.mission.resultCardsAdded(info.cards.map((c) => c.title).join(", "))}
                  </p>
                )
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
          <p className="shrink-0 px-3 py-1 text-[0.6875rem] text-muted">{ko.mission.tabNote}</p>
        </section>
      </div>
    </div>
  );
}

/** 보스에서 되돌릴 수 없는 실수를 했을 때의 엔딩 화면. */
function GameOver(props: { retry: () => void; pending: boolean; failed: boolean }) {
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

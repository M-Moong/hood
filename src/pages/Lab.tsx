import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Check, Circle } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { LoginBrowser } from "@/components/LoginBrowser";
import { Markdown } from "@/components/Markdown";
import { Terminal, type TerminalReply } from "@/components/Terminal";
import { TerminalWindow } from "@/components/TerminalWindow";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import {
  labHint,
  labInput,
  resetLab,
  startLab,
  stopLab,
  type LabStarted,
  type WebReply,
} from "@/lib/api";

const stop = (session: string) => void Promise.resolve(stopLab(session)).catch(() => {});

export function Lab() {
  const { labId = "" } = useParams();
  // key: 실습이 바뀌면 이전 세션 상태를 모두 버린다.
  return <LabView key={labId} labId={labId} />;
}

function LabView({ labId }: { labId: string }) {
  const client = useQueryClient();
  const [attempt, setAttempt] = useState(0);
  const [lab, setLab] = useState<LabStarted | null>(null);
  const [startFailed, setStartFailed] = useState(false);
  const [done, setDone] = useState<boolean[]>([]);
  const [hints, setHints] = useState<string[]>([]);
  const [generation, setGeneration] = useState(0);
  const [lost, setLost] = useState(false);
  const [saveFailed, setSaveFailed] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [maximized, setMaximized] = useState(false);
  const maximizedRef = useRef(false);
  const navigate = useNavigate();
  const goalsHeading = useRef<HTMLHeadingElement>(null);
  const resetTrigger = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    maximizedRef.current = maximized;
  });
  const cancelReset = () => {
    setConfirming(false);
    // 확인 칸이 사라지면 포커스가 잃히므로 처음 누른 버튼으로 돌려보낸다.
    requestAnimationFrame(() => resetTrigger.current?.focus());
  };

  // 화면에 있는 동안만 세션을 둔다. 떠나면 종료한다(StrictMode의 두 번 실행에도 안전).
  useEffect(() => {
    let cancelled = false;
    let session: string | undefined;
    startLab(labId).then(
      (s) => {
        if (cancelled) return stop(s.session);
        session = s.session;
        setLab(s);
        setDone(s.done);
      },
      () => {
        if (!cancelled) setStartFailed(true);
      },
    );
    return () => {
      cancelled = true;
      if (session) stop(session);
    };
  }, [labId, attempt]);

  const hint = useMutation({
    mutationFn: () => labHint(lab!.session),
    onSuccess: (h) => {
      if (h.hint) setHints((prev) => [...prev, h.hint!]);
    },
  });
  const reset = useMutation({
    mutationFn: () => resetLab(lab!.session),
    onSuccess: (s) => {
      setLab(s);
      setDone(s.done);
      setHints([]);
      setSaveFailed(false);
      setLost(false);
      setConfirming(false);
      setGeneration((g) => g + 1);
    },
  });

  if (startFailed) {
    return (
      <div className="flex items-center gap-3">
        <p role="alert" className="text-danger">
          {ko.practice.startError}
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
  if (!lab) return <p className="text-muted">{ko.practice.starting}</p>;

  const completed = done.length > 0 && done.every(Boolean);

  const onWebReply = (r: WebReply) => {
    setDone(r.done);
    if (r.completed) {
      setSaveFailed(r.saveFailed);
      void client.invalidateQueries({ queryKey: ["labs"] });
    }
  };

  const run = async (line: string): Promise<TerminalReply> => {
    try {
      const r = await labInput(lab.session, line);
      setDone(r.done);
      if (r.completed) {
        setSaveFailed(r.saveFailed);
        void client.invalidateQueries({ queryKey: ["labs"] });
      }
      return r;
    } catch {
      setLost(true);
      return { output: `${ko.practice.inputError}\n`, clear: false };
    }
  };

  return (
    <div>
      <Link to="/practice" className="mb-2 block text-muted hover:text-primary">
        {ko.practice.back}
      </Link>
      <h1 className="mb-1 text-[1.25rem] font-semibold">{lab.title}</h1>
      <p className="mb-4 text-muted">{ko.practice.safety}</p>

      <div className="grid gap-4 lg:grid-cols-[22rem_minmax(0,1fr)]">
        <aside className="min-w-0">
          <Markdown>{lab.intro}</Markdown>

          <h2 ref={goalsHeading} tabIndex={-1} className="mt-4 mb-2 font-semibold outline-none">
            {ko.practice.goals} ({done.filter(Boolean).length}/{lab.goals.length})
          </h2>
          <ul>
            {lab.goals.map((g, i) => (
              <li key={g.id} className="flex items-start gap-2 py-1">
                {done[i] ? (
                  <Check className="mt-0.5 size-4 shrink-0 text-success" aria-hidden />
                ) : (
                  <Circle className="mt-0.5 size-4 shrink-0 text-muted" aria-hidden />
                )}
                <span className={done[i] ? "text-secondary line-through" : undefined}>
                  {g.text}
                  <span className="sr-only">
                    {" "}
                    ({done[i] ? ko.practice.achieved : ko.practice.notAchieved})
                  </span>
                </span>
              </li>
            ))}
          </ul>
          {completed && (
            <p role="status" className="mt-2 rounded-md border border-success p-2 text-success">
              {ko.practice.allDone}
            </p>
          )}
          {completed && lab.web && (
            <p className="mt-2 rounded-md border border-warning p-2 text-warning">
              {lab.web.outro}
            </p>
          )}
          {/* 목표 달성 변화를 스크린리더에 알린다(항상 존재하는 영역이어야 읽힌다). */}
          <p role="status" className="sr-only">
            {ko.practice.goals} {done.filter(Boolean).length}/{lab.goals.length}
          </p>
          {saveFailed && (
            <p role="alert" className="mt-2 text-danger">
              {ko.practice.saveError}
            </p>
          )}

          <h2 className="mt-4 mb-2 font-semibold">{ko.practice.hints}</h2>
          <ol aria-live="polite" className="mb-2 list-decimal pl-5">
            {hints.map((h, i) => (
              <li key={i} className="py-0.5 text-secondary">
                {h}
              </li>
            ))}
          </ol>
          <Button
            variant="ghost"
            onClick={() => hint.mutate()}
            disabled={hint.isPending || hints.length >= lab.hintsTotal}
          >
            {hints.length >= lab.hintsTotal
              ? ko.practice.noMoreHints
              : ko.practice.showHint(hints.length, lab.hintsTotal)}
          </Button>
          {hint.isError && (
            <p role="alert" className="mt-1 text-danger">
              {ko.practice.hintError}
            </p>
          )}

          <div className="mt-4">
            {confirming ? (
              // key 없이도 마운트 때 취소 버튼에 포커스를 준다(Enter 연타로 초기화되지 않게).
              <div
                role="group"
                aria-label={ko.practice.reset}
                className="rounded-md border border-danger p-3"
                onKeyDown={(e) => e.key === "Escape" && cancelReset()}
              >
                <p className="mb-2">{ko.practice.resetConfirm}</p>
                <div className="flex gap-2">
                  <Button variant="ghost" autoFocus onClick={cancelReset}>
                    {ko.practice.cancel}
                  </Button>
                  <Button onClick={() => reset.mutate()} disabled={reset.isPending}>
                    {ko.practice.resetDo}
                  </Button>
                </div>
                {reset.isError && (
                  <p role="alert" className="mt-2 text-danger">
                    {ko.practice.resetError}
                  </p>
                )}
              </div>
            ) : (
              <Button ref={resetTrigger} variant="ghost" onClick={() => setConfirming(true)}>
                {ko.practice.reset}
              </Button>
            )}
          </div>
        </aside>

        <section
          aria-label={lab.web ? ko.practice.web.browser : ko.practice.terminal}
          className="min-w-0"
        >
          {lab.web ? (
            <>
              <LoginBrowser
                key={`${lab.session}-${generation}`}
                session={lab.session}
                web={lab.web}
                onReply={onWebReply}
                onLost={() => setLost(true)}
              />
              <p className="mt-1 text-muted">{ko.practice.web.help}</p>
            </>
          ) : (
            <>
              <TerminalWindow
                lab={lab.title}
                maximized={maximized}
                onMaximize={setMaximized}
                onEnd={() => void navigate("/practice")}
              >
                <Terminal
                  key={`${lab.session}-${generation}`}
                  label={ko.practice.terminal}
                  banner={ko.practice.banner}
                  prompt={lab.prompt}
                  run={run}
                  onExit={() =>
                    maximizedRef.current ? setMaximized(false) : goalsHeading.current?.focus()
                  }
                />
              </TerminalWindow>
              <p className="mt-1 text-muted">{ko.practice.terminalHelp}</p>
            </>
          )}
          {lost && (
            <div className="mt-2 flex items-center gap-3">
              <p role="alert" className="text-danger">
                {ko.practice.connectionLost}
              </p>
              <Button
                onClick={() => {
                  setLab(null);
                  setHints([]);
                  setLost(false);
                  setSaveFailed(false);
                  setConfirming(false);
                  setAttempt((a) => a + 1);
                }}
              >
                {ko.practice.restart}
              </Button>
            </div>
          )}
        </section>
      </div>
    </div>
  );
}

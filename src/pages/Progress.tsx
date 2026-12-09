import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { QueryState } from "@/components/QueryState";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { exportProgress, resetAll } from "@/lib/api";
import { useLabs } from "@/lib/labs";
import { summarize, useLearning } from "@/lib/learning";

export function Progress() {
  const client = useQueryClient();
  const learning = useLearning();
  const labs = useLabs();
  const { data } = learning;
  const [step, setStep] = useState<0 | 1 | 2>(0);
  const trigger = useRef<HTMLButtonElement>(null);
  const cancel = () => {
    setStep(0);
    requestAnimationFrame(() => trigger.current?.focus());
  };
  const exporting = useMutation({ mutationFn: exportProgress });
  const reset = useMutation({
    mutationFn: resetAll,
    onSuccess: () => {
      setStep(0);
      return client.invalidateQueries();
    },
  });

  if (!data || !labs.data) {
    return (
      <QueryState
        isError={learning.isError || labs.isError}
        retry={() => {
          void learning.refetch();
          void labs.refetch();
        }}
      />
    );
  }
  const { lessons } = summarize(data);
  // 레슨과 실습 완료를 한 목록에 최신순으로 보여 준다. 콘텐츠에서 사라진 실습 기록은 숨긴다.
  const history = [
    ...data.completions.map((c) => ({
      key: `lesson:${c.lessonId}`,
      kind: ko.progress.kindLesson,
      title: lessons.find((l) => l.id === c.lessonId)?.title ?? c.lessonId,
      at: c.at,
    })),
    ...labs.data.flatMap((l) =>
      l.completedAt === null
        ? []
        : [{ key: `lab:${l.id}`, kind: ko.progress.kindLab, title: l.title, at: l.completedAt }],
    ),
  ].sort((a, b) => b.at - a.at);

  return (
    <section className="max-w-2xl">
      <h1 className="mb-4 text-[1rem] font-semibold">{ko.nav.progress}</h1>

      <h2 className="mb-2 text-muted">{ko.progress.history}</h2>
      {history.length === 0 && <p>{ko.progress.empty}</p>}
      <ul className="mb-6">
        {history.map((h) => (
          <li key={h.key} className="flex justify-between gap-3 border-b border-border py-1.5">
            <span>
              <span className="mr-2 text-muted">{h.kind}</span>
              {h.title}
            </span>
            <time className="text-muted" dateTime={new Date(h.at).toISOString()}>
              {new Date(h.at).toLocaleString("ko-KR")}
            </time>
          </li>
        ))}
      </ul>

      <h2 className="mb-2 text-muted">{ko.progress.data}</h2>
      <Button onClick={() => exporting.mutate()} disabled={exporting.isPending}>
        {ko.progress.export}
      </Button>
      {exporting.data && (
        <p role="status" className="mt-2 break-all select-text">
          {ko.progress.exported} <code>{exporting.data}</code>
        </p>
      )}
      {exporting.isError && (
        <p role="alert" className="mt-2 text-danger">
          {ko.progress.exportError}
        </p>
      )}

      <div className="mt-4">
        {step === 0 ? (
          <Button ref={trigger} variant="ghost" onClick={() => setStep(1)}>
            {ko.progress.reset}
          </Button>
        ) : (
          // key: 단계마다 새로 그려 취소 버튼에 포커스를 준다(Enter 연타로 삭제되지 않게).
          <div
            key={step}
            role="group"
            aria-label={ko.progress.reset}
            className="rounded-md border border-danger p-3"
            onKeyDown={(e) => e.key === "Escape" && cancel()}
          >
            <p className="mb-2">{step === 1 ? ko.progress.confirm1 : ko.progress.confirm2}</p>
            <div className="flex gap-2">
              <Button variant="ghost" autoFocus onClick={cancel}>
                {ko.progress.cancel}
              </Button>
              {step === 1 ? (
                <Button onClick={() => setStep(2)}>{ko.progress.continue}</Button>
              ) : (
                <Button onClick={() => reset.mutate()} disabled={reset.isPending}>
                  {ko.progress.deleteAll}
                </Button>
              )}
            </div>
            {reset.isError && (
              <p role="alert" className="mt-2 text-danger">
                {ko.progress.resetError}
              </p>
            )}
          </div>
        )}
      </div>
    </section>
  );
}

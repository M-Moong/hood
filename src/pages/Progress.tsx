import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { QueryState } from "@/components/QueryState";
import { Tracks } from "@/components/Tracks";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { exportProgress, resetAll } from "@/lib/api";
import { useMissions } from "@/lib/missions";

export function Progress() {
  const client = useQueryClient();
  const { data, isError, refetch } = useMissions();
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

  if (!data) return <QueryState isError={isError} retry={refetch} />;

  return (
    <section className="max-w-2xl">
      <h1 className="mb-4 text-[1.25rem] font-semibold">{ko.nav.progress}</h1>

      <div className="mb-6">
        <Tracks data={data} />
      </div>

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

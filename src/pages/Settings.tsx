import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { DevTools } from "@/components/DevTools";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { exportProgress, resetAll } from "@/lib/api";
import { useInstallUpdate, useUpdate } from "@/lib/update";

function ResetAll() {
  const client = useQueryClient();
  const [step, setStep] = useState<0 | 1 | 2>(0);
  const trigger = useRef<HTMLButtonElement>(null);
  const cancel = () => {
    setStep(0);
    requestAnimationFrame(() => trigger.current?.focus());
  };
  const reset = useMutation({
    mutationFn: resetAll,
    onSuccess: () => {
      setStep(0);
      return client.invalidateQueries();
    },
  });

  return (
    <div className="mt-4 border-t border-border pt-4">
      <p className="mb-2">{ko.reset.hint}</p>
      {step === 0 ? (
        <Button ref={trigger} variant="danger" onClick={() => setStep(1)}>
          {ko.reset.button}
        </Button>
      ) : (
        // key: 단계마다 새로 그려 취소 버튼에 포커스를 준다(Enter 연타로 삭제되지 않게).
        <div
          key={step}
          role="group"
          aria-label={ko.reset.button}
          className="rounded-md border border-danger p-3"
          onKeyDown={(e) => e.key === "Escape" && cancel()}
        >
          <p className="mb-2">{step === 1 ? ko.reset.confirm1 : ko.reset.confirm2}</p>
          <div className="flex gap-2">
            <Button variant="ghost" autoFocus onClick={cancel}>
              {ko.reset.cancel}
            </Button>
            {step === 1 ? (
              <Button onClick={() => setStep(2)}>{ko.reset.continue}</Button>
            ) : (
              <Button onClick={() => reset.mutate()} disabled={reset.isPending}>
                {ko.reset.deleteAll}
              </Button>
            )}
          </div>
          {reset.isError && (
            <p role="alert" className="mt-2 text-danger">
              {ko.reset.error}
            </p>
          )}
        </div>
      )}
    </div>
  );
}

function Updates() {
  const { data: version, isError, isFetching, refetch } = useUpdate();
  const { install, busy, failed } = useInstallUpdate();
  // 시작 때의 자동 확인 실패는 알리지 않고, 직접 확인한 결과만 말한다.
  const [asked, setAsked] = useState(false);
  const status = version
    ? ko.update.available(version)
    : asked && !isFetching
      ? isError
        ? ko.update.checkFailed
        : ko.update.latest
      : null;

  return (
    <fieldset className="mb-4 rounded-md border border-border bg-panel p-4">
      <legend className="px-1 text-muted">{ko.update.legend}</legend>
      <div className="flex flex-wrap gap-2">
        <Button
          variant="outline"
          disabled={isFetching || busy}
          onClick={() => {
            setAsked(true);
            void refetch();
          }}
        >
          {isFetching ? ko.update.checking : ko.update.check}
        </Button>
        {version && (
          <Button disabled={busy} onClick={install}>
            {busy ? ko.update.busy : ko.update.install}
          </Button>
        )}
      </div>
      {status && (
        <p role="status" className="mt-2">
          {status}
        </p>
      )}
      {failed && (
        <p role="alert" className="mt-2 text-danger">
          {ko.update.failed}
        </p>
      )}
    </fieldset>
  );
}

export function Settings() {
  const exporting = useMutation({ mutationFn: exportProgress });

  return (
    <section className="max-w-md">
      <h1 className="mb-4 text-[1.25rem] font-semibold">{ko.nav.settings}</h1>
      <p className="mb-4 text-muted">{ko.settings.zoomHint}</p>
      <fieldset className="mb-4 rounded-md border border-border bg-panel p-4">
        <legend className="px-1 text-muted">{ko.settings.data}</legend>
        <Button onClick={() => exporting.mutate()} disabled={exporting.isPending}>
          {ko.settings.export}
        </Button>
        {exporting.data && (
          <p role="status" className="mt-2 break-all select-text">
            {ko.settings.exported} <code>{exporting.data}</code>
          </p>
        )}
        {exporting.isError && (
          <p role="alert" className="mt-2 text-danger">
            {ko.settings.exportError}
          </p>
        )}
        <ResetAll />
      </fieldset>
      <Updates />
      <fieldset className="mb-4 rounded-md border border-border bg-panel p-4 break-keep">
        <legend className="px-1 text-muted">{ko.about.legend}</legend>
        <p className="mb-2">{ko.legal}</p>
        <p>{ko.about.report}</p>
        <p className="break-all select-text">
          <code>{ko.about.issuesUrl}</code>
        </p>
      </fieldset>
      {import.meta.env.DEV && <DevTools />}
    </section>
  );
}

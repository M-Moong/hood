import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { DevTools } from "@/components/DevTools";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import type { Tone } from "@/i18n/tones";
import {
  exportProgress,
  getLogDir,
  importProgress,
  resetAll,
  setSettings,
  type Settings as SettingsValue,
} from "@/lib/api";
import { useSettings } from "@/lib/settings";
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

/** Rust의 상한과 같다. 큰 파일은 읽기 전에 거른다. */
const MAX_IMPORT = 1024 * 1024;

function Import() {
  const client = useQueryClient();
  const input = useRef<HTMLInputElement>(null);
  const [file, setFile] = useState<File | null>(null);
  const load = useMutation({
    mutationFn: async (f: File) => {
      if (f.size > MAX_IMPORT) throw "import_invalid";
      await importProgress(await f.text());
    },
    onSuccess: () => client.invalidateQueries(),
    onSettled: () => setFile(null),
  });
  const error =
    load.error === ("import_invalid" as unknown)
      ? ko.settings.importInvalid
      : load.error === ("import_version" as unknown)
        ? ko.settings.importVersion
        : ko.settings.importError;

  return (
    <div className="mt-2">
      <input
        ref={input}
        type="file"
        accept=".json,application/json"
        data-testid="import-file"
        className="hidden"
        onChange={(e) => {
          load.reset();
          setFile(e.target.files?.[0] ?? null);
          // 같은 파일을 다시 골라도 change가 나게 한다.
          e.target.value = "";
        }}
      />
      <Button variant="outline" onClick={() => input.current?.click()}>
        {ko.settings.import}
      </Button>
      {file && (
        <div
          role="group"
          aria-label={ko.settings.import}
          className="mt-2 rounded-md border border-danger p-3"
          onKeyDown={(e) => e.key === "Escape" && setFile(null)}
        >
          <p className="mb-2 break-all">{ko.settings.importConfirm(file.name)}</p>
          <div className="flex gap-2">
            <Button variant="ghost" autoFocus onClick={() => setFile(null)}>
              {ko.reset.cancel}
            </Button>
            <Button onClick={() => load.mutate(file)} disabled={load.isPending}>
              {ko.settings.importDo}
            </Button>
          </div>
        </div>
      )}
      {load.isSuccess && (
        <p role="status" className="mt-2">
          {ko.settings.imported}
        </p>
      )}
      {load.isError && (
        <p role="alert" className="mt-2 text-danger">
          {error}
        </p>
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
    <section
      aria-labelledby="settings-update"
      className="rounded-md border border-border bg-panel p-4"
    >
      <h2 id="settings-update" className="mb-3 font-semibold">
        {ko.update.legend}
      </h2>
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
    </section>
  );
}

function ToneChoice() {
  const client = useQueryClient();
  const { data } = useSettings();
  const save = useMutation({
    mutationFn: setSettings,
    // 저장에 실패하면 저장된 값으로 되돌려 보여 준다.
    onError: () => client.invalidateQueries({ queryKey: ["settings"] }),
  });
  const pick = (tone: Tone) => {
    const now = client.getQueryData<SettingsValue>(["settings"]);
    if (!now) return;
    client.setQueryData(["settings"], { ...now, tone });
    save.mutate({ ...now, tone });
  };

  return (
    <fieldset className="rounded-md border border-border bg-panel p-4 break-keep">
      <legend className="sr-only">{ko.settings.tone}</legend>
      <h2 aria-hidden className="mb-3 font-semibold">
        {ko.settings.tone}
      </h2>
      {(Object.keys(ko.settings.tones) as Tone[]).map((tone) => (
        <label key={tone} className="flex cursor-pointer items-start gap-2 py-1.5">
          <input
            type="radio"
            name="tone"
            className="mt-1 accent-accent"
            checked={!!data && (data.tone ?? "hoodman") === tone}
            onChange={() => pick(tone)}
          />
          <span>
            {ko.settings.tones[tone].name}
            <span className="block text-muted">{ko.settings.tones[tone].sample}</span>
          </span>
        </label>
      ))}
      {save.isError && (
        <p role="alert" className="mt-2 text-danger">
          {ko.settings.saveError}
        </p>
      )}
    </fieldset>
  );
}

export function Settings() {
  const exporting = useMutation({ mutationFn: exportProgress });
  const logDir = useQuery({ queryKey: ["log_dir"], queryFn: getLogDir });

  return (
    <section>
      <h1 className="mb-4 text-[1.25rem] font-semibold">{ko.nav.settings}</h1>
      <p className="mb-4 text-muted">{ko.settings.zoomHint}</p>
      <div className="grid grid-cols-[repeat(auto-fit,minmax(min(20rem,100%),1fr))] items-start gap-4">
        <section
          aria-labelledby="settings-data"
          className="rounded-md border border-border bg-panel p-4"
        >
          <h2 id="settings-data" className="mb-3 font-semibold">
            {ko.settings.data}
          </h2>
          <Button
            variant="outline"
            onClick={() => exporting.mutate()}
            disabled={exporting.isPending}
          >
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
          <Import />
          {logDir.data && (
            <p className="mt-2 break-all text-muted select-text">
              {ko.settings.logDir} <code>{logDir.data}</code>
            </p>
          )}
          <ResetAll />
        </section>
        <div className="grid gap-4">
          <ToneChoice />
          <Updates />
          <section
            aria-labelledby="settings-about"
            className="rounded-md border border-border bg-panel p-4 break-keep"
          >
            <h2 id="settings-about" className="mb-3 font-semibold">
              {ko.about.legend}
            </h2>
            <p className="mb-2">{ko.legal}</p>
            <p>{ko.about.report}</p>
            <p className="break-all text-muted select-text">
              <code>{ko.about.issuesUrl}</code>
            </p>
          </section>
        </div>
      </div>
      {import.meta.env.DEV && <DevTools />}
    </section>
  );
}

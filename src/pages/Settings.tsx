import { useMutation, useQueryClient } from "@tanstack/react-query";
import { QueryState } from "@/components/QueryState";
import { ko } from "@/i18n/ko";
import { setSettings, type Settings as Values } from "@/lib/api";
import { useSettings } from "@/lib/settings";

export function Settings() {
  const client = useQueryClient();
  const { data, isError, refetch } = useSettings();
  const save = useMutation({
    mutationFn: setSettings,
    onSuccess: (_, values) => client.setQueryData(["settings"], values),
  });

  if (!data) return <QueryState isError={isError} retry={refetch} />;

  function group<K extends keyof Values>(
    key: K,
    legend: string,
    labels: Record<Values[K], string>,
    hint?: string,
  ) {
    return (
      <fieldset className="mb-4 rounded-md border border-border bg-panel p-4">
        <legend className="px-1 text-muted">{legend}</legend>
        <div className="flex flex-wrap gap-x-4 gap-y-2">
          {(Object.entries(labels) as [Values[K], string][]).map(([value, label]) => (
            <label key={value} className="flex items-center gap-1.5">
              <input
                type="radio"
                name={key}
                className="accent-accent"
                checked={data![key] === value}
                onChange={() => save.mutate({ ...data!, [key]: value })}
              />
              {label}
            </label>
          ))}
        </div>
        {hint && <p className="mt-2 text-muted">{hint}</p>}
      </fieldset>
    );
  }

  return (
    <section className="max-w-md">
      <h1 className="mb-4 text-[1.25rem] font-semibold">{ko.nav.settings}</h1>
      {group("fontSize", ko.settings.fontSize, ko.settings.fontSizes, ko.settings.fontSizeHint)}
      {save.isError && (
        <p role="alert" className="text-danger">
          {ko.settings.saveError}
        </p>
      )}
    </section>
  );
}

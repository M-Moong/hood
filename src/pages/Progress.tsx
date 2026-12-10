import { useMutation, useQueryClient } from "@tanstack/react-query";
import { LayoutGrid, Route } from "lucide-react";
import { ChapterCards, ChapterPath } from "@/components/Chapters";
import { QueryState } from "@/components/QueryState";
import { ko } from "@/i18n/ko";
import { setSettings, type Settings } from "@/lib/api";
import { useMissions } from "@/lib/missions";
import { useSettings } from "@/lib/settings";
import { cn } from "@/lib/utils";

const views = [
  { value: "cards", label: ko.chapter.cards, icon: LayoutGrid },
  { value: "path", label: ko.chapter.path, icon: Route },
] as const;

export function Progress() {
  const client = useQueryClient();
  const { data, isError, refetch } = useMissions();
  const settings = useSettings().data;
  const save = useMutation({
    mutationFn: setSettings,
    onSuccess: (_, values: Settings) => client.setQueryData(["settings"], values),
  });

  if (!data) return <QueryState isError={isError} retry={refetch} />;

  const view = settings?.progressView ?? "cards";
  const View = view === "path" ? ChapterPath : ChapterCards;

  return (
    <section className="flex h-full flex-col">
      <div className="mb-4 flex items-center justify-between gap-3">
        <h1 className="text-[1.25rem] font-semibold">{ko.nav.progress}</h1>
        <div role="group" aria-label={ko.chapter.view} className="flex gap-1">
          {views.map(({ value, label, icon: Icon }) => (
            <button
              key={value}
              type="button"
              title={label}
              aria-label={label}
              aria-pressed={view === value}
              disabled={!settings}
              onClick={() => settings && save.mutate({ ...settings, progressView: value })}
              className={cn(
                "grid size-8 place-items-center rounded-md",
                view === value ? "bg-raised text-primary" : "text-muted hover:bg-raised/50",
              )}
            >
              <Icon className="size-4" aria-hidden />
            </button>
          ))}
        </div>
      </div>
      {save.isError && (
        <p role="alert" className="mb-2 text-danger">
          {ko.settings.saveError}
        </p>
      )}
      <View data={data} />
    </section>
  );
}

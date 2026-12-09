import { useQuery } from "@tanstack/react-query";
import { Link } from "react-router";
import { ProgressBar } from "@/components/ProgressBar";
import { QueryState } from "@/components/QueryState";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { getAppInfo, type LabSummary } from "@/lib/api";
import { useLabs } from "@/lib/labs";
import { summarize, useLearning } from "@/lib/learning";

export function Dashboard() {
  const learning = useLearning();
  const labs = useLabs();
  const info = useQuery({ queryKey: ["app_info"], queryFn: getAppInfo });

  return (
    <section className="max-w-2xl">
      <h1 className="mb-4 text-[1rem] font-semibold">{ko.nav.dashboard}</h1>
      {learning.data && labs.data ? (
        <Overview data={learning.data} labs={labs.data} />
      ) : (
        <QueryState
          isError={learning.isError || labs.isError}
          retry={() => {
            void learning.refetch();
            void labs.refetch();
          }}
        />
      )}
      {info.data && (
        <p data-testid="app-info" className="mt-4 text-muted">
          {info.data.name} v{info.data.version}
        </p>
      )}
    </section>
  );
}

/** 전체 진행률은 레슨과 실습을 함께 센다. */
function Overview({ data, labs }: { data: Parameters<typeof summarize>[0]; labs: LabSummary[] }) {
  const { lessons, doneCount: lessonsDone, next } = summarize(data);
  const total = lessons.length + labs.length;
  const doneCount = lessonsDone + labs.filter((l) => l.completed).length;
  const percent = total ? Math.round((doneCount / total) * 100) : 0;
  const recent = data.recent.flatMap((r) => lessons.filter((l) => l.id === r.lessonId)).slice(0, 3);

  return (
    <div className="grid gap-3">
      <div className="rounded-md border border-border bg-panel p-4">
        <h2 className="mb-2 text-muted">{ko.dashboard.progress}</h2>
        <p className="mb-2 text-[1.25rem] font-semibold">
          {percent}%{" "}
          <span className="text-[0.8125rem] font-normal text-secondary">
            {ko.common.count(doneCount, total)}
          </span>
        </p>
        <ProgressBar value={doneCount} max={total} label={ko.dashboard.progress} />
      </div>

      <div className="rounded-md border border-border bg-panel p-4">
        <h2 className="mb-2 text-muted">{ko.dashboard.next}</h2>
        {next ? (
          <div className="flex items-center justify-between gap-3">
            <p>
              {next.title}
              <span className="ml-2 text-muted">{ko.common.minutes(next.minutes)}</span>
            </p>
            <Button asChild>
              <Link to={`/learning/${next.id}`}>{ko.dashboard.start}</Link>
            </Button>
          </div>
        ) : (
          <p>{ko.dashboard.allDone}</p>
        )}
      </div>

      <div className="rounded-md border border-border bg-panel p-4">
        <h2 className="mb-2 text-muted">{ko.dashboard.recent}</h2>
        {recent.length === 0 && <p>{ko.dashboard.noRecent}</p>}
        <ul>
          {recent.map((l) => (
            <li key={l.id}>
              <Link
                to={`/learning/${l.id}`}
                className="block rounded-md py-1 hover:text-accent-hover focus-visible:outline-2 focus-visible:outline-accent"
              >
                {l.title}
              </Link>
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}

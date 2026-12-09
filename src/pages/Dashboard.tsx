import { useQuery } from "@tanstack/react-query";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { getAppInfo } from "@/lib/api";

export function Dashboard() {
  const { data, isPending, isError, refetch } = useQuery({
    queryKey: ["app_info"],
    queryFn: getAppInfo,
    retry: false,
  });

  return (
    <section>
      <h1 className="mb-4 text-[16px] font-semibold">{ko.nav.dashboard}</h1>
      <div className="max-w-sm rounded-md border border-border bg-panel p-4">
        <h2 className="mb-2 text-muted">{ko.dashboard.appInfo}</h2>
        {isPending && <p>{ko.dashboard.loading}</p>}
        {isError && (
          <div className="flex items-center gap-3">
            <p className="text-danger">{ko.dashboard.error}</p>
            <Button onClick={() => void refetch()}>{ko.dashboard.retry}</Button>
          </div>
        )}
        {data && (
          <p data-testid="app-info">
            {data.name} v{data.version}
          </p>
        )}
      </div>
    </section>
  );
}

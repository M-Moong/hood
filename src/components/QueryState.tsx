import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";

export function QueryState({ isError, retry }: { isError: boolean; retry: () => unknown }) {
  if (!isError) return <p className="text-muted">{ko.common.loading}</p>;
  return (
    <div className="flex items-center gap-3">
      <p role="alert" className="text-danger">
        {ko.common.loadError}
      </p>
      <Button onClick={() => void retry()}>{ko.common.retry}</Button>
    </div>
  );
}

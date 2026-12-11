import { useState } from "react";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { useInstallUpdate, useUpdate } from "@/lib/update";

/** 새 버전 알림. "나중에"는 이번 실행에서 그 버전을 다시 알리지 않는다. */
export function UpdateToast({ hidden }: { hidden: boolean }) {
  const { data: version } = useUpdate();
  const { install, busy, failed } = useInstallUpdate();
  const [dismissed, setDismissed] = useState<string>();

  if (hidden || !version || version === dismissed) return null;
  return (
    <div
      role="status"
      className="fixed right-4 bottom-4 z-20 w-72 rounded-md border border-border bg-raised p-4 shadow-lg"
    >
      <p className="font-semibold text-primary">{ko.update.available(version)}</p>
      {failed && <p className="mt-1 text-danger">{ko.update.failed}</p>}
      <div className="mt-3 flex justify-end gap-2">
        <Button variant="ghost" disabled={busy} onClick={() => setDismissed(version)}>
          {ko.update.later}
        </Button>
        <Button disabled={busy} onClick={install}>
          {busy ? ko.update.busy : ko.update.install}
        </Button>
      </div>
    </div>
  );
}

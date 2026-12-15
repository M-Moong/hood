import { UpdateToast } from "@/components/UpdateToast";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import type { StartupNotice } from "@/lib/api";

function Message({ notice }: { notice: StartupNotice }) {
  return (
    <>
      <p className="mb-2">{ko.startup[notice.kind]}</p>
      <code className="block break-all select-text">{notice.path}</code>
    </>
  );
}

export function StartupBlocked({ notice }: { notice: StartupNotice }) {
  return (
    <main className="mx-auto max-w-xl p-6">
      <div role="alert">
        <Message notice={notice} />
      </div>
      <UpdateToast hidden={false} />
    </main>
  );
}

export function StartupRecovered({
  notice,
  onDismiss,
}: {
  notice: StartupNotice;
  onDismiss: () => void;
}) {
  return (
    <div role="alert" className="m-2 rounded-md border border-danger bg-panel p-3">
      <Message notice={notice} />
      <Button variant="ghost" className="mt-2" onClick={onDismiss}>
        {ko.startup.dismiss}
      </Button>
    </div>
  );
}

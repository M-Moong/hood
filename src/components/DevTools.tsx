// 개발 빌드 전용 테스트 도구(docs/testing.md). release 번들에 글자가 남지 않게 문구도 ko.ts가 아닌 여기에 둔다.
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { invoke } from "@tauri-apps/api/core";
import { useNavigate } from "react-router";
import { Button } from "@/components/ui/button";
import { resetAll } from "@/lib/api";

interface Seeded {
  stageId: string;
  bossId: string;
  lastLine: string | null;
}

/** 조건이 참이 될 때까지 기다린다. 10분이 지나면 그만둔다. */
async function until(test: () => unknown) {
  for (let i = 0; i < 6000; i++) {
    if (test()) return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error("timeout");
}

/** 터미널에 한 줄을 붙여 넣고 Enter를 누른다. */
async function type(line: string) {
  const input = () => document.querySelector<HTMLTextAreaElement>(".xterm-helper-textarea");
  // 이어하기 화면이 그려져 프롬프트가 나온 뒤에 넣는다.
  await until(() => document.querySelector(".xterm-rows")?.textContent?.includes("student@"));
  const data = new DataTransfer();
  data.setData("text/plain", line);
  input()!.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true }));
  input()!.dispatchEvent(
    new KeyboardEvent("keydown", { key: "Enter", code: "Enter", keyCode: 13, bubbles: true }),
  );
}

export function DevTools() {
  const client = useQueryClient();
  const navigate = useNavigate();

  /** 보스 문 열림·격파 도장의 "처음 본 기록"을 지우고 화면 캐시를 버린다. */
  const forget = () => {
    for (const key of Object.keys(localStorage)) {
      if (key.startsWith("hood.door.") || key.startsWith("hood.stamp."))
        localStorage.removeItem(key);
    }
    client.removeQueries({ queryKey: ["missions"] });
  };

  const run = useMutation({
    mutationFn: async (action: "reset" | "seed" | "clear") => {
      if (action === "reset") {
        await resetAll();
        forget();
        await client.invalidateQueries();
        return "진행을 초기화했습니다.";
      }
      const seeded = await invoke<Seeded>("dev_seed", { play: action === "clear" });
      forget();
      if (action === "seed") return "STAGE 06까지 클리어 상태입니다.";

      const path = `/missions/${seeded.stageId}`;
      void navigate(path);
      await type(seeded.lastLine!);
      // 결과 창이 닫히면 지도로 간다. "다음 스테이지"로 나갔으면 그대로 둔다.
      await until(() => document.querySelector("dialog"));
      await until(() => !document.querySelector("dialog"));
      if (window.location.pathname === path) void navigate("/missions");
      return "";
    },
  });

  return (
    <section aria-label="테스트 도구" className="mt-4 rounded-md border border-warning p-4">
      <h2 className="mb-2 text-warning">테스트 도구 (개발 빌드 전용)</h2>
      <p className="mb-2 text-muted">아래 버튼은 지금 진행 기록을 지웁니다.</p>
      <div className="flex flex-wrap gap-2">
        <Button variant="outline" disabled={run.isPending} onClick={() => run.mutate("reset")}>
          진행 초기화
        </Button>
        <Button variant="outline" disabled={run.isPending} onClick={() => run.mutate("seed")}>
          STAGE 06까지 클리어
        </Button>
        <Button variant="outline" disabled={run.isPending} onClick={() => run.mutate("clear")}>
          STAGE 07 바로 클리어
        </Button>
      </div>
      {run.data && (
        <p role="status" className="mt-2">
          {run.data}
        </p>
      )}
      {run.isError && (
        <p role="alert" className="mt-2 text-danger">
          실패했습니다: {String(run.error)}
        </p>
      )}
    </section>
  );
}

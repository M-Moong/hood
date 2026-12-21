import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { getSettings, setSettings, type Settings } from "./api";

export const useSettings = () => useQuery({ queryKey: ["settings"], queryFn: getSettings });

const ZOOM = { min: 50, max: 200, step: 10, initial: 100 };
/** 저장된 값이 애매해도(103 등) 가장 가까운 단계로 맞춘다. */
const snap = (zoom: number) =>
  Math.min(ZOOM.max, Math.max(ZOOM.min, Math.round(zoom / ZOOM.step) * ZOOM.step));
const rootPx = (zoom: number) => (16 * zoom) / 100;

/** 터미널 글꼴(px): 화면 배율을 따르되 15px 아래로는 내려가지 않는다. */
export const terminalFontSize = (zoom: number = ZOOM.initial) => Math.max(15, rootPx(zoom));

/**
 * 저장된 배율을 문서에 적용하고 Cmd(Ctrl) + / − / 0 을 받는다. 글자·간격은 모두 rem이다.
 * 방금 바꾼 배율을 돌려준다(토스트용). `n`은 누를 때마다 는다.
 */
export function useApplySettings() {
  const client = useQueryClient();
  const { data } = useSettings();
  const { mutate } = useMutation({ mutationFn: setSettings });
  const [changed, setChanged] = useState<{ zoom: number; n: number } | null>(null);

  useEffect(() => {
    if (!data) return;
    document.documentElement.style.fontSize = `${rootPx(snap(data.zoom))}px`;
  }, [data]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!(e.metaKey || e.ctrlKey) || e.altKey) return;
      const step =
        e.key === "+" || e.key === "="
          ? ZOOM.step
          : e.key === "-" || e.key === "_"
            ? -ZOOM.step
            : e.key === "0"
              ? 0
              : null;
      // 연타해도 앞의 값에서 이어가도록 캐시를 바로 읽고 쓴다.
      const now = client.getQueryData<Settings>(["settings"]);
      if (step === null || !now) return;
      e.preventDefault();
      const zoom = step
        ? Math.min(ZOOM.max, Math.max(ZOOM.min, snap(now.zoom) + step))
        : ZOOM.initial;
      setChanged((last) => ({ zoom, n: (last?.n ?? 0) + 1 }));
      if (zoom === now.zoom) return;
      client.setQueryData(["settings"], { ...now, zoom });
      mutate({ ...now, zoom });
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [client, mutate]);

  return changed;
}

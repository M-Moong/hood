import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { getSettings, setSettings, type Settings } from "./api";

export const useSettings = () => useQuery({ queryKey: ["settings"], queryFn: getSettings });

/** 화면 크기 단계(작은 쪽부터). Cmd(Ctrl) + / − 가 한 칸씩 움직인다. */
export const zoomSteps: Settings["fontSize"][] = ["small", "medium", "large", "xlarge", "xxlarge"];
const rootFontSize = { small: 14, medium: 16, large: 18, xlarge: 20, xxlarge: 22 };

/** 터미널 글꼴(px): 화면 크기 설정을 따르되 15px 아래로는 내려가지 않는다. */
export const terminalFontSize = (size: Settings["fontSize"] = "medium") =>
  Math.max(15, rootFontSize[size]);

/** 저장된 화면 크기를 문서에 적용하고 Cmd(Ctrl) + / − / 0 을 받는다. 글자·간격은 모두 rem이다. */
export function useApplySettings() {
  const client = useQueryClient();
  const { data } = useSettings();
  const save = useMutation({
    mutationFn: setSettings,
    onSuccess: (_, values) => client.setQueryData(["settings"], values),
  });

  useEffect(() => {
    if (!data) return;
    document.documentElement.style.fontSize = `${rootFontSize[data.fontSize]}px`;
  }, [data]);

  useEffect(() => {
    if (!data) return;
    const onKey = (e: KeyboardEvent) => {
      if (!(e.metaKey || e.ctrlKey) || e.altKey) return;
      const at = zoomSteps.indexOf(data.fontSize);
      const next =
        e.key === "+" || e.key === "="
          ? zoomSteps[Math.min(at + 1, zoomSteps.length - 1)]
          : e.key === "-" || e.key === "_"
            ? zoomSteps[Math.max(at - 1, 0)]
            : e.key === "0"
              ? "medium"
              : null;
      if (!next) return;
      e.preventDefault();
      if (next !== data.fontSize) save.mutate({ ...data, fontSize: next });
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [data, save]);
}

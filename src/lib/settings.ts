import { useQuery } from "@tanstack/react-query";
import { useEffect } from "react";
import { getSettings } from "./api";

export const useSettings = () => useQuery({ queryKey: ["settings"], queryFn: getSettings });

const rootFontSize = { small: "14px", medium: "16px", large: "18px" };

/** 저장된 테마·글꼴 크기를 문서에 적용한다. 글자 크기는 모두 rem이다. */
export function useApplySettings() {
  const { data } = useSettings();
  useEffect(() => {
    if (!data) return;
    document.documentElement.dataset.theme = data.theme;
    document.documentElement.style.fontSize = rootFontSize[data.fontSize];
  }, [data]);
}

import { useIsMutating, useMutation, useQuery } from "@tanstack/react-query";
import { checkUpdate, installUpdate } from "./api";

const SIX_HOURS = 6 * 60 * 60 * 1000;

/** 앱 시작 때 확인하고 6시간마다 다시 확인한다. */
export const useUpdate = () =>
  useQuery({
    queryKey: ["update"],
    queryFn: checkUpdate,
    staleTime: Infinity,
    gcTime: Infinity,
    refetchInterval: SIX_HOURS,
    refetchIntervalInBackground: true,
  });

/** busy는 알림과 설정 화면이 함께 본다(두 번 받지 않게). */
export function useInstallUpdate() {
  const mutationKey = ["install_update"];
  const install = useMutation({ mutationKey, mutationFn: installUpdate });
  const busy = useIsMutating({ mutationKey }) > 0;
  return { install: () => install.mutate(), busy, failed: install.isError };
}

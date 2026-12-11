import { useEffect, useState } from "react";

/** `.zoom-toast` 애니메이션 길이와 같다. */
const SHOW_MS = 1000;

/** 화면 가운데에 배율을 잠깐 띄운다. 클릭은 통과한다. */
type Changed = { zoom: number; n: number } | null;

export function ZoomToast({ changed }: { changed: Changed }) {
  const [hidden, setHidden] = useState<Changed>(null);
  useEffect(() => {
    if (!changed) return;
    const timer = setTimeout(() => setHidden(changed), SHOW_MS);
    return () => clearTimeout(timer);
  }, [changed]);

  return (
    <div role="status" className="pointer-events-none fixed inset-0 z-50 grid place-items-center">
      {changed && changed !== hidden && (
        <p
          key={changed.n} // 누를 때마다 애니메이션을 다시 시작한다.
          className="zoom-toast rounded-lg border border-border bg-overlay/80 px-5 py-3 text-[1.5rem] font-semibold"
        >
          {changed.zoom}%
        </p>
      )}
    </div>
  );
}

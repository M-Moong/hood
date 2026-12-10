import { Skull } from "lucide-react";
import { useEffect, useState } from "react";
import { Link } from "react-router";
import { ko } from "@/i18n/ko";
import type { Completion, Mission, Track } from "@/lib/api";
import type { Status } from "@/lib/missions";
import { cn } from "@/lib/utils";

// 보스 블록(카드 보기)과 마름모(경로 보기). 상태: 잠김(던전 문) → 도전 → 격파. 문은 처음 볼 때 한 번 열린다.

/** 챕터 id별 보스 아이콘. 아직 없는 챕터는 해골. */
const bossIcons: Record<string, string> = { terminal: "/hoodinal.svg" };
/** index.css의 `.door-leaf` 애니메이션 길이와 같다. */
const OPENING_MS = 600;

/** 직전 스테이지를 다 깬 뒤 처음 보는 동안만 true. 완료 시각을 적어 두어 전체 초기화 뒤에는 다시 보여 준다. */
function useDoorOpening(track: Track, boss: Mission, status: Status, completions: Completion[]) {
  const key = `hood.door.${boss.id}`;
  const ids = new Set(track.missions.map((m) => m.id));
  const stamp = String(
    Math.max(0, ...completions.filter((c) => ids.has(c.missionId)).map((c) => c.at)),
  );
  const [opening, setOpening] = useState(
    () => status === "open" && localStorage.getItem(key) !== stamp,
  );
  useEffect(() => {
    if (!opening) return;
    localStorage.setItem(key, stamp);
    const timer = setTimeout(() => setOpening(false), OPENING_MS);
    return () => clearTimeout(timer);
  }, [opening, key, stamp]);
  return opening;
}

// 선은 1px, 좌표는 .5에 두어 기기 픽셀에 맞춘다. 밝기: 앞 선 100%, 중간 55%, 뒤 30%.
const lines = "fill-none stroke-current [&_*]:[vector-effect:non-scaling-stroke]";
const layer = cn("absolute inset-0 size-full", lines);
const FRAME = "M1.5 71.5V32C1.5 17 16 6 32 .5C48 6 62.5 17 62.5 32V71.5";
const LEAF = "M5.5 71.5V33C5.5 20.5 18 10.5 32 5.5V71.5Z";

/** 왼쪽 문짝(윤곽·흐린 세로 판·작은 링 손잡이). 오른쪽은 좌우로 뒤집어 쓴다. */
const Leaf = () => (
  <>
    <path d={LEAF} opacity="0.8" />
    <path d="M12.5 71.5V24M18.5 71.5V17" opacity="0.25" />
    <path d="M25.5 41V43.5" />
    <circle cx="25.5" cy="46" r="2.5" />
  </>
);

/** 뾰족 아치 양문(선화). 문짝은 겹친 SVG라서 안쪽으로 돌려 열 수 있다. */
function Door({ opening, className }: { opening?: boolean; className?: string }) {
  const leaf = (turn: string) => cn(layer, opening && ["door-leaf", turn]);
  return (
    <span
      className={cn("relative block aspect-[64/72] shrink-0 perspective-[300px]", className)}
      aria-hidden
    >
      <svg viewBox="0 0 64 72" className={layer}>
        <path d={FRAME} />
      </svg>
      <svg viewBox="0 0 64 72" className={cn(leaf("[--turn:78deg]"), "origin-[9%_50%]")}>
        <Leaf />
      </svg>
      <svg viewBox="0 0 64 72" className={cn(leaf("[--turn:-78deg]"), "origin-[91%_50%]")}>
        <g transform="matrix(-1 0 0 1 64 0)">
          <Leaf />
        </g>
      </svg>
    </span>
  );
}

/** 문 양옆 장식 안. A 돌기둥과 벽감, B 선 장식과 횃불 거치대, C 안개와 기둥 그림자. */
const SCENERY = "A" as "A" | "B" | "C";

// 왼쪽 반(오른쪽 끝이 문). 폭 160으로 그려 블록 폭만큼 잘라 보인다.
const scenery = {
  A: (
    <>
      {/* 문 옆 기둥 */}
      <path d="M146.5 66.5V18.5M154.5 66.5V18.5M143.5 18.5H157.5M144.5 15.5H156.5M144.5 66.5H156.5M142.5 69.5H158.5" />
      <path d="M150.5 62V23" opacity="0.3" />
      <g opacity="0.55">
        {/* 한 단 뒤 기둥과 아치 벽감 */}
        <path d="M133.5 68V27.5M138.5 68V27.5M131.5 27.5H140.5M131.5 68.5H140.5" />
        <path d="M102.5 64.5V40C102.5 31 108 26 113.5 23C119 26 124.5 31 124.5 40V64.5ZM99.5 67.5H127.5" />
      </g>
      <g opacity="0.3">
        <path d="M106.5 64V41C106.5 34 110 30 113.5 28C117 30 120.5 34 120.5 41V64" />
        <path d="M86.5 71V34.5M92.5 71V34.5M84.5 34.5H94.5M62.5 71V42.5M66.5 71V42.5M60.5 42.5H68.5" />
      </g>
      <path d="M0 71.5H160" opacity="0.55" />
    </>
  ),
  B: (
    <>
      {/* 걸린 횃불 거치대 */}
      <path d="M135.5 26C131 31 131.5 35 135.5 37C139.5 35 140 31 135.5 26ZM135.5 31C134 33 134.5 35 135.5 37" />
      <path d="M129.5 39.5H141.5L138.5 45.5H132.5ZM135.5 45.5V59M132.5 59.5H138.5M135.5 59.5V63" />
      <path d="M135.5 56C143 55 145 50 145.5 45M142.5 45.5H148.5" opacity="0.55" />
      {/* 바깥으로 퍼지는 장식선 */}
      <g opacity="0.55">
        <path d="M157.5 12V68M154.5 22V60" />
        <path d="M154 36.5H146M124 36.5H30M124 44.5H62" />
        <path d="M154 22C140 22 136 12.5 118 12.5H70M154 60C140 60 136 68.5 118 68.5H70" />
      </g>
      <g opacity="0.3">
        <path d="M118 12.5C110 12.5 108 20.5 114 21.5C118 22 119 18 116 17M118 68.5C110 68.5 108 60.5 114 59.5C118 59 119 63 116 64" />
        <path d="M112 36.5L116 32.5L120 36.5L116 40.5Z" />
      </g>
    </>
  ),
  C: (
    <g className="fill-current stroke-none">
      {/* 기둥 그림자: 가까울수록 진하고, 문 쪽 모서리에만 가는 빛 */}
      <path d="M136 72V14H134V10H152V14H150V72Z" opacity="0.16" />
      <path d="M108 72V25H106V22H120V25H118V72Z" opacity="0.1" />
      <path d="M84 72V34H82V31H93V34H91V72Z" opacity="0.07" />
      <path d="M62 72V41H70V72Z" opacity="0.05" />
      <path d="M149 14H150V72H149ZM117 25H118V72H117Z" opacity="0.35" />
    </g>
  ),
};

const Scenery = ({ className }: { className?: string }) => (
  <svg
    viewBox="0 0 160 72"
    preserveAspectRatio="xMaxYMid slice"
    className={cn(
      "h-[72px] w-0 min-w-0 flex-1 [mask-image:linear-gradient(to_right,transparent,black_65%)]",
      lines,
      className,
    )}
    aria-hidden
  >
    {scenery[SCENERY]}
  </svg>
);

/** C안의 바닥 안개. */
const mist =
  "pointer-events-none absolute inset-x-0 -bottom-2 h-12 bg-[radial-gradient(38%_50%_at_24%_65%,color-mix(in_srgb,currentColor_30%,transparent),transparent),radial-gradient(38%_50%_at_76%_65%,color-mix(in_srgb,currentColor_30%,transparent),transparent),radial-gradient(50%_40%_at_50%_75%,color-mix(in_srgb,currentColor_16%,transparent),transparent)]";

function Icon({ id, className }: { id: string; className: string }) {
  const src = bossIcons[id];
  return src ? (
    <img src={src} alt="" className={className} />
  ) : (
    <Skull className={cn("text-accent-hover", className)} aria-hidden />
  );
}

const Label = ({ className }: { className?: string }) => (
  <span className={cn("block text-[0.6875rem] font-bold tracking-widest", className)}>
    {ko.mission.boss}
  </span>
);

const Stamp = ({ className }: { className?: string }) => (
  <span
    className={cn(
      "-rotate-12 rounded border-2 border-accent bg-panel/85 px-2 text-[0.875rem] font-black tracking-widest text-accent-hover",
      className,
    )}
  >
    {ko.chapter.clear}
  </span>
);

const challengeButton =
  "rounded-md bg-accent-solid px-6 py-1 font-semibold text-white group-hover:bg-accent-solid-hover";

interface Props {
  track: Track;
  boss: Mission;
  status: Status;
  completions: Completion[];
}

export function BossBlock({ track, boss, status, completions }: Props) {
  const opening = useDoorOpening(track, boss, status, completions);
  const name = ko.chapter.boss[track.id];
  const beaten = status === "solo" || status === "assisted";

  if (status === "locked" || opening) {
    return (
      <div
        role="group"
        aria-label={[ko.mission.boss, !opening && ko.track.status.locked].filter(Boolean).join(" ")}
        aria-disabled
        className="mt-4 flex shrink-0 cursor-default flex-col items-center overflow-hidden rounded-md border-2 border-border bg-bg/60 pt-1 text-muted select-none"
      >
        <span className="relative flex w-full justify-center">
          <Scenery />
          <Door opening={opening} className="h-[72px]" />
          <Scenery className="-scale-x-100" />
          {SCENERY === "C" && <span className={mist} />}
        </span>
        <Label />
      </div>
    );
  }

  return (
    <Link
      to={`/missions/${boss.id}`}
      className={cn(
        "group relative mt-10 flex shrink-0 flex-col items-center rounded-md border-2 px-3 pt-15 pb-3 transition-transform hover:-translate-y-[3px]",
        beaten
          ? "border-gold shadow-lg shadow-black/40"
          : "border-accent bg-[radial-gradient(90%_70%_at_50%_100%,#e5383b40,transparent)] shadow-[0_10px_22px_-8px] shadow-accent/60",
      )}
    >
      {/* 5rem 아이콘의 30%(1.5rem)가 위 테두리 밖으로 나온다. */}
      <Icon
        id={track.id}
        className={cn(
          "absolute -top-6 size-20 drop-shadow-[0_6px_8px_#0009]",
          beaten && "opacity-80 saturate-40",
        )}
      />
      <Label className="text-accent-hover" />
      {name && <span className="text-[1.25rem] leading-tight font-bold tracking-wide">{name}</span>}
      {beaten ? (
        <>
          <Stamp className="mt-2" />
          <span className="mt-1.5 text-[0.75rem] text-secondary">{ko.mission.bossCleared}</span>
        </>
      ) : (
        <span className={cn("mt-2", challengeButton)}>{ko.chapter.challenge}</span>
      )}
    </Link>
  );
}

/** 경로 끝의 보스 마름모와 그 아래 글자. */
export function BossNode({ track, boss, status, completions }: Props) {
  const opening = useDoorOpening(track, boss, status, completions);
  const name = ko.chapter.boss[track.id];
  const beaten = status === "solo" || status === "assisted";
  const shut = status === "locked" || opening;

  const body = (
    <>
      <span className="relative z-1 mb-3 grid h-14 w-full place-items-center">
        <span
          className={cn(
            "absolute rotate-45 rounded-md border-2",
            shut
              ? "size-14 border-border bg-bg/60"
              : beaten
                ? "size-12 border-gold bg-panel"
                : "size-12 border-accent bg-panel shadow-[0_0_18px_0] shadow-accent/60",
          )}
        />
        {shut ? (
          <Door opening={opening} className="w-8 text-muted" />
        ) : (
          // 마름모 위 꼭짓점 밖으로 30%쯤 나온다.
          <Icon
            id={track.id}
            className={cn(
              "absolute -top-4 size-12 drop-shadow-[0_4px_6px_#0009]",
              beaten && "opacity-80 saturate-40",
            )}
          />
        )}
      </span>
      <Label className={shut ? "text-muted" : "text-accent-hover"} />
      {shut ? (
        !opening && <span className="sr-only">{ko.track.status.locked}</span>
      ) : (
        <>
          {name && <span className="text-[1rem] font-bold">{name}</span>}
          {beaten ? (
            <>
              <Stamp className="mt-1.5" />
              <span className="mt-1 text-[0.6875rem] text-secondary">{ko.mission.bossCleared}</span>
            </>
          ) : (
            <span className={cn("mt-1.5", challengeButton)}>{ko.chapter.challenge}</span>
          )}
        </>
      )}
    </>
  );
  const box = "flex flex-col items-center px-1 py-2 text-center";
  return shut ? (
    <div className={cn(box, "cursor-default select-none")} aria-disabled>
      {body}
    </div>
  ) : (
    <Link
      to={`/missions/${boss.id}`}
      className={cn(box, "group rounded-md transition-transform hover:-translate-y-[3px]")}
    >
      {body}
    </Link>
  );
}

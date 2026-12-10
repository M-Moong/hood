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

const lines = "fill-none stroke-current [&_*]:[vector-effect:non-scaling-stroke]";
const layer = cn("absolute inset-0 size-full", lines);
const ARCH = "M2 67V26A24 24 0 0 1 50 26V67";

/** 왼쪽 문짝(윤곽과 손잡이 점). 오른쪽은 좌우로 뒤집어 쓴다. */
const Leaf = () => (
  <>
    <path d="M2 67V26A24 24 0 0 1 26 2V67Z" />
    <circle cx="21" cy="44" r="1.8" className="fill-current stroke-none" />
  </>
);

/** 날씬한 아치 양문(선화). 문짝은 겹친 SVG라서 안쪽으로 돌려 열 수 있다. */
function Door({ opening, className }: { opening?: boolean; className?: string }) {
  const leaf = (turn: string) => cn(layer, opening && ["door-leaf", turn]);
  return (
    <span
      className={cn("relative block aspect-[52/68] shrink-0 perspective-[300px]", className)}
      aria-hidden
    >
      <svg viewBox="0 0 52 68" className={layer}>
        <path d={ARCH} />
      </svg>
      <svg viewBox="0 0 52 68" className={cn(leaf("[--turn:78deg]"), "origin-[4%_50%]")}>
        <Leaf />
      </svg>
      <svg viewBox="0 0 52 68" className={cn(leaf("[--turn:-78deg]"), "origin-[96%_50%]")}>
        <g transform="matrix(-1 0 0 1 52 0)">
          <Leaf />
        </g>
      </svg>
    </span>
  );
}

/** 문 왼쪽 벽(엇갈린 벽돌 줄과 문 옆 기둥). 넓게 그려 두고 블록 폭만큼 잘라 보인다. 오른쪽은 뒤집어 쓴다. */
const Wall = ({ className }: { className?: string }) => (
  <svg
    viewBox="0 0 240 68"
    preserveAspectRatio="xMaxYMid slice"
    className={cn("h-[68px] w-0 min-w-0 flex-1 opacity-40", lines, className)}
    aria-hidden
  >
    <path d="M0 16H229M0 33H229M0 50H229M0 67H240" />
    <path d="M213 16V33M181 16V33M149 16V33M117 16V33M85 16V33M53 16V33M21 16V33" />
    <path d="M197 33V50M165 33V50M133 33V50M101 33V50M69 33V50M37 33V50" />
    <path d="M213 50V67M181 50V67M149 50V67M117 50V67M85 50V67M53 50V67M21 50V67" />
    <path d="M231 67V24M238 67V24M229 24H240M229 20H240V24M229 20V24" />
  </svg>
);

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
        className="mt-4 flex shrink-0 cursor-default flex-col items-center overflow-hidden rounded-md border-2 border-border bg-bg/60 pt-1.5 pb-0.5 text-muted select-none"
      >
        <span className="flex w-full">
          <Wall />
          <Door opening={opening} className="h-[68px]" />
          <Wall className="-scale-x-100" />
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
          <Door opening={opening} className="w-7 text-muted" />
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

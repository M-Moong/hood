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

const LEFT = "M34 146V76A66 52 0 0 1 100 24V146Z";
/** 경첩 띠 끝의 말린 장식(왼쪽 문 기준). */
const HINGE = "M34 0H82M62 0C60-13 80-14 77-5M62 0C60 13 80 14 77 5M82 0l5-5M82 0l5 5";

/** 왼쪽 문짝. 오른쪽은 좌우로 뒤집어 쓴다. */
const Leaf = () => (
  <>
    <path d={LEFT} fill="#4d3736" />
    <path d="M51 146V42M68 146V30M84 146V26" stroke="#2c1f22" strokeWidth="2" />
    <path d={LEFT} fill="none" stroke="#25212c" strokeWidth="5" />
    <g fill="none" strokeLinecap="round">
      {[72, 126].map((y) => (
        <g key={y} transform={`translate(0 ${y})`}>
          <path d={HINGE} stroke="#17131b" strokeWidth="6" />
          <path d={HINGE} stroke="#5b5463" strokeWidth="1.2" />
        </g>
      ))}
    </g>
    <g fill="#8a8398">
      {[
        [40, 72],
        [52, 72],
        [40, 126],
        [52, 126],
        [95, 40],
        [95, 62],
        [95, 140],
        [40, 142],
        [68, 142],
      ].map(([x, y]) => (
        <circle key={`${x}-${y}`} cx={x} cy={y} r="1.7" />
      ))}
    </g>
    <circle cx="88" cy="96" r="3" fill="#8f8474" />
    <circle cx="88" cy="105" r="7" fill="none" stroke="#8f8474" strokeWidth="2.5" />
  </>
);

const layer = "absolute inset-0 size-full";

/** 돌 아치와 나무 양문. 문짝은 겹친 SVG라서 안쪽으로 돌려 열 수 있다. */
function Door({ opening, className }: { opening?: boolean; className?: string }) {
  return (
    <span
      className={cn("relative block aspect-[200/152] perspective-[300px]", className)}
      aria-hidden
    >
      <svg viewBox="0 0 200 152" className={layer}>
        <path d="M14 148V76A86 72 0 0 1 186 76V148Z" fill="#5a5564" />
        <path
          d="M14 100H34M14 124H34M166 100H186M166 124H186M14 76H34M166 76H186M23 44L42 56M52 17L63 36M86 5L89 24M114 5L111 24M148 17L137 36M177 44L158 56"
          stroke="#2b2735"
          strokeWidth="2.5"
        />
        <path d="M34 146V76A66 52 0 0 1 166 76V146Z" fill="#0b090f" />
        {opening && <path d="M34 146V76A66 52 0 0 1 166 76V146Z" fill="#e5383b" opacity="0.3" />}
        <path d="M8 149H192" stroke="#6a6475" strokeWidth="4" strokeLinecap="round" />
      </svg>
      <svg
        viewBox="0 0 200 152"
        className={cn(layer, "origin-[17%_50%]", opening && "door-leaf [--turn:78deg]")}
      >
        <Leaf />
      </svg>
      <svg
        viewBox="0 0 200 152"
        className={cn(layer, "origin-[83%_50%]", opening && "door-leaf [--turn:-78deg]")}
      >
        <g transform="matrix(-1 0 0 1 200 0)">
          <Leaf />
        </g>
      </svg>
    </span>
  );
}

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
        className="mt-4 flex shrink-0 flex-col items-center gap-1 rounded-md px-3 py-1 text-muted"
        // 양옆 횃불 빛.
        style={{
          background:
            "radial-gradient(45% 60% at 0% 55%, #e5383b33, transparent), radial-gradient(45% 60% at 100% 55%, #e5383b33, transparent)",
        }}
      >
        <Door opening={opening} className="w-full max-w-48" />
        <Label />
        {!opening && <span className="sr-only">{ko.track.status.locked}</span>}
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
            "absolute size-12 rotate-45 rounded-md border-2 bg-panel",
            shut
              ? "border-border shadow-[0_0_22px_4px] shadow-accent/30"
              : beaten
                ? "border-gold"
                : "border-accent shadow-[0_0_18px_0] shadow-accent/60",
          )}
        />
        {shut ? (
          <Door opening={opening} className="w-16" />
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
    <div className={box}>{body}</div>
  ) : (
    <Link
      to={`/missions/${boss.id}`}
      className={cn(box, "group rounded-md transition-transform hover:-translate-y-[3px]")}
    >
      {body}
    </Link>
  );
}

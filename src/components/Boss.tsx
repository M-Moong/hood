import { Skull } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { Link } from "react-router";
import { ko } from "@/i18n/ko";
import type { Completion, Mission, Track } from "@/lib/api";
import type { Status } from "@/lib/missions";
import { cn } from "@/lib/utils";

// 보스 블록(카드 보기)과 마름모(경로 보기). 상태: 잠김(던전 문) → 도전 → 격파. 문은 처음 볼 때 한 번 열린다.

/** 챕터 id별 보스 아이콘. 아직 없는 챕터는 해골. */
const bossIcons: Record<string, string> = {
  terminal: "/hoodinal.svg",
  logs: "/hoodlog.svg",
  web: "/webhood.svg",
  sqli: "/sqhood.svg",
  network: "/nethood.svg",
  // 임시 추천안. 오너가 고르면 바꾼다.
  crypto: "/crypthood.svg",
  auth: "/authood.svg",
};
/** 문이 거의 열렸을 때(`.door-leaf` 0.6초 중) 잠긴 모습이 열린 모습으로 넘어가기 시작한다. */
const REVEAL_MS = 400;
/** REVEAL_MS + index.css의 `.door-in`·`.door-out` 길이. */
const OPENING_MS = REVEAL_MS + 300;

/** 직전 스테이지를 다 깬 뒤 처음 보는 동안만 true. 완료 시각을 적어 두어 전체 초기화 뒤에는 다시 보여 준다. */
function useDoorOpening({ track, boss, status, completions, delay = 0 }: Props) {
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
    const still = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
    const timer = setTimeout(() => setOpening(false), still ? 0 : OPENING_MS + delay);
    return () => clearTimeout(timer);
  }, [opening, key, stamp, delay]);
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

/** 뾰족 아치 양문(선화). 문짝은 겹친 SVG라서 안쪽으로 돌려 열 수 있다. `fill`은 문 뒤를 가리는 바탕. */
function Door({
  opening,
  delay,
  className,
  fill,
}: {
  opening?: boolean;
  delay?: number;
  className?: string;
  fill?: string;
}) {
  const leaf = (turn: string) => cn(layer, opening && ["door-leaf", turn]);
  const wait = { animationDelay: `${delay ?? 0}ms` };
  return (
    <span
      className={cn("relative block aspect-[64/72] shrink-0 perspective-[300px]", className)}
      aria-hidden
    >
      <svg viewBox="0 0 64 72" className={layer}>
        <path d={FRAME} className={fill} />
      </svg>
      <svg
        viewBox="0 0 64 72"
        style={wait}
        className={cn(leaf("[--turn:78deg]"), "origin-[9%_50%]")}
      >
        <Leaf />
      </svg>
      <svg
        viewBox="0 0 64 72"
        style={wait}
        className={cn(leaf("[--turn:-78deg]"), "origin-[91%_50%]")}
      >
        <g transform="matrix(-1 0 0 1 64 0)">
          <Leaf />
        </g>
      </svg>
    </span>
  );
}

/** 카드 보기 블록의 자리. 세 상태가 같아야 상태가 바뀔 때 카드가 흔들리지 않는다. */
const block = "mt-7 h-[84px] shrink-0 rounded-md";

/** 잠긴 상자의 바탕. 문 아치가 위 테두리를 가리므로 불투명해야 한다. */
const shutBg = "bg-[color-mix(in_srgb,var(--bg)_60%,var(--panel))]";
const shutFill = "fill-[color-mix(in_srgb,var(--bg)_60%,var(--panel))]";

/**
 * 문 왼쪽의 흐린 기둥 그림자(오른쪽 끝이 문). 폭 160으로 그려 블록 폭만큼 잘라 보이고, 바깥 끝은 사라진다.
 * 오른쪽은 뒤집어 쓴다.
 */
const Pillars = ({ className }: { className?: string }) => (
  <svg
    viewBox="0 0 160 72"
    preserveAspectRatio="xMaxYMid slice"
    className={cn(
      "h-[72px] w-0 min-w-0 flex-1 fill-current [mask-image:linear-gradient(to_right,transparent,black_65%)]",
      className,
    )}
    aria-hidden
  >
    {/* 가까울수록 진하고, 문 쪽 모서리에만 가는 빛. 위 테두리를 넘지 않게 낮춘다. */}
    <g transform="translate(0 10.8) scale(1 0.85)">
      <path d="M136 72V14H134V10H152V14H150V72Z" opacity="0.16" />
      <path d="M108 72V25H106V22H120V25H118V72Z" opacity="0.1" />
      <path d="M84 72V34H82V31H93V34H91V72Z" opacity="0.07" />
      <path d="M62 72V41H70V72Z" opacity="0.05" />
      <path d="M149 14H150V72H149ZM117 25H118V72H117Z" opacity="0.35" />
    </g>
  </svg>
);

/** 바닥 안개. */
const mist =
  "pointer-events-none absolute inset-x-0 -bottom-2 h-12 bg-[radial-gradient(38%_45%_at_24%_55%,color-mix(in_srgb,currentColor_30%,transparent),transparent),radial-gradient(38%_45%_at_76%_55%,color-mix(in_srgb,currentColor_30%,transparent),transparent),radial-gradient(50%_35%_at_50%_65%,color-mix(in_srgb,currentColor_16%,transparent),transparent)]";

export function Icon({ id, className }: { id: string; className: string }) {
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

/** 격파를 처음 보는 화면에서만 true. 완료 시각을 적어 두어 전체 초기화 뒤에는 다시 찍는다. */
function useFirstStamp(boss: Mission, completions: Completion[]) {
  const key = `hood.stamp.${boss.id}`;
  const at = completions.find((c) => c.missionId === boss.id)?.at.toString();
  const [seen] = useState(() => localStorage.getItem(key));
  useEffect(() => {
    if (at) localStorage.setItem(key, at);
  }, [key, at]);
  return at !== undefined && at !== seen;
}

const challengeButton =
  "rounded-md bg-accent-solid px-6 py-1 font-semibold text-white group-hover:bg-accent-solid-hover";

interface Props {
  track: Track;
  boss: Mission;
  status: Status;
  completions: Completion[];
  /** 문이 열리기 전에 기다리는 시간(ms). */
  delay?: number;
}

/** 문이 열리는 동안 열린 모습(`.door-in`)과 그 위의 잠긴 모습(`.door-out`)을 겹쳐 둔다. */
const stack = "grid *:[grid-area:1/1]";
const shutLayer = "door-out relative z-1 motion-reduce:hidden";
const revealDelay = (delay = 0) => ({ animationDelay: `${delay + REVEAL_MS}ms` });

export function BossBlock(props: Props) {
  const { track, boss, status, completions, delay } = props;
  const opening = useDoorOpening(props);
  const name = ko.chapter.boss[track.id];
  const beaten = status === "solo" || status === "assisted";
  const slam = useFirstStamp(boss, completions);

  const shut = (
    <div
      role={opening ? undefined : "group"}
      aria-label={opening ? undefined : `${ko.mission.boss} ${ko.track.status.locked}`}
      aria-disabled={!opening || undefined}
      aria-hidden={opening || undefined}
      title={opening ? undefined : ko.track.placementNote}
      style={opening ? revealDelay(delay) : undefined}
      className={cn(
        "flex cursor-default flex-col items-center border-2 border-border text-muted select-none",
        opening ? ["rounded-md", shutLayer] : block,
        shutBg,
      )}
    >
      {/* 아치 꼭대기 10px이 위 테두리 밖으로 나온다(테두리 2px 포함 12px 올림). */}
      <span className="relative -mt-[12px] flex w-full justify-center">
        <Pillars />
        <Door opening={opening} delay={delay} className="h-[72px]" fill={shutFill} />
        <Pillars className="-scale-x-100" />
        <span className={mist} />
      </span>
      {/* relative: 안개 위에 그린다. 왼쪽 여백은 마지막 글자 뒤 자간만큼 맞춘다. */}
      <Label className="relative mt-[3px] pl-[0.22em] text-[0.875rem] leading-[14px] font-semibold tracking-[0.22em] [text-shadow:0_0_4px_var(--bg)]" />
    </div>
  );
  if (status === "locked") return shut;

  return (
    <div className={cn(stack, block)}>
      <Link
        to={`/missions/${boss.id}`}
        style={opening ? revealDelay(delay) : undefined}
        className={cn(
          "group relative block rounded-md transition-transform hover:-translate-y-[3px]",
          opening && "door-in",
          slam && "stamp-shake",
        )}
      >
        {/* 격파하면 이 층(인물·이름·테두리)만 흐려진다. 도장은 밖에 있다. */}
        <span
          className={cn(
            "@container absolute inset-0 rounded-md border-2 border-accent bg-[radial-gradient(75%_130%_at_85%_40%,#e5383b66,transparent)] shadow-[0_10px_22px_-8px] shadow-accent/60",
            beaten && "opacity-40",
          )}
        >
          <Figure id={track.id} />
          <span className="absolute inset-y-0 left-2.5 flex flex-col items-start justify-center gap-1">
            <span className="[text-shadow:0_0_4px_var(--bg),0_0_8px_var(--bg)]">
              <Label className="text-accent-hover" />
              {name && (
                <span className="block text-[1.125rem] leading-tight font-bold">{name}</span>
              )}
            </span>
            {!beaten && <span className={cn(challengeButton, "px-5")}>{ko.chapter.challenge}</span>}
          </span>
        </span>
        {beaten && <StampMark slam={slam} className="w-[70%]" />}
      </Link>
      {opening && shut}
    </div>
  );
}

/** 블록 오른쪽에 선 인물. 위로만 넘치고(STAGE 목록 z-10 뒤), 아래는 블록 아래 테두리에서 끝난다. */
function Figure({ id }: { id: string }) {
  const src = bossIcons[id];
  if (!src) return <Icon id={id} className="absolute -top-4 right-3 size-12" />;
  return (
    <img
      src={src.replace(".svg", "-cutout.svg")}
      alt=""
      // 블록이 좁으면 줄인다: 이름 끝(약 6.5rem)과 외곽선(이미지 왼쪽에서 폭의 1/8) 사이 8px 이상.
      // clip-path: 붉은 그림자가 아래 테두리 밖으로 번지지 않게 한다.
      className="pointer-events-none absolute right-1 bottom-0 h-[min(122px,calc((100cqw-7.5rem)*1.19))] max-w-none drop-shadow-[-6px_0_10px_#e5383b80] [clip-path:inset(-50px_-50px_0_-50px)]"
    />
  );
}

/** 격파 도장. 가운데에 겹쳐 찍고, 처음 볼 때만 내려와 찍힌다. */
function StampMark({ slam, className }: { slam: boolean; className: string }) {
  return (
    <span className="pointer-events-none absolute inset-0 z-20 grid place-items-center">
      <span className={cn("relative -rotate-12", className)}>
        <RubberStamp className={cn("block w-full", slam && "stamp-slam")} />
        {/* 찍히는 순간 잠깐 퍼지는 잉크. */}
        {slam && (
          <RubberStamp
            aria-hidden
            className="stamp-bleed absolute inset-0 w-full opacity-0 blur-[3px]"
          />
        )}
      </span>
    </span>
  );
}

/** 고무 도장: 이중 테두리에 거친 잉크. */
function RubberStamp(props: { className?: string; "aria-hidden"?: boolean }) {
  const ink = useId();
  return (
    <svg viewBox="0 0 200 84" {...props}>
      <filter id={ink} x="-5%" y="-10%" width="110%" height="120%">
        <feTurbulence type="fractalNoise" baseFrequency="0.7" numOctaves="2" result="noise" />
        <feDisplacementMap in="SourceGraphic" in2="noise" scale="2.5" result="rough" />
        <feColorMatrix
          in="noise"
          values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  -5 0 0 0 4.3"
          result="holes"
        />
        <feComposite in="rough" in2="holes" operator="in" />
      </filter>
      <g filter={`url(#${ink})`} className="fill-success stroke-success">
        <rect x="3" y="3" width="194" height="78" rx="9" fill="none" strokeWidth="5" />
        <rect x="11" y="11" width="178" height="62" rx="4" fill="none" strokeWidth="2" />
        <g stroke="none" textAnchor="middle" fontWeight="900">
          <text x="103" y="56" fontSize="40" letterSpacing="6">
            {ko.chapter.clear}
          </text>
        </g>
      </g>
    </svg>
  );
}

/** 경로 끝의 보스 마름모와 그 아래 글자. */
export function BossNode(props: Props) {
  const { track, boss, status, completions, delay } = props;
  const opening = useDoorOpening(props);
  const name = ko.chapter.boss[track.id];
  const beaten = status === "solo" || status === "assisted";
  const slam = useFirstStamp(boss, completions);

  const body = (shut: boolean) => (
    <>
      <span className="relative z-1 mb-3 grid h-14 w-full place-items-center">
        <span
          className={cn(
            "absolute rotate-45 rounded-md border-2",
            shut
              ? "size-14 border-border bg-bg/60"
              : beaten
                ? "size-12 border-accent bg-panel"
                : "size-12 border-accent bg-panel shadow-[0_0_18px_0] shadow-accent/60",
          )}
        />
        {shut ? (
          <Door opening={opening} delay={delay} className="w-8 text-muted" />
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
        <span className="sr-only">{ko.track.status.locked}</span>
      ) : (
        <>
          {name && <span className="text-[1rem] font-bold">{name}</span>}
          {!beaten && <span className={cn("mt-1.5", challengeButton)}>{ko.chapter.challenge}</span>}
        </>
      )}
    </>
  );
  const box = "flex flex-col items-center px-1 py-2 text-center";
  const shut = (
    <div
      className={cn(box, "cursor-default select-none", opening && shutLayer)}
      style={opening ? revealDelay(delay) : undefined}
      aria-disabled={!opening || undefined}
      aria-hidden={opening || undefined}
      title={opening ? undefined : ko.track.placementNote}
    >
      {body(true)}
    </div>
  );
  if (status === "locked") return shut;

  return (
    <div className={stack}>
      <Link
        to={`/missions/${boss.id}`}
        style={opening ? revealDelay(delay) : undefined}
        className={cn(
          box,
          "group relative rounded-md transition-transform hover:-translate-y-[3px]",
          opening && "door-in",
          slam && "stamp-shake",
        )}
      >
        {beaten ? (
          <>
            <span className="flex w-full flex-col items-center opacity-40">{body(false)}</span>
            <StampMark slam={slam} className="w-full" />
          </>
        ) : (
          body(false)
        )}
      </Link>
      {opening && shut}
    </div>
  );
}

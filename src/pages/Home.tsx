import { DailyQuiz } from "@/components/DailyQuiz";
import { ko } from "@/i18n/ko";
import { voices } from "@/i18n/tones";
import { rank, useMissions } from "@/lib/missions";
import { useSettings } from "@/lib/settings";

const { steps } = ko.home;

/** 랜딩: Hood가 무엇이고, 무엇을 기르고, 어떤 명령을 쓸 수 있는지 한 문서로. */
export function Home() {
  const { data } = useMissions();
  const voice = voices[useSettings().data?.tone ?? "hoodman"];
  return (
    <div className="@container mx-auto grid w-full max-w-[68rem] gap-6 pb-2">
      <DailyQuiz />

      <div className="flex flex-wrap items-center gap-4">
        <img src="/hoodman-icon.svg" alt="HoodMan" className="size-20 shrink-0" />
        <div className="min-w-0 flex-1 basis-64 break-keep">
          <h1 className="text-[1.5rem] leading-snug font-semibold">{ko.home.tagline}</h1>
          <p className="mt-1 text-secondary">
            <span className="mr-2 text-[0.75rem] font-semibold text-danger">HoodMan</span>
            {/* 진행도를 읽기 전에는 비워 둔다(등급이 번쩍이지 않게). */}
            {data && voice.rank[rank(data)]}
          </p>
        </div>
      </div>

      <section aria-label={ko.home.steps.terminal.title}>
        <ol>
          {[
            steps.terminal,
            steps.logs,
            steps.network,
            steps.web,
            steps.sql,
            steps.crypto,
            steps.auth,
            steps.server,
            steps.foothold,
          ].map((step, i) => (
            <Step key={step.title} n={i + 1} {...step} />
          ))}
        </ol>
      </section>

      <p className="text-muted break-keep">{ko.home.safety}</p>
    </div>
  );
}

/** 홈 흐름의 번호 마디와 다음 칸으로 잇는 세로선. 부모는 `group relative pl-12`. */
export function StepMark({ n }: { n: number }) {
  return (
    <>
      <span
        aria-hidden
        className="absolute top-0 left-0 grid size-8 place-items-center rounded-full border-2 border-accent font-mono font-semibold"
      >
        {n}
      </span>
      <span
        aria-hidden
        className="absolute top-9 bottom-0 left-[0.9375rem] w-0.5 bg-border group-last:hidden"
      />
    </>
  );
}

/** 흐름의 한 칸: 번호 마디와 세로선, 얇은 테두리 안에 제목과 한 줄. */
function Step({ n, title, text }: { n: number; title: string; text: string }) {
  return (
    <li className="group relative pb-3 pl-12 last:pb-0">
      <StepMark n={n} />
      <div className="rounded-md border border-border px-4 py-2.5 break-keep">
        <h3 className="font-semibold">{title}</h3>
        <p className="text-secondary">{text}</p>
      </div>
    </li>
  );
}

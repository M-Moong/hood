import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ArrowLeft, ArrowRight, Check, FlaskConical } from "lucide-react";
import { Link, useParams } from "react-router";
import { Breadcrumb } from "@/components/Breadcrumb";
import { LessonSteps } from "@/components/LessonSteps";
import { Markdown } from "@/components/Markdown";
import { QueryState } from "@/components/QueryState";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { completeLesson, openLesson } from "@/lib/api";
import { useLabs } from "@/lib/labs";
import { courseLab, summarize, useLearning } from "@/lib/learning";
import { cn } from "@/lib/utils";

export function Lesson() {
  const { lessonId = "" } = useParams();
  // key: 레슨이 바뀌면 이전 레슨의 완료 처리 상태를 버린다.
  return <LessonView key={lessonId} lessonId={lessonId} />;
}

function LessonView({ lessonId }: { lessonId: string }) {
  const client = useQueryClient();
  const learning = useLearning();
  const labs = useLabs().data ?? [];
  const body = useQuery({
    queryKey: ["lesson", lessonId],
    queryFn: async () => {
      const text = await openLesson(lessonId);
      void client.invalidateQueries({ queryKey: ["learning"] });
      return text;
    },
  });
  const complete = useMutation({
    mutationFn: () => completeLesson(lessonId),
    onSuccess: () => client.invalidateQueries({ queryKey: ["learning"] }),
  });

  if (!learning.data) return <QueryState isError={learning.isError} retry={learning.refetch} />;

  const { lessons, done } = summarize(learning.data);
  const index = lessons.findIndex((l) => l.id === lessonId);
  const lesson = lessons[index];
  if (!lesson) return <p role="alert">{ko.lesson.notFound}</p>;
  const prev = lessons[index - 1]?.course === lesson.course ? lessons[index - 1] : undefined;
  const next = lessons[index + 1]?.course === lesson.course ? lessons[index + 1] : undefined;
  const lab = labs.find((l) => l.id === courseLab[lesson.course.id]);
  const courseLessons = lesson.course.lessons;
  const nth = courseLessons.findIndex((l) => l.id === lessonId) + 1;

  return (
    <div>
      <Breadcrumb
        items={[
          { label: ko.nav.learning, to: "/learning" },
          { label: lesson.course.title, to: `/learning/course/${lesson.course.id}` },
          { label: lesson.title },
        ]}
      />
      <div className="flex flex-col gap-6 lg:flex-row lg:gap-8">
        <nav
          aria-label={ko.lesson.tocLabel}
          className="hidden w-60 shrink-0 self-start rounded-md border border-border bg-panel p-2 lg:sticky lg:top-0 lg:block"
        >
          <h2 className="px-2 pt-1 pb-2 font-semibold">{lesson.course.title}</h2>
          <LessonSteps lessons={courseLessons} done={done} activeId={lessonId} compact />
        </nav>

        <article className="min-w-0 max-w-[70ch] flex-1">
          <p className="mb-1 text-muted">
            {ko.lesson.position(nth, courseLessons.length)} · {ko.common.minutes(lesson.minutes)}
          </p>
          <h1 className="mb-5 text-[1.5rem] leading-snug font-semibold">{lesson.title}</h1>
          {body.data === undefined ? (
            <QueryState isError={body.isError} retry={body.refetch} />
          ) : (
            <Markdown>{body.data}</Markdown>
          )}

          <div className="mt-10 grid gap-3 border-t border-border pt-6">
            {done.has(lessonId) ? (
              <p
                role="status"
                className="flex h-12 items-center justify-center gap-2 rounded-md border border-success/50 text-[0.9375rem] font-semibold text-success"
              >
                <Check className="size-5" aria-hidden />
                {ko.lesson.completed}
              </p>
            ) : (
              <Button
                className="h-12 text-[0.9375rem]"
                onClick={() => complete.mutate()}
                disabled={body.data === undefined || complete.isPending}
              >
                {ko.lesson.complete}
              </Button>
            )}
            {complete.isError && (
              <p role="alert" className="text-danger">
                {ko.lesson.completeError}
              </p>
            )}
            <div className="grid gap-3 sm:grid-cols-2">
              {prev ? (
                <NavCard
                  to={`/learning/${prev.id}`}
                  label={ko.lesson.prev}
                  title={prev.title}
                  icon="prev"
                />
              ) : (
                <span />
              )}
              {next && (
                <NavCard
                  to={`/learning/${next.id}`}
                  label={ko.lesson.next}
                  title={next.title}
                  icon="next"
                />
              )}
            </div>
            {!next && lab && (
              <div className="rounded-md border border-accent/50 bg-panel p-4">
                <p className="mb-3 text-secondary">{ko.lesson.lastLesson}</p>
                <Button asChild className="h-12 w-full text-[0.9375rem]">
                  <Link to={`/practice/${lab.id}`}>
                    <FlaskConical className="size-4" aria-hidden />
                    {ko.lesson.practiceLabel(lab.title)}
                  </Link>
                </Button>
              </div>
            )}
          </div>
        </article>
      </div>
    </div>
  );
}

function NavCard({
  to,
  label,
  title,
  icon,
}: {
  to: string;
  label: string;
  title: string;
  icon: "prev" | "next";
}) {
  const Icon = icon === "prev" ? ArrowLeft : ArrowRight;
  return (
    <Link
      to={to}
      className={cn(
        "flex min-h-14 items-center gap-3 rounded-md border border-border bg-panel px-4 py-2 hover:bg-raised",
        icon === "next" && "flex-row-reverse text-right sm:col-start-2",
      )}
    >
      <Icon className="size-4 shrink-0 text-muted" aria-hidden />
      <span className="min-w-0 flex-1">
        <span className="block text-muted">{label}</span>
        <span className="block truncate font-semibold">{title}</span>
      </span>
    </Link>
  );
}

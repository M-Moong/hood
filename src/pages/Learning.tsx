import { ArrowRight, Check, FlaskConical } from "lucide-react";
import { Link } from "react-router";
import { ProgressBar } from "@/components/ProgressBar";
import { QueryState } from "@/components/QueryState";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import type { Course, LabSummary } from "@/lib/api";
import { useLabs } from "@/lib/labs";
import { courseLab, summarize, useLearning } from "@/lib/learning";
import { cn } from "@/lib/utils";

export function Learning() {
  const { data, isError, refetch } = useLearning();
  const labs = useLabs().data ?? [];

  if (!data)
    return (
      <section>
        <h1 className="mb-4 text-[1rem] font-semibold">{ko.nav.learning}</h1>
        <QueryState isError={isError} retry={refetch} />
      </section>
    );

  const { done, next } = summarize(data);
  return (
    <section className="max-w-4xl">
      <h1 className="mb-1 text-[1.25rem] font-semibold">{ko.nav.learning}</h1>
      <p className="mb-4 text-secondary">{ko.learning.intro}</p>

      <div className="mb-5 flex flex-wrap items-center gap-3 rounded-md border border-accent/50 bg-panel p-4">
        <div className="min-w-0 flex-1">
          <p className="text-muted">{ko.learning.nextTask}</p>
          <p className="font-semibold">{next ? next.title : ko.learning.allDone}</p>
          {next && <p className="text-secondary">{next.course.title}</p>}
        </div>
        {next && (
          <Button asChild className="h-10 px-5 text-[0.875rem]">
            <Link to={`/learning/${next.id}`}>
              {done.size ? ko.learning.resume : ko.learning.start}
              <ArrowRight className="size-4" aria-hidden />
            </Link>
          </Button>
        )}
      </div>

      <ol className="grid gap-4 lg:grid-cols-2">
        {data.courses.map((course, i) => (
          <li key={course.id} className="flex">
            <CourseCard
              course={course}
              no={i + 1}
              done={done}
              current={next?.course.id === course.id}
              lab={labs.find((l) => l.id === courseLab[course.id])}
            />
          </li>
        ))}
      </ol>
    </section>
  );
}

function CourseCard({
  course,
  no,
  done,
  current,
  lab,
}: {
  course: Course;
  no: number;
  done: Set<string>;
  current: boolean;
  lab?: LabSummary;
}) {
  const doneCount = course.lessons.filter((l) => done.has(l.id)).length;
  const total = course.lessons.length;
  const minutes = course.lessons.reduce((sum, l) => sum + l.minutes, 0);
  const nextLesson = course.lessons.find((l) => !done.has(l.id));
  const state =
    doneCount === total ? ko.learning.review : doneCount ? ko.learning.resume : ko.learning.start;
  const target = `/learning/${(nextLesson ?? course.lessons[0])?.id}`;

  return (
    <article
      className={cn(
        "flex w-full flex-col gap-3 rounded-md border bg-panel p-4",
        current ? "border-accent" : "border-border",
      )}
    >
      <div className="flex items-center gap-2 text-muted">
        <span className="font-semibold text-secondary">{ko.learning.courseNo(no)}</span>
        {current && (
          <span className="rounded-full bg-accent-solid px-2 text-[0.75rem] font-medium text-white">
            {ko.learning.inProgress}
          </span>
        )}
        <span className="flex-1" />
        <span>
          {ko.learning.lessonCount(total)} · {ko.common.minutes(minutes)}
        </span>
      </div>
      <div>
        <h2 className="text-[1rem] font-semibold">
          <Link to={`/learning/course/${course.id}`} className="rounded-sm hover:underline">
            {course.title}
          </Link>
        </h2>
        <p className="mt-1 line-clamp-2 text-secondary">{course.description}</p>
      </div>
      <div>
        <p className="mb-1 flex justify-between text-muted">
          <span>{ko.common.count(doneCount, total)}</span>
          <span>{ko.learning.progress(doneCount, total)}</span>
        </p>
        <ProgressBar value={doneCount} max={total} label={course.title} />
      </div>
      <p className="flex items-center gap-1.5 text-muted">
        <FlaskConical className="size-3.5 shrink-0" aria-hidden />
        {lab ? (
          <>
            <span>{ko.learning.linkedLab}:</span>
            <Link to={`/practice/${lab.id}`} className="truncate text-secondary hover:underline">
              {lab.title}
            </Link>
            {lab.completed && (
              <span className="flex shrink-0 items-center gap-1 text-success">
                <Check className="size-3.5" aria-hidden />
                {ko.learning.labDone}
              </span>
            )}
          </>
        ) : (
          <span>{ko.learning.noLab}</span>
        )}
      </p>
      <div className="mt-auto flex gap-2 pt-1">
        <Button
          asChild
          variant={current ? "default" : "ghost"}
          className="h-9 flex-1 border border-border"
        >
          <Link to={target}>{state}</Link>
        </Button>
        <Button asChild variant="ghost" className="h-9 border border-border">
          <Link to={`/learning/course/${course.id}`}>{ko.learning.stepsView}</Link>
        </Button>
      </div>
    </article>
  );
}

import { FlaskConical } from "lucide-react";
import { Link, useParams } from "react-router";
import { Breadcrumb } from "@/components/Breadcrumb";
import { LessonSteps } from "@/components/LessonSteps";
import { ProgressBar } from "@/components/ProgressBar";
import { QueryState } from "@/components/QueryState";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { useLabs } from "@/lib/labs";
import { courseLab, summarize, useLearning } from "@/lib/learning";

export function Course() {
  const { courseId = "" } = useParams();
  const learning = useLearning();
  const labs = useLabs().data ?? [];
  if (!learning.data) return <QueryState isError={learning.isError} retry={learning.refetch} />;

  const course = learning.data.courses.find((c) => c.id === courseId);
  if (!course) return <p role="alert">{ko.learning.courseNotFound}</p>;
  const { done } = summarize(learning.data);
  const doneCount = course.lessons.filter((l) => done.has(l.id)).length;
  const next = course.lessons.find((l) => !done.has(l.id));
  const minutes = course.lessons.reduce((sum, l) => sum + l.minutes, 0);
  const lab = labs.find((l) => l.id === courseLab[course.id]);

  return (
    <section className="max-w-3xl">
      <Breadcrumb items={[{ label: ko.nav.learning, to: "/learning" }, { label: course.title }]} />
      <h1 className="mb-1 text-[1.25rem] font-semibold">{course.title}</h1>
      <p className="mb-3 text-secondary">{course.description}</p>
      <p className="mb-1 text-muted">
        {ko.learning.lessonCount(course.lessons.length)} · {ko.common.minutes(minutes)} ·{" "}
        {ko.common.count(doneCount, course.lessons.length)}
      </p>
      <div className="mb-5 max-w-sm">
        <ProgressBar value={doneCount} max={course.lessons.length} label={course.title} />
      </div>

      <div className="rounded-md border border-border bg-panel p-2">
        <LessonSteps lessons={course.lessons} done={done} nextId={next?.id} />
      </div>

      {lab && (
        <div className="mt-5 flex flex-wrap items-center gap-3 rounded-md border border-border bg-panel p-4">
          <FlaskConical className="size-4 text-muted" aria-hidden />
          <div className="min-w-0 flex-1">
            <p className="text-muted">{ko.learning.linkedLab}</p>
            <p className="font-semibold">{lab.title}</p>
          </div>
          <Button asChild variant="ghost" className="h-9 border border-border">
            <Link to={`/practice/${lab.id}`}>{ko.learning.goPractice}</Link>
          </Button>
        </div>
      )}
    </section>
  );
}

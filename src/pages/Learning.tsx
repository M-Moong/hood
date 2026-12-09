import { Check } from "lucide-react";
import { Link } from "react-router";
import { ProgressBar } from "@/components/ProgressBar";
import { QueryState } from "@/components/QueryState";
import { ko } from "@/i18n/ko";
import { summarize, useLearning } from "@/lib/learning";

export function Learning() {
  const { data, isError, refetch } = useLearning();

  return (
    <section className="max-w-2xl">
      <h1 className="mb-4 text-[1rem] font-semibold">{ko.nav.learning}</h1>
      {!data && <QueryState isError={isError} retry={refetch} />}
      {data?.courses.map((course) => {
        const { done, doneCount } = summarize({ ...data, courses: [course] });
        return (
          <article key={course.id} className="mb-3 rounded-md border border-border bg-panel p-4">
            <h2 className="font-semibold">{course.title}</h2>
            <p className="mb-2 text-secondary">{course.description}</p>
            <p className="mb-1 text-muted">{ko.common.count(doneCount, course.lessons.length)}</p>
            <ProgressBar value={doneCount} max={course.lessons.length} label={course.title} />
            <ol className="mt-2">
              {course.lessons.map((lesson, i) => (
                <li key={lesson.id}>
                  <Link
                    to={`/learning/${lesson.id}`}
                    className="flex items-center gap-2 rounded-md px-2 py-1.5 hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                  >
                    <span className="w-5 text-muted">{i + 1}</span>
                    <span className="flex-1">{lesson.title}</span>
                    {done.has(lesson.id) && (
                      <span className="flex items-center gap-1 text-success">
                        <Check className="size-3.5" aria-hidden />
                        {ko.lesson.done}
                      </span>
                    )}
                    <span className="text-muted">{ko.common.minutes(lesson.minutes)}</span>
                  </Link>
                </li>
              ))}
            </ol>
          </article>
        );
      })}
    </section>
  );
}

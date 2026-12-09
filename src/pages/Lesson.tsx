import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Check } from "lucide-react";
import { Link, useParams } from "react-router";
import { Markdown } from "@/components/Markdown";
import { QueryState } from "@/components/QueryState";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import { completeLesson, openLesson } from "@/lib/api";
import { summarize, useLearning } from "@/lib/learning";
import { cn } from "@/lib/utils";

export function Lesson() {
  const { lessonId = "" } = useParams();
  // key: 레슨이 바뀌면 이전 레슨의 완료 처리 상태를 버린다.
  return <LessonView key={lessonId} lessonId={lessonId} />;
}

function LessonView({ lessonId }: { lessonId: string }) {
  const client = useQueryClient();
  const learning = useLearning();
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
  const prev = lessons[index - 1];
  const next = lessons[index + 1];

  return (
    <div className="flex gap-6">
      <nav aria-label={ko.lesson.tocLabel} className="w-52 shrink-0">
        <Link to="/learning" className="mb-2 block text-muted hover:text-primary">
          {ko.lesson.backToList}
        </Link>
        <h2 className="mb-1 font-semibold">{lesson.course.title}</h2>
        <ol>
          {lesson.course.lessons.map((l) => (
            <li key={l.id}>
              <Link
                to={`/learning/${l.id}`}
                aria-current={l.id === lessonId ? "page" : undefined}
                className={cn(
                  "flex items-center gap-2 rounded-md px-2 py-1 text-secondary hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent",
                  l.id === lessonId && "bg-raised text-primary",
                )}
              >
                <span className="flex-1">{l.title}</span>
                {done.has(l.id) && (
                  <Check className="size-3.5 text-success" aria-label={ko.lesson.done} />
                )}
              </Link>
            </li>
          ))}
        </ol>
      </nav>

      <article className="max-w-2xl min-w-0 flex-1">
        <h1 className="mb-1 text-[1.25rem] font-semibold">{lesson.title}</h1>
        <p className="mb-4 text-muted">{ko.common.minutes(lesson.minutes)}</p>
        {body.data === undefined ? (
          <QueryState isError={body.isError} retry={body.refetch} />
        ) : (
          <Markdown>{body.data}</Markdown>
        )}

        <div className="mt-6 flex flex-wrap items-center gap-2 border-t border-border pt-4">
          {done.has(lessonId) ? (
            <p role="status" className="flex items-center gap-1 text-success">
              <Check className="size-4" aria-hidden />
              {ko.lesson.completed}
            </p>
          ) : (
            <Button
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
          <span className="flex-1" />
          {prev && (
            <Button asChild variant="ghost">
              <Link to={`/learning/${prev.id}`}>{ko.lesson.prev}</Link>
            </Button>
          )}
          {next && (
            <Button asChild variant="ghost">
              <Link to={`/learning/${next.id}`}>{ko.lesson.next}</Link>
            </Button>
          )}
        </div>
      </article>
    </div>
  );
}

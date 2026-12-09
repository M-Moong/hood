import { useQuery } from "@tanstack/react-query";
import { getLearning, type Learning } from "./api";

export const useLearning = () => useQuery({ queryKey: ["learning"], queryFn: getLearning });

/** 과정 순서대로 편 레슨 목록과 완료 집합. 콘텐츠에서 사라진 레슨의 기록은 진행률에 넣지 않는다. */
export function summarize({ courses, completions }: Learning) {
  const lessons = courses.flatMap((course) => course.lessons.map((l) => ({ ...l, course })));
  const done = new Set(completions.map((c) => c.lessonId));
  const doneCount = lessons.filter((l) => done.has(l.id)).length;
  return {
    lessons,
    done,
    doneCount,
    percent: lessons.length ? Math.round((doneCount / lessons.length) * 100) : 0,
    next: lessons.find((l) => !done.has(l.id)),
  };
}

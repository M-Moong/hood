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

/** 과정과 이어지는 실습(없으면 키 없음). 콘텐츠 정의에 연결 필드가 생기면 그쪽으로 옮긴다. */
export const courseLab: Record<string, string> = {
  "linux-terminal": "terminal-basics",
  "log-reading": "auth-log-hunt",
  "sql-injection": "mock-login-sqli",
};

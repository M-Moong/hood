import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";

/** 렌더·화면 불러오기 오류가 나면 라우터의 영어 기본 화면 대신 보여 준다. */
export function RouteError() {
  return (
    <div role="alert" className="grid h-full place-content-center justify-items-center gap-3 p-6">
      <p className="text-danger">{ko.routeError.title}</p>
      {/* 처음 화면부터 새로 불러와 오류 상태를 모두 버린다. */}
      <Button onClick={() => window.location.assign("/")}>{ko.routeError.reload}</Button>
    </div>
  );
}

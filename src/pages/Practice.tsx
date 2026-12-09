import { useQuery } from "@tanstack/react-query";
import { Check } from "lucide-react";
import { Link } from "react-router";
import { QueryState } from "@/components/QueryState";
import { ko } from "@/i18n/ko";
import { listLabs } from "@/lib/api";

export function Practice() {
  const { data, isError, refetch } = useQuery({ queryKey: ["labs"], queryFn: listLabs });

  return (
    <section className="max-w-2xl">
      <h1 className="mb-1 text-[1rem] font-semibold">{ko.nav.practice}</h1>
      <p className="mb-1 text-secondary">{ko.practice.listIntro}</p>
      <p className="mb-4 text-muted">{ko.practice.safety}</p>
      {!data && <QueryState isError={isError} retry={refetch} />}
      <ul>
        {data?.map((lab) => (
          <li key={lab.id} className="mb-3">
            <Link
              to={`/practice/${lab.id}`}
              className="block rounded-md border border-border bg-panel p-4 hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
            >
              <div className="flex items-center gap-2">
                <h2 className="flex-1 font-semibold">{lab.title}</h2>
                {lab.completed && (
                  <span className="flex items-center gap-1 text-success">
                    <Check className="size-3.5" aria-hidden />
                    {ko.practice.completed}
                  </span>
                )}
              </div>
              <p className="mt-1 text-secondary">{lab.summary}</p>
              <p className="mt-1 text-muted">
                {ko.common.minutes(lab.minutes)} · {ko.practice.goalsCount(lab.goals)}
              </p>
            </Link>
          </li>
        ))}
      </ul>
    </section>
  );
}

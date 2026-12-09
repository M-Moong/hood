import { ko } from "@/i18n/ko";

export function EmptyPage({ title }: { title: string }) {
  return (
    <section>
      <h1 className="mb-4 text-[1rem] font-semibold">{title}</h1>
      <div className="rounded-md border border-dashed border-border p-8 text-center">
        <p className="text-primary">{ko.empty.title}</p>
        <p className="mt-1 text-muted">{ko.empty.body}</p>
      </div>
    </section>
  );
}

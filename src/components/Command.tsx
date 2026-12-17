import { cn } from "@/lib/utils";

export const mono = "font-mono text-[0.8125rem] break-all whitespace-pre-wrap";

export function Command({ children }: { children: string }) {
  return (
    <code className={cn(mono, "block text-primary")}>
      <span aria-hidden className="text-success select-none">
        ${" "}
      </span>
      {children}
    </code>
  );
}

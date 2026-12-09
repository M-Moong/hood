import { Lock } from "lucide-react";
import { useState, type FormEvent } from "react";
import { Button } from "@/components/ui/button";
import { ko } from "@/i18n/ko";
import {
  labWeb,
  type WebAction,
  type WebExchange,
  type WebReply,
  type WebStarted,
} from "@/lib/api";

interface Props {
  session: string;
  web: WebStarted;
  /** 서버 응답마다(목표 달성 표시용). */
  onReply: (reply: WebReply) => void;
  /** 세션이 끊겨 요청을 처리하지 못했다. */
  onLost: () => void;
}

const field =
  "w-full rounded-md border border-control bg-bg px-2 py-1.5 text-primary focus-visible:outline-2 focus-visible:outline-accent";
const pre =
  "overflow-x-auto whitespace-pre-wrap break-all rounded-md border border-border bg-bg p-2 font-mono text-[0.75rem] text-secondary";

/** 가짜 웹 로그인 실습 화면. 모든 요청은 앱 안의 Rust 시뮬레이터로만 간다(실제 네트워크 없음). */
export function LoginBrowser({ session, web, onReply, onLost }: Props) {
  const t = ko.practice.web;
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [safe, setSafe] = useState(false);
  const [exchange, setExchange] = useState<WebExchange | null>(null);
  const [log, setLog] = useState<string[]>([]);
  const [logOpen, setLogOpen] = useState(false);
  const [busy, setBusy] = useState(false);

  const send = async (action: WebAction) => {
    setBusy(true);
    try {
      const r = await labWeb(session, action);
      setSafe(r.safe);
      setLog(r.log);
      if (r.exchange) setExchange(r.exchange);
      onReply(r);
    } catch {
      onLost();
    } finally {
      setBusy(false);
    }
  };

  const submit = (e: FormEvent) => {
    e.preventDefault();
    void send({ type: "login", username, password });
  };
  const toggleLog = () => {
    // 열 때 서버에 알려 "로그를 읽었다"를 기록한다.
    if (!logOpen) void send({ type: "view_log" });
    setLogOpen(!logOpen);
  };

  return (
    <div className="space-y-3">
      <div className="overflow-hidden rounded-md border border-border bg-panel">
        <div className="flex items-center gap-2 border-b border-border bg-raised px-3 py-1.5">
          <Lock className="size-3.5 shrink-0 text-muted" aria-hidden />
          {/* 주소창은 표시만 한다. 입력 칸이 아니다. */}
          <p className="font-mono text-secondary" data-testid="address-bar">
            <span className="sr-only">{t.address}: </span>
            {web.address}
          </p>
        </div>
        <div className="grid gap-4 p-4 sm:grid-cols-2">
          <form onSubmit={submit} className="space-y-3" autoComplete="off">
            <div>
              <label htmlFor="sqli-user" className="mb-1 block text-secondary">
                {t.username}
              </label>
              <input
                id="sqli-user"
                className={field}
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                maxLength={100}
                spellCheck={false}
                autoCapitalize="off"
                autoCorrect="off"
              />
            </div>
            <div>
              <label htmlFor="sqli-pass" className="mb-1 block text-secondary">
                {t.password}
              </label>
              <input
                id="sqli-pass"
                className={field}
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                maxLength={100}
                spellCheck={false}
                autoCapitalize="off"
                autoCorrect="off"
                aria-describedby="sqli-pass-note"
              />
              <p id="sqli-pass-note" className="mt-1 text-muted">
                {t.passwordNote}
              </p>
            </div>
            <Button type="submit" disabled={busy}>
              {t.login}
            </Button>
          </form>
          <div>
            <h3 className="mb-1 text-secondary">{t.result}</h3>
            <div
              role="status"
              aria-label={t.result}
              className="rounded-md border border-border p-3"
            >
              {exchange ? (
                <p className={exchange.ok ? "text-success" : "text-danger"}>{exchange.page}</p>
              ) : (
                <p className="text-muted">{t.noResult}</p>
              )}
            </div>
          </div>
        </div>
      </div>

      <section aria-label={t.exchange}>
        <h3 className="mb-1 font-semibold">{t.exchange}</h3>
        <div className="grid gap-2 sm:grid-cols-2">
          <div>
            <h4 className="mb-1 text-muted">{t.request}</h4>
            <pre className={pre} tabIndex={0} aria-label={t.request}>
              {exchange?.request ?? "—"}
            </pre>
          </div>
          <div>
            <h4 className="mb-1 text-muted">{t.response}</h4>
            <pre className={pre} tabIndex={0} aria-label={t.response}>
              {exchange?.response ?? "—"}
            </pre>
          </div>
        </div>
      </section>

      <section aria-label={t.log}>
        <h3 className="mb-1 font-semibold">{t.log}</h3>
        <Button variant="ghost" aria-expanded={logOpen} onClick={toggleLog} disabled={busy}>
          {logOpen ? t.logClose : t.logOpen}
        </Button>
        {logOpen &&
          (log.length ? (
            <div className="mt-1 space-y-1" aria-live="polite">
              {log.map((entry) => (
                <pre key={entry} className={pre}>
                  {entry}
                </pre>
              ))}
            </div>
          ) : (
            <p className="mt-1 text-muted">{t.logEmpty}</p>
          ))}
      </section>

      <section aria-label={t.code}>
        <h3 className="mb-1 font-semibold">{t.code}</h3>
        <div role="group" aria-label={t.code} className="mb-1 flex gap-2">
          <Button
            variant={safe ? "ghost" : "default"}
            aria-pressed={!safe}
            disabled={busy}
            onClick={() => void send({ type: "mode", safe: false })}
          >
            {t.vulnerable}
          </Button>
          <Button
            variant={safe ? "default" : "ghost"}
            aria-pressed={safe}
            disabled={busy}
            onClick={() => void send({ type: "mode", safe: true })}
          >
            {t.safe}
          </Button>
        </div>
        <p className="mb-1 text-muted">{t.modeNow(safe)}</p>
        <pre className={pre} tabIndex={0} aria-label={safe ? t.safe : t.vulnerable}>
          {safe ? web.safeCode : web.vulnerableCode}
        </pre>
      </section>
    </div>
  );
}

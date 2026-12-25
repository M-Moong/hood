/* global __DATA__ */
// `pnpm ui` 전용 흉내 Tauri 백엔드. src/lib/api.ts의 명령이 바뀌면 같이 고친다.
(() => {
  const D = __DATA__;
  const all = D.tracks.flatMap((t) => t.missions);
  const get = (k, d) => localStorage.getItem(k) ?? d;
  let st = {};
  const completions = () => {
    const s = get("scn", "mid");
    const a = D.tracks[0].missions;
    const n = { new: 0, half: 3, mid: 7 }[s];
    const t = (id, boss) =>
      D.tracks.find((x) => x.id === id).missions.filter((m) => boss || !m.placement);
    const done = [...a, ...t("logs", true)];
    const l =
      {
        net: [...done, ...t("network")],
        web: [...done, ...t("network", true), ...t("web")],
        sql: [...done, ...t("network", true), ...t("web", true), ...t("sqli")],
      }[s] ??
      (s === "all"
        ? [...done, ...t("network", true), ...t("web", true), ...t("sqli", true)]
        : a.slice(0, n));
    return l.map((m, i) => ({
      missionId: m.id,
      at: Date.now() - 864e5 * (9 - i),
      assisted: i % 3 === 2,
    }));
  };
  const say = (line) => D.tones[line.trimEnd()]?.[get("tone", "hoodman")] ?? line;
  const prompt = "rookie@hoodlab:~$ ";
  const start = (id) => {
    const m = all.find((x) => x.id === id);
    st = { m, done: m.goals.map(() => false), h: {}, cmds: [], sections: [] };
    return {
      session: "s1",
      missionId: id,
      briefing: m.placement ? say(m.briefing) : m.briefing,
      goals: m.goals.map((g) => ({ id: g.id, text: g.text })),
      done: [...st.done],
      prompt,
      nudge: say(m.nudge ?? ""),
      placement: m.placement,
      resumed: get("resumed") === "1",
      log: [],
      hints: [],
      missing: false,
    };
  };
  const result = () => ({
    assisted: Object.keys(st.h).length > 0,
    secs: 214,
    sections: st.sections,
    line: say(st.m.success.line),
    explain: st.m.success.explain,
    saveFailed: false,
  });
  const H = {
    app_info: () => ({ name: "Hood", version: "0.0.0-ui" }),
    get_settings: () => ({
      zoom: +get("zoom", 100),
      progressView: get("view", "cards"),
      tone: get("tone", "hoodman"),
    }),
    set_settings: (a) => {
      localStorage.setItem("zoom", a.settings.zoom);
      localStorage.setItem("view", a.settings.progressView);
      localStorage.setItem("tone", a.settings.tone);
    },
    export_progress: () => "{}",
    import_progress: () => null,
    reset_all: () => localStorage.setItem("scn", "new"),
    log_dir: () => "/Users/rookie/Library/Logs/app.hood.desktop",
    startup_notice: () => null,
    check_update: () => get("upd", null),
    install_update: () => null,
    mark_intro_seen: () => localStorage.setItem("intro", "1"),
    get_missions: () => ({
      tracks: D.tracks.map((t) => ({
        id: t.id,
        title: t.title,
        description: t.description,
        missions: t.missions.map(({ id, title, minutes, placement, cards }) => ({
          id,
          title,
          minutes,
          placement,
          cards,
        })),
      })),
      completions: completions(),
      introSeen: get("intro") !== "0",
    }),
    start_mission: (a) => start(a.missionId),
    reset_mission: () => start(st.m.id),
    stop_mission: () => null,
    mission_complete: () => ({ insert: "", options: [] }),
    mission_input: (a) => {
      const l = a.line.trim();
      if (l) st.cmds.push(l);
      const i = st.done.indexOf(false);
      const ok = l === "ok" && i >= 0;
      if (ok) {
        st.done[i] = true;
        const answer = st.m.goals[i].hint?.answer ?? [];
        st.sections.push({ goals: [i], commands: st.cmds.splice(0), answer });
      }
      const mis = (st.m.mistakes ?? []).find((x) => x.command === l.split(" ")[0]);
      return {
        output: l === "ok" || !l ? "" : l.split(" ")[0] + ": command not found\n",
        clear: l === "clear",
        prompt,
        done: st.m.placement ? st.done.map(() => false) : [...st.done],
        failed: !ok && !!l,
        mistake: mis ? say(mis.line) : null,
        missing: false,
        result: !st.m.placement && st.done.every(Boolean) ? result() : null,
        gameOver: false,
        reason: null,
      };
    },
    mission_hint: () => {
      const i = st.done.indexOf(false);
      const g = st.m.goals[i];
      if (!g?.hint) return null;
      const n = (st.h[i] = Math.min(3, (st.h[i] ?? 0) + 1));
      return {
        goal: i,
        level: n,
        text: [g.hint.direction, g.hint.command, g.hint.answer.join("\n")][n - 1],
      };
    },
    check_mission: () =>
      st.done.every(Boolean)
        ? { type: "cleared", result: result() }
        : {
            type: "failed",
            line: say(D.fail[0]),
            met: st.done.filter(Boolean).length,
            restarted: start(st.m.id),
          },
  };
  window.__TAURI_INTERNALS__ = {
    invoke: async (c, a) => {
      if (!H[c]) console.warn("mock 없음:", c);
      return H[c]?.(a ?? {}) ?? null;
    },
    transformCallback: () => 0,
    metadata: { currentWindow: { label: "main" }, currentWebview: { label: "main" } },
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
})();

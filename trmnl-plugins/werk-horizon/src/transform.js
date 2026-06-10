// Werk Horizon transform.
//
// Shapes the polled GET /api/views/horizon response into the merge
// variables full.liquid expects. Ported from the Zo trmnl-poster's
// shapeHorizon() so the migration is behaviour-identical.
//
// Contract: define run(input); the polled JSON arrives on stdin, the
// return value feeds Liquid. Helpers inlined — ships as one file.

function truncate(s, n) {
  if (!s) return "";
  if (s.length <= n) return s;
  const cut = s.slice(0, n - 1);
  const sp = cut.lastIndexOf(" ");
  return ((sp > n / 2 ? cut.slice(0, sp) : cut).trimEnd()) + "…";
}

function clampUrgency(u) {
  if (u == null) return null;
  return Math.min(100, Math.max(0, Math.round(u * 100)));
}

function freshnessOf(snapshot) {
  const gen = Date.parse(snapshot.generated_at);
  const staleMinutes = Number.isFinite(gen)
    ? Math.max(0, Math.floor((Date.now() - gen) / 60000))
    : 0;
  return { stale_minutes: staleMinutes, is_stale: staleMinutes > 6 };
}

function formatAsOf(f) {
  if (!f.is_stale) return "fresh";
  if (f.stale_minutes < 60) return `stale ${f.stale_minutes}m`;
  if (f.stale_minutes < 1440) return `stale ${Math.floor(f.stale_minutes / 60)}h`;
  return `stale ${Math.floor(f.stale_minutes / 1440)}d`;
}

function run(input) {
  const snapshot = input && input.view ? input : (input && input.data) || input;
  const f = freshnessOf(snapshot);
  const ws = (snapshot.workspace && snapshot.workspace.name) || "werk";

  const items = (snapshot.items || []).slice(0, 5).map((it) => {
    const pct = clampUrgency(it.urgency);
    return {
      code: it.short_code != null ? `#${it.short_code}` : "",
      desired: truncate(it.desired, 70),
      deadline_bracket: it.horizon ? `[${it.horizon}]` : "",
      urgency_pct: pct,
      urgency_str: pct == null ? "—" : `${pct}%`,
      overdue: !!it.overdue,
      empty: false,
    };
  });
  // Fixed five slots — pad with empties so the layout never reflows.
  while (items.length < 5) {
    items.push({ code: "", desired: "", deadline_bracket: "", urgency_pct: 0, urgency_str: "", overdue: false, empty: true });
  }

  return {
    is_empty: items.every((i) => i.empty),
    items,
    workspace: ws,
    as_of: formatAsOf(f),
    stale: f.is_stale,
    count: items.filter((i) => !i.empty).length,
  };
}

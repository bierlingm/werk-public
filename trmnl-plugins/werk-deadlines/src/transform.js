// Werk Deadlines transform.
//
// Shapes the polled GET /api/views/deadlines response into the merge
// variables full.liquid expects. Ported from the Zo trmnl-poster's
// shapeDeadlines() so the migration is behaviour-identical.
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

function daysUntilLabel(d) {
  if (d < 0) return `${Math.abs(d)}d overdue`;
  if (d === 0) return "today";
  if (d === 1) return "tomorrow";
  if (d < 7) return `in ${d}d`;
  if (d < 30) return `in ${Math.ceil(d / 7)}w`;
  return `in ${Math.ceil(d / 30)}mo`;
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

  const items = (snapshot.items || []).slice(0, 10).map((it) => {
    const pct = clampUrgency(it.urgency);
    return {
      code: it.short_code != null ? `#${it.short_code}` : "",
      desired: truncate(it.desired, 76),
      deadline_bracket: it.horizon ? `[${it.horizon}]` : "",
      when: daysUntilLabel(it.days_until),
      days_until: it.days_until,
      urgency_pct: pct,
      urgency_str: pct == null ? "—" : `${pct}%`,
      overdue: !!it.overdue,
    };
  });

  return {
    is_empty: items.length === 0,
    empty_reason: "No deadlines in the next two weeks.",
    items,
    workspace: ws,
    as_of: formatAsOf(f),
    stale: f.is_stale,
    count: items.length,
  };
}

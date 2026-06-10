// Werk Epoch transform.
//
// Shapes the polled GET /api/views/epoch response into the merge
// variables full.liquid expects. Ported from the Zo trmnl-poster's
// shapeEpoch() so the migration is behaviour-identical.
//
// Contract: define run(input); the polled JSON arrives on stdin, the
// return value feeds Liquid. Helpers inlined — ships as one file.

function relTime(ts) {
  const ms = Date.now() - new Date(ts).getTime();
  if (ms < 60000) return "just now";
  const m = Math.floor(ms / 60000);
  if (m < 60) return `${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h ago`;
  const d = Math.floor(h / 24);
  if (d < 7) return `${d}d ago`;
  if (d < 30) return `${Math.floor(d / 7)}w ago`;
  return `${Math.floor(d / 30)}mo ago`;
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

  const items = (snapshot.items || []).slice(0, 14).map((it) => ({
    code: it.tension_short_code != null ? `#${it.tension_short_code}` : "—",
    summary: it.summary,
    when: relTime(it.ts),
  }));

  return {
    is_empty: items.length === 0,
    empty_reason: "No movement in the last 24 hours.",
    items,
    workspace: ws,
    as_of: formatAsOf(f),
    stale: f.is_stale,
    count: items.length,
  };
}

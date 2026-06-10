// Werk Tree transform.
//
// Shapes the polled GET /api/views/tree response into the merge
// variables full.liquid expects. Ported from the Zo trmnl-poster's
// shapeTree() so the migration is behaviour-identical.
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

  // Cap at 10 nodes — the device can't legibly show more depth-2 forest
  // than that, and it kept the old webhook payload under TRMNL's 2KB cap.
  const items = (snapshot.items || []).slice(0, 10).map((it) => {
    const tot = it.descendants_total || 0;
    const res = it.descendants_resolved || 0;
    return {
      code: it.short_code != null ? `#${it.short_code}` : "",
      desired: truncate(it.desired, it.depth === 0 ? 70 : 60),
      depth: it.depth,
      closure_bracket: tot > 0 ? `[${res}/${tot}]` : "",
      is_root: it.depth === 0,
    };
  });
  const totals = snapshot.totals || { active: 0, resolved: 0, released: 0 };

  return {
    is_empty: items.length === 0,
    empty_reason: "Forest is empty.",
    items,
    totals_str: `${totals.active} active · ${totals.resolved} resolved`,
    workspace: ws,
    as_of: formatAsOf(f),
    stale: f.is_stale,
  };
}

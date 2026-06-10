// DIAGNOSTIC TRANSFORM — temporary. Restored from /tmp/transform-focus.js.bak
// once we know what TRMNL's hosted poller actually delivers as `input`.
//
// Surfaces input shape via the empty-state `empty_reason` slot, which the
// existing full.liquid renders prominently. No data dependency on a real
// werk response, so it always renders even if the poll returns nothing.

function summarize(x) {
  if (x === null || x === undefined) return String(x);
  const t = typeof x;
  if (t !== "object") return `${t}:${String(x).slice(0, 40)}`;
  const keys = Object.keys(x);
  return `obj keys=[${keys.slice(0, 8).join(",")}]`;
}

function run(input) {
  let snippet;
  try { snippet = JSON.stringify(input).slice(0, 220); }
  catch (e) { snippet = `unserializable: ${e && e.message}`; }

  const tag = `IN: ${summarize(input)} | ${snippet}`;

  return {
    is_empty: true,
    empty_reason: tag,
    code: "DIAG",
    desired: "", reality: "", parent_label: "",
    deadline: "", overdue: false,
    urgency_pct: null, urgency_label: "",
    status: "diagnostic", age: "",
    workspace: "DIAG",
    as_of: new Date().toISOString().slice(11, 19) + "Z",
    stale: false,
  };
}

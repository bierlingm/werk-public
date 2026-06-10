# trmnl-plugins

Five [TRMNL](https://trmnl.com) private plugins that display werk views on an
e-ink device: **focus**, **horizon**, **deadlines**, **epoch**, **tree**.

Each is a self-contained [`trmnlp`](https://github.com/usetrmnl/trmnlp) project —
a Liquid template, a transform, and polling config — versioned here so the
whole plugin (not just the markup) lives in the repo and deploys via
`trmnlp push`.

## How it works

```
werk serve (Mac)                TRMNL cloud                  device
─────────────────               ───────────                  ──────
/api/views/<view>   ◄── poll ──  polling + transform.js  ──►  full.liquid
  werk-native JSON   CF Access   shapes JSON → merge vars     renders
```

Each plugin polls `https://werk.moritzbierling.com/api/views/<view>` (the
`werk serve` Axum endpoint, exposed through a Cloudflare Access tunnel).
`transform.js` reshapes werk's consumer-agnostic JSON into the merge
variables the Liquid template expects — it is the device adapter the
`werk-web` source comments describe. `werk-web` stays device-agnostic.

The transforms are ports of the `shape*()` functions that previously ran in
the `trmnl-poster` service on Zo; the migration is behaviour-identical.

## Layout

```
werk-<view>/
  .trmnlp.yml      local-dev config — env-var references only, no secrets
  docker-compose.yml
  src/
    settings.yml   uploaded plugin config: polling strategy, URL, headers
    transform.js   run(input) — reshapes the polled JSON
    full.liquid    the e-ink screen (800×480)
    half_*.liquid  compact treatments for mashup layouts
    quadrant.liquid
```

## Local development

Requires Docker. `trmnlp` needs Ruby ≥ 3.4, so the Docker image is the path
(the bundled image also runs the Node transform in-container).

The plugins poll werk through Cloudflare Access, so local preview needs the
service-token secret in the environment:

```sh
export CF_ACCESS_CLIENT_SECRET=$(op item get \
  "Cloudflare Service Token — trmnl-poster-zo" \
  --account my.1password.com --fields credential)
```

Then, from a plugin directory:

```sh
cd werk-focus
docker compose up                  # live preview at http://localhost:4567/full
# or a one-shot render:
docker run --rm -v "$PWD:/plugin" -e CF_ACCESS_CLIENT_SECRET \
  trmnl/trmnlp build --png          # writes _build/{full,half_*,quadrant}.png
```

`trmnlp` watches `src/` and hot-reloads — edit a `.liquid` or `transform.js`
and the preview updates without a device round-trip.

Lint before pushing:

```sh
docker run --rm -v "$PWD:/plugin" trmnl/trmnlp lint
```

## Deploying to TRMNL

The five plugins already exist on TRMNL (currently fed by webhook from the
Zo `trmnl-poster`). Migrating each to this polling setup is a one-time
cutover — see `MIGRATION.md`. In short:

1. `trmnlp login` with a TRMNL API key.
2. Give each `src/settings.yml` the hosted plugin `id` (via `trmnlp pull`).
3. `trmnlp push` — uploads templates, transform, and polling config.
4. In the TRMNL UI, set each plugin's `cf_access_secret` custom field.
5. Verify on the device, then retire the Zo `trmnl-poster` service.

Once `id` is set, CI (`.github/workflows/trmnl.yml`) lints every change and
pushes on merge to `main`.

## Note on staleness

The Zo poster cached the last good snapshot and showed an honest "stale 3h"
footer when werk was unreachable. In the polling model, a failed poll means
TRMNL keeps the last successful render (and shows its own not-refreshed
marker) — device freshness now tracks whether the Mac is awake. The
`as_of` field still reports freshness on every successful poll.

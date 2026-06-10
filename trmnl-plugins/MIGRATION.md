# Cutover: Zo webhook → TRMNL polling

The five plugins currently run on the **Webhook** strategy: the Zo
`trmnl-poster` service (`/home/workspace/Projects/trmnl-poster/`) pulls each
werk view every 5 min, shapes it, and POSTs to a TRMNL webhook UUID.

This migrates them to the **Polling** strategy, where TRMNL polls werk
directly and runs `transform.js` itself — retiring the Zo service.

It touches the live wall display, so do it one plugin at a time and keep the
Zo poster running until every view is verified.

## Existing plugin webhook UUIDs (for reference)

| Plugin         | Webhook UUID                           |
|----------------|----------------------------------------|
| Werk Focus     | `27366b06-a36f-462e-bfb8-5745fb24be45` |
| Werk Horizon   | `a55d02fb-347c-455c-b14f-f3aa25768d15` |
| Werk Deadlines | `89d4b871-7d34-44f0-a3be-00e1d9cea4f7` |
| Werk Epoch     | `5ca0965b-0e76-4020-bdfd-be3f90c70f05` |
| Werk Tree      | `92f2e90f-0c35-492d-8925-920686c21538` |

(The webhook UUID is not the same as the plugin `id` that `trmnlp` needs —
see step 2.)

## Steps

### 1. Get a TRMNL API key

TRMNL dashboard → account settings → API key. `trmnlp login` then prompts
for it (stored in `~/.config/trmnlp`). The session that built these plugins
noted no API key existed yet — this is the one new credential needed.

### 2. Attach each project to its hosted plugin

`trmnlp push` needs `id:` in `settings.yml` to update the existing plugin
instead of creating a duplicate. Get it by pulling each plugin:

```sh
cd werk-focus
trmnlp pull        # prompts to pick the hosted plugin; writes its id
```

`trmnlp pull` overwrites `settings.yml` — after pulling, restore the
polling fields this repo defines (`polling_url`, `polling_headers`,
`transform`, `custom_fields`) and keep only the new `id:` line. Diff against
git to see exactly what `pull` changed.

### 3. Push the polling config

```sh
trmnlp lint && trmnlp push
```

This uploads `full.liquid`, the `half_*`/`quadrant` layouts, `transform.js`,
and `settings.yml` (strategy `polling`, the werk polling URL, headers).

If TRMNL won't switch strategy from the API, flip Webhook → Polling once in
the dashboard, then `trmnlp push` again.

### 4. Set the Cloudflare Access secret

`settings.yml` declares a `cf_access_secret` custom field. Its value is
**not** committed or pushed — set it per-plugin in the TRMNL UI (plugin
settings → custom fields). Retrieve it with:

```sh
op item get "Cloudflare Service Token — trmnl-poster-zo" \
  --account my.1password.com --fields credential
```

The client id (`5a8299cccebd17240eb23a3d5cd02206.access`) is already inline
in `polling_headers` — only the secret is a field.

### 5. Verify on the device

Force-refresh the plugin. Confirm it shows live data (not an auth error or
empty state). The `as_of` footer should read `fresh`.

### 6. Retire the Zo poster

Once **all five** are verified on polling, stop the Zo service:

```sh
ssh zo 'supervisorctl stop trmnl-poster'
```

Leave the project directory in place for a while as a rollback path; delete
`/home/workspace/Projects/trmnl-poster/` and unregister the service only
after a few days of stable polling. To roll back before then, flip a plugin
back to Webhook and `supervisorctl start trmnl-poster`.

## Rollback

Each plugin is independent. If a polled plugin misbehaves, switch just that
one back to Webhook in the TRMNL dashboard — the Zo poster (while still
running) resumes feeding it within 5 minutes.

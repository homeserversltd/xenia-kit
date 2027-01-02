![xenia-kit — Build custom tabs for your HomeServer in Rust](assets/hero.png)

# xenia-kit

Build a HomeServer tab in Rust with the same controls, layouts, and themes as the built-in tabs. Compose typed `Render` builders; don't hand-write widget HTML, CSS, or JavaScript.

## Quickstart: Build a Tab on HomeSI with Hermes & Thyrsus

1. On HomeSI, ask Hermes to scaffold a custom tab using Thyrsus: `POST /api/v1/thyrsus/new-tab` on `http://127.0.0.1:8787`. This is a same-device request and needs no PIN. The scaffold writes `Cargo.toml` with the exact `xenia-kit` `rev` from the local offline seed. Keep that revision and its matching lockfile and Cargo source configuration; don't replace it with the online branch example below.
2. Open the returned project path. Show Hermes the pieces you want from the HomeServer Test tab, and have it read [CATALOG.md](CATALOG.md) before browsing Rust source. Use the quiet builder path under each specimen title to find the component; compose your own views rather than copying the specimen markup.
3. Review changes before they reach `main`. Use `POST /api/v1/thyrsus/propose` to open a proposal, then `POST /api/v1/thyrsus/admit` to merge once you have approved it (or given standing permission). Like `new-tab`, these are same-device Thyrsus requests on HomeSI and need no PIN. Merging code is not the same as admitting a cartridge.
4. A push or merge to `main` at `git.home.arpa/owner/cartridge-<id>` triggers a Woodpecker Release build once CI is set up. `new-tab` pushes the initial scaffold and attempts automatic CI activation and token setup through the HomeServer. Check `ci_activated` and `initial_build_triggered` separately; if automation didn't complete, follow the returned `ci_reason` and `next` instructions. After manual activation, push a new change to `main` or merge an approved proposal to start a build.
5. When the Release is ready, add the tab in your HomeServer's Admin Mode. This is a separate action (`POST /api/v1/xenia/admit`) that requires your Admin PIN (Exousia). The admitted release binary runs as a guest process on HomeServer, not on HomeSI.

## Five household files

| File | What it owns |
| --- | --- |
| `cartridge.json` | The tab identity, release source, and HTTP paths. |
| `Cargo.toml` | The app and its dependencies. Keep the scaffold's seed revision for offline builds. |
| `src/main.rs` | Load the schemas and manifest, then bind and serve the routes. |
| `src/fragment.rs` | Compose your tab's content and return a `Fragment`. |
| `src/health.rs` | Return the current `Health` response. |

Keep the generated `Cargo.lock`, `.cargo/config.toml`, and `.woodpecker.yml` when working from the scaffold. `Events::router()` provides the optional `GET /events` stream.

Keep the cartridge inside the guest boundary: no guest JavaScript, no systemd unit, no sudoers entries, and no Harmonia module. HomeServer manages the admitted process; the cartridge supplies the release binary and its manifest, not host configuration.

### `cartridge.json`

This example shows the manifest shape, not a finished release. Replace the zero digest with the release's actual content-inventory digest before submitting it.

```json
{
  "schema": "appliance.xenia.v1",
  "id": "hello-world",
  "display": "Hello World",
  "version": "0.1.0",
  "kind": "cartridge-process",
  "client_class": "fragment",
  "source": {"release_repo": "owner/cartridge-hello-world", "ref": "main"},
  "transport": {"declared": null},
  "proxy_route": "/api/tabs/hello-world",
  "fragment_path": "/fragment",
  "health": {"route": "/health", "command": null},
  "fault_recovery": {"on_timeout": "recovery-pane", "on_crash": "recovery-pane", "timeout_ms": 5000},
  "capabilities": [],
  "requires_kit": null,
  "content_inventory_digest": "0000000000000000000000000000000000000000000000000000000000000000"
}
```

A tab inherits the host's styles. A declared `style` extension, when needed, names a repository-relative sheet such as `static/pack.css`; don't add a stylesheet link or script to a guest fragment. Use the typed builders for widgets rather than copying host classes.

`"capabilities": []` means the cartridge requests no host capabilities. Leave it empty unless the cartridge needs to request a declared host capability.

### Standalone Online `Cargo.toml` Example

Use this only in a standalone project that can fetch Git and registry dependencies. It is not a replacement for the offline Thyrsus scaffold.

```toml
[package]
name = "cartridge-hello-world"
version = "0.1.0"
edition = "2021"

[dependencies]
xenia-kit = { git = "https://github.com/HOMESERVERSLTD/xenia-kit", branch = "main" }
axum = "0.8"
maud = "0.27"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The re-exported `html!` macro still needs the direct `maud` dependency. `xenia-kit` moves in lockstep with the Sovereign Three faces on `main`.

### `src/main.rs`

```rust
mod fragment;
mod health;

use axum::{routing::get, Router};
use xenia_kit::{events::Events, transport::Transport, Manifest, Schemas};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let schemas = Schemas::load().await?;
    let manifest = Manifest::read("cartridge.json", &schemas).await?;
    let id = manifest.id().ok_or("manifest has no service identity")?;
    let health = xenia_kit::health::Health::new(&schemas, id, true)?;
    let events = Events::new(&schemas)?;
    let transport = Transport::bind(id, manifest.declared_endpoint()).await?;
    let app = Router::new()
        .route("/fragment", get(fragment::get))
        .route("/health", get(health::get))
        .with_state(health)
        .merge(events.router());
    axum::serve(transport.listener, app).await?;
    Ok(())
}
```

### `src/fragment.rs`

```rust
use xenia_kit::{html, Fragment, ux::{Card, CardBody}};

pub async fn get() -> Fragment {
    let card = Card {
        body: CardBody::Paragraph("Your tab is ready.".into()),
        ..Default::default()
    };
    Fragment::new("hello-world", html! { (card) })
}
```

### `src/health.rs`

```rust
use axum::{extract::State, response::IntoResponse};
use xenia_kit::health::Health;

pub async fn get(State(health): State<Health>) -> impl IntoResponse {
    health.response()
}
```

## Local Preview on HomeSI

Set `XENIA_SCHEMA_BASE=http://home.arpa:3014` when running the tab on HomeSI to read schemas from your HomeServer. Use an HTTP(S) origin without a path. `Schemas::load()` fetches the manifest, health, and events schemas before the tab binds; it can't start from a cached copy. With `XENIA_SCHEMA_BASE` unset or empty, it uses the local staff Unix socket (`/run/caduceus/staff.sock` by default). Use `CADUCEUS_STAFF_SOCKET` to override that local socket path, not to set an HTTP origin.

For preview, set `transport.declared` in `cartridge.json` to a literal loopback address with a nonzero port, such as `127.0.0.1:3031`. `manifest.declared_endpoint()` supplies it to `Transport::bind`; then visit `http://127.0.0.1:3031/fragment` from HomeSI.

For a free port instead, create a private, user-owned scratch directory:

```sh
XENIA_PREVIEW_ROOT=$(mktemp -d "${XDG_RUNTIME_DIR:-$HOME}/xenia-preview.XXXXXX")
export XENIA_PREVIEW_ROOT
```

Read `XENIA_PREVIEW_ROOT` into a `PathBuf` named `scratch_root`, pass it to `Transport::bind_under(id, None, &scratch_root)`, and read `transport.address`. The courtesy file is `<scratch_root>/<id>/listen`, not the installed `/var/lib/xenia/<id>/listen` that HomeServer uses for discovery. Do not point `bind_under` at a shared `/tmp` path. A direct fragment preview checks markup; use the Test tab or the HomeServer tab view to see host styling and interactions.

## Writing UI Copy (`explain_*!` Macros & Copy Rules)

Use `explain_dot!`, `explain_line!`, `explain_refusal!`, `explain_empty!`, and `explain_card!` for literal copy so invalid text fails at compile time. Runtime builders are for text that isn't known at compile time: an invalid explanation quietly renders `html! {}` and reports a bounded `kind/part: rule (entry)` finding to stderr, or to the callback registered with `explain::set_sink`.

```rust
use xenia_kit::{explain_dot, Markup, Render};

pub fn schedule_help() -> Markup {
    explain_dot!(
        "Backup time",
        "Choose when the daily copy starts.",
        Does, "The copy runs on this device."
    ).render()
}
```

[The copy dictionary](style/explain-words.json) has twelve rules: name the destination instead of using generic pointers; avoid input-specific “click” wording, minimizers, assumed knowledge, filler, cheerleading, vague caution, exclamation marks, blame, internal terminology, filesystem paths, and machine signal slugs. State what happened and what the reader can do. End explanatory sentences with `.`, `?`, or `…`; the explanation should add information, not echo the label.

| Copy | Maximum sentences / characters |
| --- | --- |
| Dot, card | 3 / 240 each |
| Line, empty | 2 / 160 each |
| Refusal | 3 / 200 |
| Tile body | 3 / 160; title up to 60 characters |
| Link description | 60 characters |

## Widget & Module Guide

Start in [CATALOG.md](CATALOG.md) for visual labels, public symbol paths, and Rust examples. On HomeServer, the Test tab has nine rooms: How it works, Tiles & lists, Buttons & switches, Messages, Details, Dialogs & modals, Motion, Spare pieces, and Health Status.

| I want to… | Use |
| --- | --- |
| Add a button, input, selector, progress meter, or table | `ux` |
| Compose tiles, detail sheets, scoped sub-tabs, and setting rows | `composite` |
| Arrange a gallery, tab panels, or portal tiles | `layout` |
| Choose a folder, a schedule, or review write-only keys | `folder_picker`, `schedule_modal`, `keys_modal` |
| Show files, breadcrumbs, key hints, or an inline confirmation | `listing`, `review` |
| Explain a control, refusal, or empty state | `explain_*!` macros |
| Open a dialog with a typed opener and ordered actions | `ux::Dialog` with `ux::DialogId`, `ux::Button`, and `ux::ActionRow` |
| Send a notice or refresh a pane | `ux::Toast` with `Fragment::with_toast`; `Fragment::with_hx` with typed `ux::Hx` for same-origin refreshes |

## Feature flags

The default `builders` feature includes markup and HTTP integrations. Use `default-features = false` with `features = ["markup"]` for the markup API without the HTTP stack; with no features, shared styles and the prose linter are still available.

## License

`xenia-kit` is licensed under MIT. See [LICENSE](LICENSE).

# Mass Leave Servers

A bilingual (**English / French**) Rust/WebAssembly plugin for [Sunbird](https://github.com/sunbird-tools/sunbird) (Discord Phoenix native Rust client) that displays your Discord servers and lets you select multiple servers to leave at once.

## Features

- **Multi-select server list** inside a native Discord dialog with server icons and member counts (when cached)
- **Live search & sorting**: filter by server name or ID, and sort by name (A–Z / Z–A) or join date (oldest / newest)
- **Bulk selection controls**: Select all visible, Clear, and Refresh
- **Owner protection**: servers you own are clearly marked with an **Owner / Propriétaire** badge and cannot be selected (Discord does not allow leaving a guild you own)
- **Confirmation dialog**: optionally preview up to 8 server names before permanently leaving
- **Rate-limit safe batching**: configurable delay between requests, automatic HTTP `429` (`retry_after`) backoff with retries, live progress bar, and a **Stop** button
- **Multiple entry points**:
  - Quick button below Home in the server rail (Desktop, toggleable & optional text-only style)
  - Right-click context menu entry on any server in the server rail (pre-selects that server)
  - `/massleave` slash command
  - **Open Mass Leave Servers** button in plugin settings (works on Desktop and mobile)
- **Bilingual (`en` / `fr`)**: automatically detects your Discord client language and lets you switch manually between `Auto (Discord)`, `English`, and `Français`

## Permissions / Grants

This plugin declares only the minimum Sunbird grants it needs:

| Grant | Purpose |
|---|---|
| `discord_write` | Fetches your server list (`GET /users/@me/guilds`) and leaves selected servers (`DELETE /users/@me/guilds/{id}`) using your active Discord session |
| `gateway` | Reads read-only metadata from the local cache (`guilds` for join dates and member counts, fallback when offline/no session yet, and `user_settings_proto` for automatic EN/FR locale detection) |

## Installation

1. Open Discord Phoenix via **Sunbird**.
2. Go to **Settings → Sunbird → Plugins**.
3. Click **+ File** and select `dist/mass-leave-servers.wasm`.
4. The plugin activates immediately. Open **Settings → Sunbird → Plugins → Mass Leave Servers** to configure it or click **Open Mass Leave Servers**.

> Minimum Sunbird version: `2026.12.17.1452`

## Settings

| Setting | Default | Description |
|---|---|---|
| **Language / Langue** | `Auto (Discord)` | `Auto (Discord)`, `English`, or `Français` |
| **Open Mass Leave Servers** | Button | Opens the multi-select server leave dialog |
| **Show button in server list** | `true` | Shows a quick button under Home in the server list (Desktop) |
| **Text-only server list button** | `false` | Renders the server list button without a background |
| **Ask for confirmation before leaving** | `true` | Prompts with a confirmation dialog before leaving selected servers |
| **Delay between requests (ms)** | `1200` | Delay between consecutive leave requests (`300`–`10000` ms) |

## Building from Source

### Prerequisites

- [Rust](https://rustup.rs/) (the pinned nightly toolchain in `rust-toolchain.toml` is installed automatically by `rustup`)
- [Binaryen](https://github.com/WebAssembly/binaryen) (`wasm-opt`): e.g. `brew install binaryen` on macOS
- Sunbird's `plugin-pack` CLI pinned to the matching SDK commit:

```sh
cd /tmp
RUSTUP_TOOLCHAIN=stable cargo install --locked \
  --git https://github.com/sunbird-tools/sunbird \
  --rev 8e0c24c295da665348d41b80b45263229f375b1c \
  plugin-pack
```

### Build

From the repository root:

```sh
plugin-pack mass-leave-servers --out dist
```

The packed and validated WebAssembly component is written to `dist/mass-leave-servers.wasm`.

## License

[EUPL-1.2](LICENSE)

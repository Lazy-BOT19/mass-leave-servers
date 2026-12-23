# Mass Leave Servers

A bilingual (**English / French**) Rust/WebAssembly plugin for [Sunbird](https://github.com/sunbird-tools/sunbird) (Discord Phoenix) that lets you select and leave multiple Discord servers at once.

## Features

- Multi-select server list inside a native Discord dialog with server icons and member counts (when cached).
- Live search by server name or ID, and sorting by name or join date.
- Bulk selection controls (`Select all`, `Clear`, `Refresh`).
- Owner protection: servers you own are marked and cannot be selected.
- Optional confirmation dialog previewing selected servers before leaving.
- Rate-limit safe sequential requests with configurable delay, automatic HTTP `429` (`retry_after`) backoff, progress indicator, and a **Stop** button.
- Entry points: quick button below Home in the server rail (Desktop), guild right-click context menu, `/massleave` slash command, and plugin settings.
- Automatic client language detection with manual `Auto` / `English` / `Français` selector.

## Permissions

| Grant | Purpose |
| --- | --- |
| `discord_write` | Fetches your server list (`GET /users/@me/guilds`) and leaves selected servers (`DELETE /users/@me/guilds/{id}`) |
| `gateway` | Reads cached guild metadata (join dates, member counts) and client locale settings |

## Installation

1. Open Discord Phoenix via **Sunbird** (`>= 2026.12.17.1452`).
2. Go to **Settings → Sunbird → Plugins**.
3. Click **+ File** and select `dist/mass-leave-servers.wasm`.

## Settings

| Setting | Default | Description |
| --- | --- | --- |
| **Language** | `Auto (Discord)` | `Auto (Discord)`, `English`, or `Français` |
| **Show button in server list** | `true` | Shows a quick button under Home in the server rail (Desktop) |
| **Text-only server list button** | `false` | Renders the quick button without a background |
| **Ask for confirmation before leaving** | `true` | Shows a confirmation dialog before leaving servers |
| **Delay between requests (ms)** | `1200` | Delay between leave requests (`300`–`10000` ms) |

## Building from Source

### Prerequisites

- [Rust](https://rustup.rs/) (the pinned nightly toolchain in `rust-toolchain.toml` is installed automatically)
- [Binaryen](https://github.com/WebAssembly/binaryen) (`wasm-opt`)
- Sunbird's `plugin-pack` CLI pinned to the matching SDK commit:

```sh
RUSTUP_TOOLCHAIN=stable cargo install --locked \
  --git https://github.com/sunbird-tools/sunbird \
  --rev 8e0c24c295da665348d41b80b45263229f375b1c \
  plugin-pack
```

### Build

```sh
plugin-pack mass-leave-servers --out dist
```

Outputs `dist/mass-leave-servers.wasm`.

## License

[EUPL-1.2](LICENSE)

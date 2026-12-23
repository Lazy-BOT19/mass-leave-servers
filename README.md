<div align="center">
  <h1>Mass Leave Servers</h1>
  <p>Bilingual Rust/WebAssembly plugin for Sunbird (Discord Phoenix) to select and leave multiple servers at once.</p>
  <p>
    <img src="https://img.shields.io/badge/Rust-WebAssembly-21262d?style=flat-square&logo=rust&logoColor=white&labelColor=0d1117" alt="Rust and WebAssembly" />
    <img src="https://img.shields.io/badge/Platform-Sunbird-21262d?style=flat-square&labelColor=0d1117" alt="Sunbird" />
    <img src="https://img.shields.io/badge/i18n-EN%20%2F%20FR-21262d?style=flat-square&labelColor=0d1117" alt="English and French" />
    <img src="https://img.shields.io/badge/License-EUPL--1.2-21262d?style=flat-square&labelColor=0d1117" alt="EUPL-1.2 License" />
  </p>
  <p>
    <a href="#features">Features</a> ·
    <a href="#permissions">Permissions</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#settings">Settings</a> ·
    <a href="#building-from-source">Build</a> ·
    <a href="#license">License</a>
  </p>
</div>

## Features

- Multi-select server list inside a native Discord dialog with server icons and member counts (when cached).
- Live search by server name or ID, and sorting by name or join date.
- Bulk selection controls (`Select all`, `Clear`, `Refresh`) with owner protection so servers you own cannot be selected.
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

- [Rust](https://rustup.rs/) (uses the pinned nightly toolchain in `rust-toolchain.toml`)
- [Binaryen](https://github.com/WebAssembly/binaryen) (`wasm-opt`)
- Sunbird's `plugin-pack` CLI pinned to the matching SDK commit:

```sh
RUSTUP_TOOLCHAIN=stable cargo install --locked \
  --git https://github.com/sunbird-tools/sunbird \
  --rev 8e0c24c295da665348d41b80b45263229f375b1c \
  plugin-pack

plugin-pack mass-leave-servers --out dist
```

Outputs `dist/mass-leave-servers.wasm`.

## License

[EUPL-1.2](LICENSE)

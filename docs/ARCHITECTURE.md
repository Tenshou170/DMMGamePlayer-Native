# Architecture

English | [日本語](ARCHITECTURE.ja.md)

DMM Game Player (Native) is an x86_64 Linux desktop application built with SvelteKit, Rust, and Tauri 2. The frontend is a static bundle rendered by system WebKitGTK; typed Tauri commands and events connect it to native services.

```text
SvelteKit UI
    ├── routes/+page.svelte: mounts the application shell
    ├── routes/AppShell.svelte: app state, navigation, and tray sync
    ├── components/: feature views, dialogs, and launch controls
    ├── lib/api.ts: sole typed Tauri command boundary
    └── lib/types/ and lib/locales/ (en, ja, zh)
             │ invoke / events
             ▼
Rust + Tauri
    ├── dmm_api/: authenticated DMM v5 service client (Electron/45.8.0)
    ├── *_commands.rs: config, download, API, and runner command handlers
    ├── runner / proton_catalog / umu / wine_env / gpu / d3d: Proton runtime
    ├── downloader: resumable install queue with checksum verification
    ├── cli / steam_shortcut / desktop_entry / discord_presence / portal
    └── paths / storage / logging: XDG state and structured logs
```

## Frontend

- `src/routes/+page.svelte` mounts `src/routes/AppShell.svelte`, which coordinates navigation, startup, cross-view state, data loading, and recent-game tray updates.
- `src/lib/app-shell/` holds pure helpers split out of the shell: UI-state migration, catalog filters, download labels, mission helpers, links, notifications, and context-menu builders.
- `src/lib/components/` contains the store, catalog, library, browser-game, mission, notification, download, account, settings, and launch-option components (including `LaunchPerformanceOptions.svelte`, `EnvPresets.svelte`, and `PrefixTools.svelte`).
- `src/lib/api.ts` is the only frontend Tauri `invoke` boundary. Components call typed wrappers here rather than importing `invoke`.
- `src/lib/types/` defines frontend DTOs; `src/lib/types.ts` is the public type barrel.
- `src/lib/locales/` contains English, Japanese, and Simplified Chinese catalogs with symbolic keys shared by UI and backend errors.
- `src/lib/html.ts` sanitizes service-provided HTML. `src/lib/dmm-link-router.ts` handles internal DMM links, and `src/lib/modal-stack.svelte.ts` coordinates modal layering.

## Rust and Tauri

- `src-tauri/src/dmm_api/` contains authentication (including `POST /v5/loginrecord`), catalog, device, agreements, games (`POST /v5/gametype`), initial view (`POST /v5/initviews/viewable`), install, launcher version sync, library, mission, notification, product (including `/v5/detail/{buttoninfo,links,actions,dlc}`), store, and wire-type modules.
- `src-tauri/src/api_commands.rs`, `config_commands.rs`, `download_commands.rs`, and `runner_commands.rs` group Tauri commands by domain.
- `src-tauri/src/downloader.rs` manages the install queue, progress, pause/resume, cancellation, speed limiting, file verification, and restart-safe queue state.
- `src-tauri/src/runner.rs`, `umu.rs`, `wine_env.rs`, `gpu.rs`, and `d3d.rs` resolve and launch Proton environments, manage per-game overrides and prefix locks, guard reserved env vars, apply Wayland/HDR/FPS-limit options, and seed vkd3d DLLs, fonts, and ICU files into initialized prefixes.
- `src-tauri/src/proton_catalog.rs` fetches online x86_64 Proton releases (GE-Proton, DWProton, Proton-CachyOS, Proton-Wineland) and extracts them into `<data>/runners/` without writing to Steam's `compatibilitytools.d`.
- `src-tauri/src/runner_commands.rs` also handles savedata backup rotation/restore, `run_file_in_prefix` (`.exe`/`.bat`/`.cmd`/`.msi`/`.reg`), and Steam shortcut export via `src-tauri/src/steam_shortcut.rs`.
- `src-tauri/src/cli.rs` provides the built-in CLI and Unix-socket IPC controller (`status`, `auth`, `list-games`, `list-browser-games`, `install`, `launch`, `stop`, `uninstall`, `handle-protocol`, `logs`, `notifications`, `show`, `hide`, `navigate`, `quit`).
- `src-tauri/src/discord_presence.rs` provides opt-in Discord Rich Presence; `src-tauri/src/linux_diagnostics.rs` probes session markers, GPU/Vulkan, portals, 32-bit loader, and wrapper tools (`gamemoderun`, `mangohud`, `gamescope`, `winetricks`).
- `src-tauri/src/paths.rs`, `storage.rs`, and `logging.rs` manage XDG directories, atomic durable JSON storage, and structured rotating session logs.

## Frontend/backend contract

`scripts/check-tauri-api.mjs` matches frontend wrappers against Rust handler registrations, and `scripts/check-type-contract.mjs` verifies shared Rust structs against TypeScript interfaces. `npm run check` runs both alongside `svelte-check`.

> [!IMPORTANT]
> Keep command argument mapping and request/response conversion at the API boundary. Do not duplicate backend command mapping in UI components.

## DMM service compatibility

The service contract follows the official Windows client (`DMMGamePlayer5-Win/5.5.30 Electron/45.8.0`) even though this app runs on Linux. Client identity fields such as `user_os: "win"` and expected client headers are part of the remote protocol; host OS details remain local to diagnostics.

> [!WARNING]
> Endpoint payloads can be strict. Send only required fields and do not invent server-provided values.

## Browser-game windows

Browser games launch in dedicated Tauri `WebviewWindow` instances sharing the application's WebKit data directory so they reuse the user's DMM sign-in. The login window intercepts `dmmgameplayer://` callbacks; browser-game windows record local playtime on close. On Linux, crashed or OOM-killed WebKit content processes are reloaded with backoff and a failure cooldown.

## State and files

`src-tauri/src/paths.rs` resolves XDG directories under `dmmgp-native`:

| Data | Default location | Purpose |
|---|---|---|
| Configuration | `~/.config/dmmgp-native/` | Settings, account session, device and per-game configuration |
| State | `~/.local/state/dmmgp-native/` | Structured logs and restart-safe download state |
| Cache | `~/.cache/dmmgp-native/` | Regenerable store snapshots |
| Data | `~/.local/share/dmmgp-native/` | Installed games, Proton prefixes, savedata backups, and local `runners/` |

JSON writes are atomic; sensitive files use restricted permissions; corrupt settings are quarantined and newer schemas are protected from overwrite.

## Platform and licensing boundary

The host app targets x86_64 Linux; Windows games run through Proton. Purchases, DMM Point payments, basket checkout, and Windows external-module installers are intentionally unavailable.

> [!CAUTION]
> Selected DMM-branded artwork is third-party material and is not covered by the project's MIT license. See [THIRD-PARTY-NOTICES.md](../THIRD-PARTY-NOTICES.md). Official client bundles and local reverse-engineering material are excluded from source archives.

## Development checks

```sh
npm run check:metadata
npm run check
npm run check:locales
npm run format:check
npm run test:fanza-links
npm run test:locale-smoke
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

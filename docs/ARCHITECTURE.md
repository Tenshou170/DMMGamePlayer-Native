# Architecture

English | [日本語](ARCHITECTURE.ja.md)

DMM Game Player (Native) is a Linux desktop application built with SvelteKit, Rust, and Tauri. The frontend is a static bundle rendered by system WebKitGTK; Tauri commands and events connect it to native services.

```text
SvelteKit UI
    ├── routes/+page.svelte: mounts the application shell
    ├── routes/AppShell.svelte: app state and navigation
    ├── components/: feature views and dialogs
    ├── lib/api.ts: typed Tauri command boundary
    └── lib/types and locales
             │ invoke / events
             ▼
Rust + Tauri
    ├── dmm_api/: authenticated DMM service client
    ├── commands: frontend-facing operations
    ├── downloader / runner: installs and game processes
    ├── storage / paths: persistent state
    └── Linux desktop integration
```

## Frontend

- `src/routes/+page.svelte` mounts `src/routes/AppShell.svelte`, which coordinates navigation, startup, cross-view state, and data loading.
- `src/lib/app-shell/` holds pure helpers split out of the shell: UI-state migration, catalog filters, download labels, mission helpers, links, and context-menu builders.
- `src/lib/components/` contains the store, catalog, library, browser game, mission, notification, download, account, and settings interfaces.
- `src/lib/api.ts` is the only frontend Tauri `invoke` boundary. Components should call typed wrappers from this module rather than importing `invoke`.
- `src/lib/types/` defines frontend DTOs; `src/lib/types.ts` is the public type barrel.
- `src/lib/locales/` contains English, Japanese, and Simplified Chinese catalogs with symbolic keys shared by UI and backend errors.
- `src/lib/html.ts` sanitizes service-provided HTML. `src/lib/dmm-link-router.ts` handles internal DMM links, and `src/lib/modal-stack.svelte.ts` coordinates modal layering.
- `src/app.css` owns theme tokens and shared UI styles.

Store shelves load concurrently. Premium shelves share in-flight requests between Store and Subscription views. Cached shelf data remains available when an individual request fails.

## Rust and Tauri

- `src-tauri/src/dmm_api/` contains authentication, catalog, device, game, library, mission, notification, product, store, and wire-type modules.
- `src-tauri/src/api_commands.rs` exposes service operations. Configuration, download, and runner commands are grouped in `config_commands.rs`, `download_commands.rs`, and `runner_commands.rs`.
- `src-tauri/src/downloader.rs` manages the install queue, progress, pause/resume, cancellation, speed limiting, file verification, and restart-safe queue state.
- `src-tauri/src/runner.rs`, `umu.rs`, and `wine_env.rs` resolve and launch Proton environments. Per-game overrides, prefix coordination, optional UMU use, and window identity support live in the runner-related modules.
- `src-tauri/src/paths.rs` and `storage.rs` manage XDG locations and durable configuration/state files.
- `src-tauri/src/cli.rs` provides the built-in CLI and Unix-socket IPC controller (`status`, `auth`, `list-games`, `list-browser-games`, `install`, `launch`, `uninstall`, `handle-protocol`, `logs`, `notifications`, `show`, `hide`, `navigate`, `quit`), alongside Linux desktop entries, URI handling, portal support, autostart, tray behavior, and diagnostics.

## Frontend/backend contract

The frontend wrapper names and Rust handler registrations are checked together by `scripts/check-tauri-api.mjs`. `scripts/check-type-contract.mjs` compares the fields of the shared Rust structs and TypeScript interfaces. `npm run check` runs both contract checks with Svelte diagnostics, and `npm run format:check` checks the TypeScript/script formatting with Prettier.

> [!IMPORTANT]
> Keep command argument mapping and request/response conversion at the API boundary. Do not duplicate backend command mapping in UI components.

Return typed values or structured errors from Tauri commands. Keep translation keys separate from variable values so the frontend can localize errors.

## DMM service compatibility

The service contract follows the official Windows client even though this application runs on Linux. Client identity fields such as `user_os: "win"` and the expected client headers are part of the remote protocol; the host OS is reported separately in local diagnostics.

> [!WARNING]
> Endpoint payloads can be strict. Send only required fields, parse responses into typed models where the UI depends on them, and do not invent server-provided values.

Authenticated API calls use the stored account session. Session data is kept separate from ordinary settings and written with restrictive file permissions.

## Browser-game windows

Browser games are listed and launched through DMM service endpoints. The backend validates the returned URL against the DMM domains before opening a dedicated Tauri `WebviewWindow`. Login and browser-game windows use the application's shared WebKit data directory so browser-game sessions can reuse the user's DMM sign-in.

> [!NOTE]
> A browser-game window is a separate native window, not a separately authenticated browser profile. Do not use the shared WebKit store for unrelated websites.

The login window intercepts `dmmgameplayer://` callbacks. Browser-game windows record local playtime when closed and notify the frontend to refresh library cards. On Linux, the app reloads a webview after a WebKit content-process crash or memory-limit termination, with backoff and a cooldown for repeated failures. New windows on DMM domains remain in-app; other HTTP(S) pop-ups are opened externally.

## State and files

`src-tauri/src/paths.rs` resolves XDG directories under `dmmgp-native`:

| Data | Default location | Purpose |
|---|---|---|
| Configuration | `~/.config/dmmgp-native/` | Settings, account session, device and per-game configuration |
| State | `~/.local/state/dmmgp-native/` | Logs and restart-safe download state |
| Cache | `~/.cache/dmmgp-native/` | Regenerable store snapshots |
| Data | `~/.local/share/dmmgp-native/` | Installed games and Wine/Proton prefixes |

JSON writes are atomic. Sensitive files are restricted to the current user; corrupt settings are quarantined and reported, and files from a newer schema are protected from being overwritten by an older build.

## Platform and licensing boundary

The host application targets Linux; Windows games run through Wine/Proton. Purchases, DMM Point payments, basket checkout, and Windows external-module installers are intentionally unavailable.

> [!CAUTION]
> Selected DMM-branded artwork is third-party material and is not covered by the project's MIT license. See [third-party notices](../THIRD-PARTY-NOTICES.md). Official client bundles and local reverse-engineering material are excluded from source archives.

## Development checks

```sh
npm run check
npm run check:locales
npm run check:metadata
npm run format:check
npm run test:locale-smoke
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

The lint-sanitization CI workflow runs the frontend, locale, metadata, Playwright, formatting, Clippy, and Rust test checks.

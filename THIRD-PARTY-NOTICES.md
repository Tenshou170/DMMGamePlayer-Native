# Third-Party Notices

**English** | [日本語](docs/THIRD-PARTY-NOTICES.ja.md)

Original source code in this repository is licensed under the [MIT License](LICENSE). That license does not grant rights to third-party trademarks, brand assets, remote service content, external runtime tools, or upstream software dependencies.

## Trademarks & Brand Assets

The repository includes selected service-identifying icons and logos for compatibility and UI representation:

- `static/favicon.png`
- `static/dmm-assets/images/games_logo.png`
- Application icons under `src-tauri/icons/` (derived from the favicon)

These assets are **not** covered by the MIT License and remain the property of their respective owners:

- **DMM** and **DMM.com** names, logos, and related marks belong to **DMM.com LLC** (合同会社DMM.com).
- **DMM GAMES** and **DMM GAME PLAYER** names, marks, and platform assets belong to **EXNOA LLC** (合同会社EXNOA).
- **FANZA** and **FANZA GAMES** names, marks, and adult-service assets belong to **Digital Commerce Co., Ltd.** (株式会社デジタルコマース) and **EXNOA LLC**.

No affiliation, endorsement, or sponsorship by these companies is implied.

## Remote Content & Game Assets

Game titles, store metadata, thumbnails, descriptions, installers, and other media retrieved at runtime from remote services remain the property of their respective publishers and rightsholders. Official DMM client binaries, game installers, and local reverse-engineering materials are not distributed in this repository.

## Open-Source Dependencies

This project depends on open-source packages managed via `npm` (`package-lock.json`) and `Cargo` (`src-tauri/Cargo.lock`). Each dependency retains the license granted by its upstream authors.

### Key Rust / Cargo Dependencies (`src-tauri/Cargo.toml`)

- **Tauri** (`tauri`, `tauri-build`, `tauri-plugin-opener`, `tauri-plugin-single-instance`) — Apache-2.0 / MIT
- **Async & Networking** (`tokio`, `reqwest`, `futures-util`) — MIT / Apache-2.0
- **Serialization & Utilities** (`serde`, `serde_json`, `base64`, `md-5`, `dirs`, `log`, `time`) — MIT / Apache-2.0
- **Linux Desktop & Binary Inspection** (`ashpd`, `libc`, `x11rb`, `image`, `pelite`) — MIT / Apache-2.0

### Key Frontend / Build Dependencies (`package.json`)

- **Svelte & SvelteKit** (`svelte`, `@sveltejs/kit`, `@sveltejs/adapter-static`, `@sveltejs/vite-plugin-svelte`, `vite`) — MIT
- **Tauri JS Bindings** (`@tauri-apps/api`, `@tauri-apps/cli`, `@tauri-apps/plugin-opener`) — Apache-2.0 / MIT
- **HTML Sanitization** (`dompurify`) — Apache-2.0 / MPL-2.0

## External Runtime Software

System libraries and optional compatibility tools used at runtime on Linux — such as **GTK 3**, **WebKitGTK**, **libsoup**, **OpenSSL**, **libayatana-appindicator**, **Steam Proton**, **GE-Proton**, **umu-launcher** (`umu-run`), **Winetricks**, and **GameMode** — are not bundled in the source repository and remain subject to their respective upstream licenses.

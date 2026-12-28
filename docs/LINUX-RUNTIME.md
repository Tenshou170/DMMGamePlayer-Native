# Linux runtime behavior

English | [日本語](LINUX-RUNTIME.ja.md)

DMM Game Player (Native) is an x86_64 Linux desktop application. Browser games run in WebKitGTK windows; downloadable Windows games run through Proton. Compatibility depends on the game, Proton version, and graphics stack.

> [!IMPORTANT]
> Proton is not bundled. Use the built-in Proton catalog (`~/.local/share/dmmgp-native/runners/`), Steam Proton, GE-Proton, or `umu-run` to launch Windows games.

## Browser games

Owned browser titles are loaded from the account library and launched using a DMM-provided play URL in dedicated `WebviewWindow` windows sharing the app's WebKit data directory. The login window handles `dmmgameplayer://` callbacks; browser-game windows keep DMM-domain pop-ups in-app, send other HTTP(S) pop-ups to the system browser, and record local playtime on close. On Linux, crashed or OOM-terminated WebKit content processes reload automatically with backoff and cooldown.

## Downloadable Windows games & Proton

For an installed title, the launcher resolves its executable and per-game configuration, prepares the Proton environment, guards reserved env vars (`WINEPREFIX`, `PROTONPATH`, `GAMEID`, `STEAM_COMPAT_*`, `UMU_ID`, `DMMGP_GAME_ID`, etc.), and starts the process via `umu-run` (preferred when available and enabled) or Proton directly.

Runner discovery checks:
1. Local managed Proton directories under `$XDG_DATA_HOME/dmmgp-native/runners/proton/` (`ge`, `dwproton`, `cachyos`, `cachyos-v3`, `wineland`, `wineland-v3`, `wineland-wow64`, `custom`).
2. Native and Flatpak Steam libraries (`compatibilitytools.d` and `steamapps/common`) and system roots (`/usr/share/steam`, `/usr/local/share/steam`, `/run/current-system/sw/share/steam`).

Online Proton releases fetched via `proton_catalog.rs` are downloaded with staging + optional SHA-256 verification and extracted into `$XDG_DATA_HOME/dmmgp-native/runners/` without touching Steam's `compatibilitytools.d`.

### Launch performance & display controls

- **Wrappers**: GameMode (`gamemoderun`), MangoHud (`mangohud`), and Gamescope (`-W`, `-H`, `-r`, `-f`). Toggles are disabled with a hint when the binary is not installed.
- **Native Wayland**: Sets `PROTON_ENABLE_WAYLAND=1`, `WINE_USE_EGL=1`, `WINE_DISABLE_FULLSCREEN_HACK=1`, `PROTON_USE_XALIA=0`, `PROTON_NO_STEAMINPUT=1`, and unsets `DISPLAY`.
- **HDR**: Sets `DXVK_HDR=1` and `ENABLE_GAMESCOPE_WSI=1` when Gamescope or native Wayland is active.
- **Frame rate limit**: Applies `DXVK_CONFIG` (`dxgi.maxFrameRate` / `d3d9.maxFrameRate`) and `VKD3D_FRAME_RATE` without requiring Gamescope.
- **GPU selection**: Hybrid GPU offload (NVIDIA PRIME / `DRI_PRIME`) with NixOS Vulkan ICD directory discovery (`/run/opengl-driver*`, `/run/current-system/sw/share/vulkan/icd.d`).

### Stopping running games

Launched games are tagged with `DMMGP_GAME_ID=<product_id>`. Running `dmmgp-native stop <PRODUCT_ID>` scans `/proc/*/environ` for matching processes and escalates from `SIGTERM` to `SIGKILL`.

## Prefix tools, savedata & shortcuts

- Proton manages its own DXVK and VKD3D-Proton layers; the launcher does not install duplicate copies.
- Already-initialized Proton prefixes are topped up with vkd3d DLLs, font symlinks, and ICU symlinks from the Proton runtime.
- Before running Winetricks, WebView2, or arbitrary files on a new or reset prefix, the launcher initializes the `pfx/` tree if needed.
- `run_file_in_prefix` runs `.exe`, `.bat`, `.cmd`, `.msi`, or `.reg` files inside a game's Proton prefix.
- Savedata backups archive `drive_c/users` under `$XDG_DATA_HOME/dmmgp-native/savedata-backups/<product_id>/`, rotate automatically to keep the newest 10 archives, and support listing and restoring via `list_savedata_backups` / `restore_prefix_savedata`.
- Desktop shortcuts (`.desktop`) and Steam non-Steam shortcuts (`shortcuts.vdf`, via `export_steam_shortcut`) launch titles through `dmmgp-native launch <PRODUCT_ID>`.

> [!CAUTION]
> Resetting a prefix deletes its contents. Create a savedata backup first if you need to preserve local game saves.

## Desktop integration & CLI

- Closing the main window can hide the launcher in the system tray. The tray menu shows navigation entries plus up to 5 recently played games for quick launching.
- Optional Discord Rich Presence shows the currently running game title and artwork.
- CLI & Unix-socket IPC subcommands: `status`, `auth`, `list-games`, `list-browser-games`, `install`, `launch`, `stop`, `uninstall`, `handle-protocol`, `logs`, `notifications`, `show`, `hide`, `navigate`, `quit`.
- Login autostart and start-hidden behavior use an XDG autostart desktop entry.

## X11, XWayland, and Wayland

On X11/XWayland, the launcher matches the game process to its executable and assigns a product-specific window class. On native Wayland, some Proton/UMU launches share a placeholder app ID across games. Use the optional runner test after changing Proton versions:

```sh
DW_PROTON_ROOT="/path/to/proton" npm run test:proton-wayland-app-id
```

## XDG directories

| Data | XDG directory | Contents |
|---|---|---|
| Configuration | `$XDG_CONFIG_HOME/dmmgp-native` | Settings, account session, device and per-game configuration |
| State | `$XDG_STATE_HOME/dmmgp-native` | Structured logs and restart-safe download state |
| Cache | `$XDG_CACHE_HOME/dmmgp-native` | Regenerable store snapshots |
| Data | `$XDG_DATA_HOME/dmmgp-native` | Installed games, Proton prefixes, savedata backups, and local `runners/` |

## Diagnostics

The diagnostics view reports session type, desktop environment, display server markers, GPU vendors, Vulkan probe status, portal availability, selected runner/prefix, `umu-run` version, 32-bit loader (`ld-linux.so.2`), tool availability (`gamemoderun`, `mangohud`, `gamescope`, `winetricks`), and resolved XDG paths.

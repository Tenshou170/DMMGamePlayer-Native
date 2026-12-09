# Linux runtime behavior

English | [日本語](LINUX-RUNTIME.ja.md)

DMM Game Player (Native) is a Linux desktop application. Browser games run in WebKitGTK windows; downloadable Windows games run through Proton. Compatibility depends on the game, Proton version, and graphics stack.

> [!IMPORTANT]
> Proton is not bundled. Install Steam Proton, GE-Proton, or `umu-run` separately before launching Windows games.

## Browser games

Owned browser titles are loaded from the account library and launched using a DMM-provided play URL. Each title opens in its own application window. Login and game windows share the application's WebKit data directory so games can reuse the DMM session.

The login window handles `dmmgameplayer://` callbacks. The browser-game window keeps DMM-domain pop-ups in-app and sends other HTTP(S) pop-ups to the system browser. Browser playtime is recorded locally when a game window closes.

> [!NOTE]
> Browser windows share the DMM WebKit session; they are not isolated authentication profiles. The initial play URL is restricted to DMM domains.

## Downloadable Windows games

For an installed title, the launcher resolves its executable and per-game configuration, prepares the runner environment, and starts the configured process. If required game files are missing, the launcher opens the download/install flow. Launch output is collected for UI errors and logs.

Runner settings support Steam/GE-Proton and UMU (`umu-run`). UMU is used for Proton when available and enabled; otherwise, the launcher can start Proton directly. Runner discovery checks native and Flatpak Steam libraries and configured library folders, including `compatibilitytools.d` and `steamapps/common`.

Each game can use a shared global prefix or an isolated per-game prefix. The launcher coordinates launches that use the same prefix.

> [!WARNING]
> A new prefix does not contain existing local game saves. Back up saves before switching prefixes or resetting one.

## Prefix tools and graphics

- Proton manages its own DXVK and VKD3D-Proton layers; the launcher does not install a duplicate copy.
- Prefix tools follow per-game runner/prefix overrides when configured; otherwise, they use global settings.
- Before running Winetricks or the WebView2 installer on a new or reset Proton prefix, the launcher initializes the `pfx/` tree if needed.
- Resetting a prefix removes its existing files and prepares a clean prefix.
- The per-game settings provide an explicit savedata backup action for `drive_c/users`.
- UMU runs Proton in the Steam Linux Runtime. Disabling UMU may affect games that depend on runtime libraries or codecs.

> [!CAUTION]
> Resetting a prefix deletes its contents. Create a savedata backup first if you need to preserve local game saves.

## Desktop integration

- Closing the main window can hide the launcher in the system tray instead of exiting. The tray menu can restore the window or navigate to major views.
- Login autostart and start-hidden behavior use a desktop entry in the user's XDG autostart directory.
- Per-game shortcuts and `dmmgameplayer://` links can invoke a headless launch path without opening the full frontend window.
- The launcher can hide its window after a game starts and send a desktop notification.
- Windows external-module installers are not executed on Linux.

## X11, XWayland, and Wayland

On X11/XWayland, the launcher can identify a game window by matching its process to the resolved executable and assign a product-specific window class. This keeps the launcher from being grouped with a game shortcut.

Native Wayland windows use app IDs rather than X11 window classes. Some Proton launches through UMU give multiple games the same placeholder app ID, so the desktop may group their windows together. The launcher does not invent `SteamAppId` values to work around that runner behavior.

> [!NOTE]
> X11/XWayland remains the known path for per-game window identity when the selected Proton build does not provide unique Wayland app IDs.

The diagnostics page reports detected session and display markers, GPU/Vulkan probe status, and portal availability. These environment markers do not prove which backend GTK/WebKit selected or that a display socket is reachable.

The optional runner test can be used after changing Proton versions:

```sh
DW_PROTON_ROOT="/path/to/proton" npm run test:proton-wayland-app-id
```

It starts temporary Proton test windows and uses a disposable prefix.

## Downloads and local data

Downloads support progress reporting, pause/resume, cancellation, optional speed limiting, and integrity checks. Files are still downloaded sequentially; their order balances file count against bytes transferred so progress advances more evenly. The queue survives application restarts.

Application data follows XDG directories under `dmmgp-native`:

| Data | XDG directory | Contents |
|---|---|---|
| Configuration | `$XDG_CONFIG_HOME/dmmgp-native` | Settings, account session, and per-game configuration |
| State | `$XDG_STATE_HOME/dmmgp-native` | Logs and restart-safe download state |
| Cache | `$XDG_CACHE_HOME/dmmgp-native` | Regenerable store snapshots |
| Data | `$XDG_DATA_HOME/dmmgp-native` | Installed games and Wine/Proton prefixes |

When an XDG variable is unset, the standard per-user Linux location is used. The diagnostics view reports the resolved paths.

## Diagnostics

The app can report the desktop session, display markers, GPU/Vulkan probe results, portal availability, selected runner, prefix, and log location. Vulkan probing is bounded by a timeout; a missing tool or failed probe is reported separately from a working Vulkan setup.

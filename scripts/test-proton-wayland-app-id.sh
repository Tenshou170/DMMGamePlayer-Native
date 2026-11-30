#!/usr/bin/env bash
set -euo pipefail

usage() {
  printf 'Usage: %s <proton-root> [--assert-per-executable|--assert-shared-default]\n' "$0" >&2
}

if [[ $# -lt 1 || $# -gt 2 ]]; then
  usage
  exit 2
fi
if [[ -z "$1" ]]; then
  printf 'Set DW_PROTON_ROOT or pass the Proton root as the first argument\n' >&2
  exit 2
fi

proton_root=$(realpath "$1")
assertion=${2:---report}
umu_run=$(command -v umu-run || true)
notepad="$proton_root/files/lib/wine/x86_64-windows/notepad.exe"
wineserver="$proton_root/files/bin/wineserver"

if [[ ! -x "$proton_root/proton" || ! -f "$notepad" || ! -x "$wineserver" ]]; then
  printf 'The Proton root does not contain the expected Proton tools: %s\n' "$proton_root" >&2
  exit 2
fi
if [[ -z "$umu_run" ]]; then
  printf 'umu-run is required\n' >&2
  exit 2
fi
if [[ -z "${WAYLAND_DISPLAY:-}" ]]; then
  printf 'WAYLAND_DISPLAY is required; run this test from a Wayland session\n' >&2
  exit 2
fi
case "$assertion" in
  --report|--assert-per-executable|--assert-shared-default) ;;
  *)
    usage
    exit 2
    ;;
esac

probe_timeout=${PROBE_TIMEOUT_SECONDS:-90}
if [[ ! "$probe_timeout" =~ ^[0-9]+$ || "$probe_timeout" -lt 1 ]]; then
  printf 'PROBE_TIMEOUT_SECONDS must be a positive integer\n' >&2
  exit 2
fi

test_base="${XDG_CACHE_HOME:-$HOME/.cache}"
mkdir -p "$test_base"
test_root=$(mktemp -d "$test_base/dmmgp-wayland-app-id.XXXXXX")
compat_data="$test_root/compatdata"
app_dir="$test_root/apps"
mkdir -p "$compat_data/pfx" "$app_dir"

cleanup() {
  WINEPREFIX="$compat_data/pfx" "$wineserver" -k >/dev/null 2>&1 || true
  if [[ "${KEEP_TEST_FILES:-0}" == 1 ]]; then
    printf 'Test files kept at %s\n' "$test_root" >&2
  else
    rm -rf -- "$test_root"
  fi
}
trap cleanup EXIT

capture_app_id() {
  local executable_name=$1
  local executable="$app_dir/$executable_name"
  local log="$test_root/$executable_name.log"
  local launcher_pid
  local app_id
  local launch_status=0
  local attempt

  cp "$notepad" "$executable"
  env \
    PROTONPATH="$proton_root" \
    GAMEID=umu-default \
    WINEPREFIX="$compat_data" \
    STEAM_COMPAT_INSTALL_PATH="$app_dir" \
    PROTON_ENABLE_WAYLAND=1 \
    PROTONFIXES_DISABLE_UPSCALERS=1 \
    UMU_USE_STEAM=0 \
    WAYLAND_DEBUG=client \
    WINEDEBUG=-all \
    "$umu_run" "$executable" >"$log" 2>&1 &
  launcher_pid=$!

  for ((attempt = 0; attempt < probe_timeout * 4; attempt++)); do
    if grep -q 'xdg_toplevel.*set_app_id(' "$log"; then
      break
    fi
    if ! kill -0 "$launcher_pid" 2>/dev/null; then
      break
    fi
    sleep 0.25
  done

  if kill -0 "$launcher_pid" 2>/dev/null; then
    kill "$launcher_pid" 2>/dev/null || true
    wait "$launcher_pid" 2>/dev/null || true
  else
    wait "$launcher_pid" 2>/dev/null || launch_status=$?
  fi

  app_id=$(sed -nE 's/.*xdg_toplevel[^ ]*\.set_app_id\("([^"]+)"\).*/\1/p' "$log" | head -1)
  WINEPREFIX="$compat_data/pfx" "$wineserver" -k >/dev/null 2>&1 || true
  if [[ -z "$app_id" ]]; then
    printf 'No xdg_toplevel.set_app_id was captured for %s (umu-run status: %s):\n' \
      "$executable_name" "$launch_status" >&2
    tail -n 40 "$log" >&2
    return 1
  fi
  printf '%s\n' "$app_id"
}

first_name=dmmgp-wayland-probe-a.exe
second_name=dmmgp-wayland-probe-b.exe
first_id=$(capture_app_id "$first_name")
second_id=$(capture_app_id "$second_name")

printf '%s -> %s\n' "$first_name" "$first_id"
printf '%s -> %s\n' "$second_name" "$second_id"

case "$assertion" in
  --assert-per-executable)
    if [[ "$first_id" != "$first_name" || "$second_id" != "$second_name" ]]; then
      printf 'Expected each app ID to match its lowercased executable name\n' >&2
      exit 1
    fi
    ;;
  --assert-shared-default)
    if [[ "$first_id" != steam_app_default || "$second_id" != steam_app_default ]]; then
      printf 'Expected both app IDs to be steam_app_default\n' >&2
      exit 1
    fi
    ;;
  --report) ;;
esac

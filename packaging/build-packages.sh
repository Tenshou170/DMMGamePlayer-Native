#!/usr/bin/env bash
# Build Linux packages and the installable filesystem tarball.
#
#   ./packaging/build-packages.sh --check deb
#   ./packaging/build-packages.sh deb
#   ./packaging/build-packages.sh arch
#   ./packaging/build-packages.sh tar
#   ./packaging/build-packages.sh nix nix-flake
# With no targets, build the local Arch package and Nix flake output.
#
# Build deb, rpm, and tar artifacts on the oldest supported distro baseline.
# Nix supplies package-format tools only; it does not change the host ABI.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
repo_root=$(pwd)

check_only=false
if [[ "${1:-}" == "--check" ]]; then
  check_only=true
  shift
fi

targets=("$@")
if [ ${#targets[@]} -eq 0 ]; then
  targets=(arch nix-flake)
fi

host_arch=$(uname -m)
if [[ "$host_arch" != "x86_64" ]]; then
  echo "unsupported build host architecture: $host_arch (only x86_64 is supported)" >&2
  exit 2
fi

missing=()
need() {
  if ! command -v "$1" >/dev/null 2>&1; then
    missing+=("$1")
    printf '  missing %-18s %s\n' "$1" "$2"
  fi
}

need_format_tool() {
  local command="$1"
  local install_hint="$2"
  local nix_package="$3"
  if ! command -v "$command" >/dev/null 2>&1; then
    missing+=("$command")
    nix_package_tools+=("$nix_package")
    format_tool_missing=true
    printf '  missing %-18s %s\n' "$command" "$install_hint"
  fi
}

need_pkg() {
  local module="$1"
  local install_hint="$2"
  if ! pkg-config --exists "$module"; then
    missing+=("$module")
    printf '  missing %-18s %s\n' "$module" "$install_hint"
  fi
}

native_targets=()
tauri_targets=()
arch_target=false
tar_target=false
nix_targets=()
temporary_paths=()
nix_package_tools=()
format_tool_missing=false
needs_deb=false
needs_rpm=false

cleanup_temporary_paths() {
  for path in "${temporary_paths[@]}"; do
    rm -rf -- "$path"
  done
}
trap cleanup_temporary_paths EXIT

for target in "${targets[@]}"; do
  case "$target" in
    arch)
      echo "arch ← makepkg, native Tauri build dependencies"
      need makepkg "install base-devel and the PKGBUILD dependencies"
      arch_target=true
      ;;
    deb)
      echo "deb ← dpkg-deb, fakeroot"
      need_format_tool dpkg-deb "apt install dpkg-dev" nixpkgs#dpkg
      need_format_tool fakeroot "apt install fakeroot" nixpkgs#fakeroot
      needs_deb=true
      tauri_targets+=(deb)
      native_targets+=(deb)
      ;;
    rpm)
      echo "rpm ← rpmbuild"
      need_format_tool rpmbuild "dnf install rpm-build" nixpkgs#rpm
      needs_rpm=true
      tauri_targets+=(rpm)
      native_targets+=(rpm)
      ;;
    tar)
      echo "tar ← installable /usr tree"
      need tar "install tar"
      tar_target=true
      native_targets+=(tar)
      ;;
    nix)
      echo "nix ← nix-build default.nix"
      need nix-build "install Nix and configure a nixpkgs channel"
      need nix-instantiate "install Nix with the traditional Nix commands"
      if command -v nix-instantiate >/dev/null 2>&1 &&
        ! nix-instantiate --find-file nixpkgs >/dev/null 2>&1; then
        missing+=("<nixpkgs>")
        echo "  missing <nixpkgs>        configure NIX_PATH for nix-build default.nix"
      fi
      nix_targets+=(nix)
      ;;
    nix-flake)
      echo "nix-flake ← nix build .#dmmgp-native"
      need nix "install Nix with nix-command and flakes enabled"
      need python3 "install Python 3 for the sanitized source archive"
      need tar "install tar"
      need gzip "install gzip"
      nix_targets+=(nix-flake)
      ;;
    *)
      echo "unknown target: $target (expected: arch, deb, rpm, tar, nix, nix-flake)" >&2
      exit 2
      ;;
  esac
done

if [ "$needs_deb" = true ] && [ "$needs_rpm" = true ]; then
  echo "Build deb and rpm artifacts in separate jobs on their respective distro baselines." >&2
  exit 2
fi

if [ "$arch_target" = true ] || [ ${#native_targets[@]} -ne 0 ]; then
  echo
  echo "checking native build requirements"
  need node "install Node.js 24+ (version file: .nvmrc)"
  need npm "install npm for the selected Node.js version"
  need rustc "install Rust 1.85+ (rust-toolchain.toml selects stable)"
  need cargo "install Cargo with the Rust toolchain"
  need pkg-config "pacman -S pkgconf | apt install pkg-config | dnf install pkgconf-pkg-config"
  need cc "pacman -S base-devel | apt install build-essential | dnf install gcc"
  need make "pacman -S base-devel | apt install make | dnf install make"
  if [ "$arch_target" = true ]; then
    need python3 "install Python 3 for source archive and package version metadata"
  fi

  if command -v node >/dev/null 2>&1; then
    node_version=$(node -p 'process.versions.node' 2>/dev/null || echo unknown)
    if ! node -e 'const major = Number(process.versions.node.split(".")[0]); process.exit(major >= 24 ? 0 : 1)' >/dev/null 2>&1; then
      missing+=("Node.js 24+")
      printf '  incompatible Node.js: found %s; use .nvmrc (Node 24+)\n' "$node_version"
    fi
    app_version=$(node -p 'require("./package.json").version')
    cargo_version=$(sed -nE 's/^version = "([^"]+)".*/\1/p' src-tauri/Cargo.toml | head -n 1)
    if [ "$app_version" != "$cargo_version" ]; then
      echo "package.json version ($app_version) must match src-tauri/Cargo.toml ($cargo_version)" >&2
      exit 1
    fi
  fi

  if command -v rustc >/dev/null 2>&1; then
    rust_version=$(rustc --version | awk '{print $2}')
    if [[ "$rust_version" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+) ]]; then
      rust_major="${BASH_REMATCH[1]}"
      rust_minor="${BASH_REMATCH[2]}"
      if (( rust_major < 1 || (rust_major == 1 && rust_minor < 85) )); then
        missing+=("Rust 1.85+")
        printf '  incompatible Rust: found %s; use rust-toolchain.toml\n' "$rust_version"
      fi
    else
      missing+=("Rust 1.85+")
      printf '  could not parse rustc version: %s\n' "$rust_version"
    fi
  fi

  if command -v pkg-config >/dev/null 2>&1; then
    need_pkg "gtk+-3.0" "gtk3 / libgtk-3-dev / gtk3-devel"
    need_pkg "webkit2gtk-4.1" "webkit2gtk-4.1 / libwebkit2gtk-4.1-dev / webkit2gtk4.1-devel"
    need_pkg "libsoup-3.0" "libsoup3 / libsoup-3.0-dev / libsoup3-devel"
    need_pkg "openssl" "openssl / libssl-dev / openssl-devel"
    need_pkg "librsvg-2.0" "librsvg / librsvg2-dev / librsvg2-devel"
  fi

  if [ ${#native_targets[@]} -ne 0 ] && [[ ! -x node_modules/.bin/tauri ]]; then
    missing+=("npm dependencies")
    echo "  missing npm dependencies  run: npm ci"
  fi
fi

if [ ${#missing[@]} -ne 0 ]; then
  echo
  echo "Missing tools: ${missing[*]}"
  echo "Install the missing build tools, native development libraries, and frontend dependencies above."
  if [ "$format_tool_missing" = true ]; then
    echo "Package-format tools can be borrowed from Nix without changing system packages:"
    check_flag=()
    if [ "$check_only" = true ]; then
      check_flag=(--check)
    fi
    printf '  nix shell %s -c ./packaging/build-packages.sh %s %s\n' \
      "${nix_package_tools[*]}" "${check_flag[@]}" "${targets[*]}"
  fi
  echo
  exit 1
fi

if [ "$check_only" = true ]; then
  echo
  echo "All dependencies for ${targets[*]} are available."
  exit 0
fi

mkdir -p dist

if [ ${#tauri_targets[@]} -ne 0 ]; then
  bundle_list=$(IFS=,; echo "${tauri_targets[*]}")
  npm run tauri build -- --bundles "$bundle_list"
elif [ "$tar_target" = true ]; then
  npm run tauri build -- --no-bundle
fi

if [ "$arch_target" = true ]; then
  packaging/make-source-tarball.sh
  package_name=$(node -p 'require("./package.json").name')
  version=$(node -p 'require("./package.json").version')
  arch_build_dir=$(mktemp -d)
  temporary_paths+=("$arch_build_dir")
  cp -- packaging/arch/PKGBUILD "packaging/arch/$package_name.install" "$arch_build_dir/"
  cp -- "packaging/arch/$package_name-$version.tar.gz" "$arch_build_dir/"
  mapfile -t package_paths < <(cd "$arch_build_dir" && DMMGP_PACKAGE_JSON="$repo_root/package.json" makepkg --packagelist)
  if [ ${#package_paths[@]} -eq 0 ]; then
    echo "makepkg did not report any package artifacts" >&2
    exit 1
  fi
  (cd "$arch_build_dir" && DMMGP_PACKAGE_JSON="$repo_root/package.json" makepkg --force --noconfirm)
  for package_path in "${package_paths[@]}"; do
    cp -- "$package_path" dist/
  done
fi

if [ "$tar_target" = true ]; then
  version=$(node -p 'require("./package.json").version')
  case "$(uname -m)" in
    x86_64) package_arch=x86_64 ;;
    *)
      echo "unsupported tarball architecture: $(uname -m)" >&2
      exit 2
      ;;
  esac
  stage=$(mktemp -d)
  temporary_paths+=("$stage")
  package_name=$(python3 -c 'import json; print(json.load(open("package.json"))["name"])')
  install -Dm755 "src-tauri/target/release/$package_name" \
    "$stage/usr/bin/$package_name"
  packaging/install-linux-assets.sh "$stage"
  tar --sort=name --mtime='@0' --owner=0 --group=0 --numeric-owner \
    -I 'gzip -n' -cf "dist/$package_name-$version-linux-$package_arch.tar.gz" \
    -C "$stage" usr
fi

for target in "${tauri_targets[@]}"; do
  bundle_dir="src-tauri/target/release/bundle/$target"
  case "$target" in
    deb) pattern='*.deb' ;;
    rpm) pattern='*.rpm' ;;
  esac
  shopt -s nullglob
  artifacts=("$bundle_dir"/$pattern)
  shopt -u nullglob
  if [ ${#artifacts[@]} -eq 0 ]; then
    echo "no $target artifacts found in $bundle_dir" >&2
    exit 1
  fi
  cp -- "${artifacts[@]}" dist/
done

for target in "${nix_targets[@]}"; do
  case "$target" in
    nix)
      nix-build default.nix -o dist/nix-standard
      ;;
    nix-flake)
      packaging/make-source-tarball.sh
      package_name=$(python3 -c 'import json; print(json.load(open("package.json"))["name"])')
      version=$(python3 -c 'import json; print(json.load(open("package.json"))["version"])')
      source_stage=$(mktemp -d)
      temporary_paths+=("$source_stage")
      tar -xzf "packaging/arch/$package_name-$version.tar.gz" -C "$source_stage"
      nix --extra-experimental-features 'nix-command flakes' \
        build "path:$source_stage/$package_name-$version#default" \
        -L -o "$repo_root/dist/nix-flake"
      ;;
  esac
done

echo
echo "artifacts:"
find dist -maxdepth 1 \( -type f -o -type l \) -printf '  %p (%s bytes)\n' | sort

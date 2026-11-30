#!/usr/bin/env bash
# Pack the working tree into the source tarball the PKGBUILD expects.
#
#   packaging/make-source-tarball.sh
#   cd packaging/arch && makepkg -si
#
# Generated artefacts and local reverse-engineering materials are excluded.
# Project-required DMM-branded artwork remains separate from the MIT license.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

pkgname=$(python3 -c 'import json; print(json.load(open("package.json"))["name"])')
pkgver=$(python3 -c 'import json; print(json.load(open("package.json"))["version"])')
out="packaging/arch/$pkgname-$pkgver.tar.gz"

tar \
  --exclude-vcs \
  --exclude='./node_modules' \
  --exclude='./build' \
  --exclude='./.svelte-kit' \
  --exclude='./src-tauri/target' \
  --exclude='./src-tauri/icons/android' \
  --exclude='./src-tauri/icons/ios' \
  --exclude='./.cloud-attachments' \
  --exclude='./.freebuff' \
  --exclude='./test-results' \
  --exclude='./playwright-report' \
  --exclude='./dist' \
  --exclude='./result' \
  --exclude='./result-*' \
  --exclude='./re' \
  --exclude='./.env' \
  --exclude='./.env.*' \
  --exclude='*.pem' \
  --exclude='*.key' \
  --exclude='*.p12' \
  --exclude='*.pfx' \
  --exclude='auth.json' \
  --exclude='session.json' \
  --exclude='token.json' \
  --exclude='./packaging/arch/*.tar.gz' \
  --exclude='./packaging/arch/*.pkg.tar.*' \
  --exclude='./packaging/arch/*.src.tar.*' \
  --exclude='./packaging/arch/src' \
  --exclude='./packaging/arch/pkg' \
  --transform "s|^\./|$pkgname-$pkgver/|" \
  --sort=name \
  --mtime='@0' \
  --owner=0 \
  --group=0 \
  --numeric-owner \
  -I 'gzip -n' \
  -cf "$out" .

echo "wrote $out"
tar -tzf "$out" | sed -n '1,5p'

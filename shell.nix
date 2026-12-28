{ pkgs ? import (builtins.getFlake "nixpkgs") { } }:

let
  projectName = (builtins.fromJSON (builtins.readFile ./package.json)).name;
in
pkgs.mkShell {
  name = "${projectName}-dev";

  nativeBuildInputs = with pkgs; [
    cargo
    nodejs_24
    pkg-config
    python3
    rustc
  ];

  buildInputs = with pkgs; [
    at-spi2-atk
    atkmm
    cairo
    gdk-pixbuf
    glib
    gtk3
    harfbuzz
    libayatana-appindicator
    librsvg
    libsoup_3
    openssl
    pango
    webkitgtk_4_1
    zlib
  ];

  shellHook = ''
    echo "DMM Game Player (Native) development shell"
    echo "Install dependencies with npm ci, then run npm run check."
    echo "Start the desktop app with npm run tauri dev."
  '';
}

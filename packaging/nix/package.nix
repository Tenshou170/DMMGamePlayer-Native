# Nix derivation for DMM Game Player (Native).
#
# Built from the repository source, not from a release binary: the SvelteKit frontend
# is built with buildNpmPackage, then `cargo build` produces the GTK/WebKitGTK binary
# against nixpkgs' webkitgtk_4_1, which is what makes this runnable on NixOS without
# patchelf hacks or a FHS environment.
#
# Use through the flake:
#   nix build .#dmmgp-native
#   nix run .#dmmgp-native
#
# Consumed by `flake.nix` at the repository root; `src` below is the whole checkout.
{
  lib,
  stdenv,
  buildNpmPackage,
  rustPlatform,
  pkg-config,
  wrapGAppsHook3,
  makeWrapper,
  glib,
  gtk3,
  librsvg,
  libsoup_3,
  webkitgtk_4_1,
  openssl,
  libayatana-appindicator,
  xdg-utils,
  curl,
}:

let
  project = builtins.fromJSON (builtins.readFile ../../package.json);
  pname = project.name;
  version = project.version;

  # The checkout minus generated build output and the reverse-engineering dumps, which
  # are never part of a build (nothing from re/ is shipped).
  src = lib.cleanSourceWith {
    src = ../..;
    filter =
      path: _type:
      let
        base = baseNameOf path;
        excludedExtension = builtins.match ".*\\.(pem|key|p12|pfx)" base != null;
        excludedPackageArchive =
          builtins.match ".*(\\.tar\\.gz|\\.pkg\\.tar\\..*|\\.src\\.tar\\..*)" base != null;
        excludedEnvironment = builtins.match "\\.env.*" base != null && base != ".env.example";
        excludedArchBuildDirs =
          builtins.match ".*/packaging/arch/(src|pkg)$" path != null;
        excludedNixResults = base == "result" || builtins.match "result-.*" base != null;
        excludedMobileIcons =
          builtins.match ".*/src-tauri/icons/(android|ios)$" path != null;
      in
      !(
        excludedExtension
        || excludedPackageArchive
        || excludedEnvironment
        || excludedArchBuildDirs
        || excludedNixResults
        || excludedMobileIcons
        || builtins.elem base [
          "node_modules"
          "build"
          ".svelte-kit"
          "target"
          "dist"
          ".git"
          ".direnv"
          "re"
          ".cloud-attachments"
          ".freebuff"
          "auth.json"
          "session.json"
          "token.json"
        ]
      );
  };

  # SvelteKit static build (`npm run build` → build/). Kept in its own derivation so a
  # Rust-only change does not rebuild the npm dependency tree.
  frontend = buildNpmPackage {
    pname = "${pname}-frontend";
    inherit version src;
    # Pinned by `packaging/nix/package.nix` so the sandbox needs no network. Refresh it after
    # changing package-lock.json: run `nix run nixpkgs#prefetch-npm-deps -- package-lock.json`
    # and paste the resulting hash here.
    npmDepsHash = "sha256-EOVAkTlAFzsg4BSyRQU1TxB4dcSZJ3T4FO3dsIHaOJ8=";

    buildPhase = ''
      runHook preBuild
      npm run build
      runHook postBuild
    '';

    installPhase = ''
      runHook preInstall
      mkdir -p $out
      cp -r build/. $out/
      runHook postInstall
    '';

    meta = {
      description = "SvelteKit frontend bundle for DMM Game Player (Native)";
      homepage = "https://github.com/Tenshou170/DMMGamePlayer-Native";
    };
  };
in
assert stdenv.hostPlatform.system == "x86_64-linux";
rustPlatform.buildRustPackage {
  inherit pname;
  inherit version src;

  # The crate lives in src-tauri/ and `tauri.conf.json` points `frontendDist` at ../build.
  cargoRoot = "src-tauri";
  buildAndTestSubdir = "src-tauri";
  cargoLock.lockFile = ../../src-tauri/Cargo.lock;

  # tauri-build embeds the frontend at compile time, so it has to be in place first.
  postPatch = ''
    rm -rf build
    cp -r ${frontend} build
    chmod -R u+w build
  '';

  nativeBuildInputs = [
    pkg-config
    wrapGAppsHook3
    makeWrapper
  ];

  buildInputs = [
    glib
    gtk3
    librsvg
    libsoup_3
    webkitgtk_4_1
    openssl
    # Loaded with dlopen by the tray, so it needs to be on the runtime search path.
    libayatana-appindicator
  ];

  postInstall = ''
    bash packaging/install-linux-assets.sh "$out"
  '';

  # The launcher opens folders through xdg-open when no portal answers, and falls back
  # to curl for the WebView2 Evergreen installer when winetricks lacks the verb.
  postFixup = ''
    wrapProgram $out/bin/${pname} \
      --prefix PATH : ${lib.makeBinPath [ xdg-utils curl ]} \
      --prefix LD_LIBRARY_PATH : ${libayatana-appindicator}/lib
  '';

  meta = {
    description = "Independent Linux-native reimplementation of ${project.displayName}";
    homepage = "https://github.com/Tenshou170/DMMGamePlayer-Native";
    license = lib.licenses.mit;
    mainProgram = pname;
    platforms = [ "x86_64-linux" ];
  };
}

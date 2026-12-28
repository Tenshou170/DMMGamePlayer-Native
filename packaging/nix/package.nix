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
  buildNpmPackage,
  curl,
  glib,
  gtk3,
  lib,
  libayatana-appindicator,
  librsvg,
  libsoup_3,
  makeWrapper,
  openssl,
  pkg-config,
  rustPlatform,
  stdenv,
  webkitgtk_4_1,
  wrapGAppsHook3,
  xdg-utils,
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
          ".cloud-attachments"
          ".direnv"
          ".freebuff"
          ".git"
          ".svelte-kit"
          "auth.json"
          "build"
          "dist"
          "node_modules"
          "re"
          "session.json"
          "target"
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
    npmDepsHash = "sha256-PSl1nNd90jkUobhViskO5SdDvid626d3leMKeH4WkLs=";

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
    makeWrapper
    pkg-config
    wrapGAppsHook3
  ];

  buildInputs = [
    glib
    gtk3
    # Loaded with dlopen by the tray, so it needs to be on the runtime search path.
    libayatana-appindicator
    librsvg
    libsoup_3
    openssl
    webkitgtk_4_1
  ];

  postInstall = ''
    bash packaging/install-linux-assets.sh "$out"
  '';

  # The launcher opens folders through xdg-open when no portal answers, and falls back
  # to curl for the WebView2 Evergreen installer when winetricks lacks the verb.
  postFixup = ''
    wrapProgram $out/bin/${pname} \
      --prefix PATH : ${lib.makeBinPath [ curl xdg-utils ]} \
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

{
  description = "DMM Game Player (Native) — independent Linux desktop client built with Tauri and SvelteKit";

  inputs.nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";

  outputs =
    { self, nixpkgs }:
    let
      projectName = (builtins.fromJSON (builtins.readFile ./package.json)).name;
      systems = [
        "x86_64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f system nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAllSystems (
        system: pkgs: {
          "${projectName}" = pkgs.callPackage ./packaging/nix/package.nix { };
          default = self.packages.${system}.${projectName};
        }
      );

      apps = forAllSystems (
        system: _pkgs: {
          default = {
            type = "app";
            program = "${self.packages.${system}.default}/bin/${projectName}";
          };
          "${projectName}" = self.apps.${system}.default;
        }
      );

      # Overlay so the package can be added to a NixOS configuration:
      #   nixpkgs.overlays = [ dmmgp-native.overlays.default ];
      #   environment.systemPackages = [ pkgs.dmmgp-native ];
      overlays.default = final: _prev: {
        "${projectName}" = final.callPackage ./packaging/nix/package.nix { };
      };

      devShells = forAllSystems (
        _system: pkgs: {
          default = import ./shell.nix { inherit pkgs; };
        }
      );
    };
}

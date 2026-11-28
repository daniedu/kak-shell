{
  description = "kak-shell, an experimental Wayland shell for NixOS and Home Manager";

  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs, ... }:
    let
      systems = [ "x86_64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      packages = forAllSystems (system:
        let pkgs = import nixpkgs { inherit system; };
        in {
          default = pkgs.callPackage ./nix/package.nix { };
          amane-shell = self.packages.${system}.default;
        });

      homeManagerModules.default = import ./nix/home-manager-module.nix;
    };
}

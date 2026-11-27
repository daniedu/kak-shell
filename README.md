# Amane Shell

Amane is a compact Wayland shell for Linux. The flake exports an x86_64 Linux
package and a Home Manager module. The module installs Amane, starts it with
the graphical session, and writes the active Stylix Base16 colors to
`~/.config/amane/theme`.

## Add it to a NixOS flake

For a config at `/home/work/Projects/nixosconfig/personal_nixos` and this
checkout at `/home/work/Projects/rust/amane`, add this input to `flake.nix`:

```nix
amane-shell = {
  url = "path:../../rust/amane";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

Import its Home Manager module in the user module's `imports` list:

```nix
inputs.amane-shell.homeManagerModules.default
```

The module is intended to be imported for the graphical user that runs MangoWM.
It adds the package and a `systemd --user` service wanted by
`graphical-session.target`. Stylix must be enabled for that Home Manager user.

Remove `waybar &` from MangoWM's `autostart_sh` to avoid starting both bars.
Then apply the config:

```sh
sudo nixos-rebuild switch --flake .#dan
```

## Update after local changes

The `path:` input points directly at this checkout. After changing Amane, update
the locked local source and rebuild:

```sh
nix flake lock --update-input amane-shell
sudo nixos-rebuild switch --flake .#dan
```

For a standalone package build from this repository, run `nix build .#default`.

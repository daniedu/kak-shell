# kak-shell

> [!WARNING]
> **Experimental — unsupported.** This is a personal experiment / test project,
> published only to share the code. It is **not** a released or maintained
> product: no support, no stability guarantees, and no commitment to future
> updates. Use it at your own risk.

kak-shell is a compact experimental Wayland shell for Linux, built on the
[Amane](https://github.com/MystiaFin/amane) toolkit. It is published under this
name so it is not confused with the original Amane project. The flake exports an
x86_64 Linux package and a Home Manager module. The module installs the shell,
writes the active Stylix Base16 colors to `~/.config/amane/theme`, and provides a
`systemd --user` service.

## Add it to a NixOS flake

Add this input to your `flake.nix`. For this machine's local checkout use the
absolute path (a relative `path:` input does not work from a git-rooted flake in
pure eval mode):

```nix
amane-shell = {
  url = "path:/home/work/Projects/rust/amane";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

Anyone else can use the public repository instead:

```nix
amane-shell = {
  url = "github:daniedu/kak-shell";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

Import its Home Manager module in the graphical user's `imports` list (the user
that runs MangoWM):

```nix
inputs.amane-shell.homeManagerModules.default
```

Stylix must be enabled for that Home Manager user. The module writes the theme
file and installs an `amane-shell` user service that is wanted by
`graphical-session.target`.

In MangoWM, remove `waybar &` from `autostart_sh` so both bars do not run at
once. Start the shell after the session environment has been imported into
systemd:

```sh
systemctl --user import-environment PATH XDG_CURRENT_DESKTOP XDG_SESSION_TYPE WAYLAND_DISPLAY XDG_DATA_DIRS
systemctl --user restart amane-shell
```

A keybinding can restart/toggle it with
`spawn,systemctl --user restart amane-shell`. Then apply the config:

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

## License

MIT — see [LICENSE](LICENSE). Again: experimental, unsupported, use at your own
risk.

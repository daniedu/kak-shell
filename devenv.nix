{
  pkgs,
  inputs,
  # lib,
  # config,
  ...
}:

let
  # The CLI comes from amane's own flake. Its postFixup wraps the binary with
  # its own cargo/rustc/pkg-config/cc and the pkg-config search paths for the
  # libraries below, so `amane dev` can build your shell without anything
  # else installed -- but the devenv still carries the toolchain so cargo,
  # clippy and rust-analyzer are directly available to you and the editor.
  amane = inputs.amane.packages.${pkgs.system}.default;

  # amane links these, both when the cli is built and when it builds a shell
  # (same list as its flake.nix).
  amaneLibraries = with pkgs; [
    fontconfig
    freetype
    expat
    wayland
    libxkbcommon
    vulkan-loader
    libpulseaudio
    linux-pam
  ];
in

{
  enterShell = ''
    echo "🚀 DevEnv Ready! Run 'run-ui' to launch the amane shell."
  '';

  # https://devenv.sh/basics/
  env = {
    # Points the amane CLI at this folder, so `amane new`/`target` never have
    # to write the machine-global ~/.local/state/amane/config-path and every
    # devenv shell keeps its own shell source.
    AMANE_CONFIG = "${builtins.toString ./.}";

    # amane's own devShell sets this so the built shell binary can find
    # vulkan-loader and libwayland at runtime.
    LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
      pkgs.vulkan-loader
      pkgs.wayland
    ];
  };

  # https://devenv.sh/languages/
  # channel = "nixpkgs" (the default): rustc, cargo, clippy, rustfmt and
  # rust-analyzer all come from the SAME nixpkgs pin as the editor, mirroring
  # how the quickshell devenv kept qmlls and the runtime in one Qt version.
  languages.rust.enable = true;

  # https://devenv.sh/packages/
  packages = [
    amane

    pkgs.pkg-config # finds the libraries below when cargo builds the shell
    pkgs.dbus
    pkgs.wayland-protocols # wlr-layer-shell protocol definitions
    pkgs.wayland-utils # wayland-info for debugging layer surfaces
  ]
  ++ amaneLibraries;

  scripts = {
    run-ui.exec = ''
      echo "✨ amane dev started. Save any file in src/ to rebuild + restart. Ctrl-C to stop."
      exec amane dev
    '';

    check-rust.exec = ''
      echo "🧹 Formatting..."
      cargo fmt

      echo "🔍 Clippy..."
      cargo clippy
    '';
  };

  # https://devenv.sh/tests/
  enterTest = ''
    echo "Running tests"
    git --version | grep --color=auto "${pkgs.git.version}"
  '';

  # https://devenv.sh/git-hooks/
  # git-hooks.hooks.clippy.enable = true;

  # See full reference at https://devenv.sh/reference/options/
}

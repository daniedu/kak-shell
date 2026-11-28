{ config, inputs, lib, pkgs, ... }:
let
  shell = inputs.amane-shell.packages.${pkgs.stdenv.hostPlatform.system}.default;
  colors = config.lib.stylix.colors;
  base16 = [
    "base00" "base01" "base02" "base03"
    "base04" "base05" "base06" "base07"
    "base08" "base09" "base0A" "base0B"
    "base0C" "base0D" "base0E" "base0F"
  ];
  theme = lib.concatStringsSep "\n" (map (name: "${name}=${colors.${name}}") base16);
in
{
  home.packages = [ shell ];

  xdg.configFile."amane/theme".text = theme + "\n";

  systemd.user.services.amane-shell = {
    Unit = {
      Description = "Amane desktop shell";
      After = [ "graphical-session-pre.target" ];
      PartOf = [ "graphical-session.target" ];
    };
    Service = {
      ExecStart = "${shell}/bin/amane-shell";
      Environment = [
        "XDG_CONFIG_HOME=%h/.config"
        "AMANE_THEME_FILE=%h/.config/amane/theme"
      ];
      Restart = "on-failure";
      RestartSec = 2;
    };
    Install.WantedBy = [ "graphical-session.target" ];
  };
}

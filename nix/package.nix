{
  lib,
  rustPlatform,
  pkg-config,
  fontconfig,
  freetype,
  expat,
  libxkbcommon,
  wayland,
  libGL,
  vulkan-loader,
  libpulseaudio,
  alsa-lib,
  linux-pam,
}:
rustPlatform.buildRustPackage {
  pname = "amane-shell";
  version = "0.1.0";

  src = lib.cleanSourceWith {
    src = ../.;
    filter = path: type:
      let name = baseNameOf (toString path);
      in !(type == "directory" && builtins.elem name [
        ".agents"
        ".aws"
        ".codex"
        ".devenv"
        ".direnv"
        ".git"
        "result"
        "target"
      ]);
  };
  cargoLock.lockFile = ../Cargo.lock;

  nativeBuildInputs = [ pkg-config ];
  buildInputs = [
    fontconfig
    freetype
    expat
    libxkbcommon
    wayland
    libGL
    vulkan-loader
    libpulseaudio
    alsa-lib
    linux-pam
  ];

  doCheck = false;

  meta = {
    description = "A compact Wayland shell with an integrated sidebar, notifications, and tray";
    homepage = "https://github.com/daniedu/kak-shell";
    license = lib.licenses.mit;
    mainProgram = "amane-shell";
    platforms = [ "x86_64-linux" ];
  };
}

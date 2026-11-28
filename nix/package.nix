{
  lib,
  rustPlatform,
  pkg-config,
  makeBinaryWrapper,
  fontconfig,
  freetype,
  expat,
  libxkbcommon,
  wayland,
  libGL,
  libglvnd,
  mesa,
  vulkan-loader,
  libpulseaudio,
  alsa-lib,
  linux-pam,
}:
let
  libs = [
    fontconfig
    freetype
    expat
    libxkbcommon
    wayland
    libGL
    libglvnd
    mesa
    vulkan-loader
    libpulseaudio
    alsa-lib
    linux-pam
  ];
in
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

  nativeBuildInputs = [ pkg-config makeBinaryWrapper ];
  buildInputs = libs;

  # wayland-client and wgpu's graphics backends are dlopen'ed, so their RPATH
  # is not consulted; give the wrapper an explicit search path.
  postFixup = ''
    wrapProgram $out/bin/amane-shell \
      --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath libs}
  '';

  doCheck = false;

  meta = {
    description = "A compact Wayland shell with an integrated sidebar, notifications, and tray";
    homepage = "https://github.com/daniedu/kak-shell";
    license = lib.licenses.mit;
    mainProgram = "amane-shell";
    platforms = [ "x86_64-linux" ];
  };
}

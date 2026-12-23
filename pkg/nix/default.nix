{
  lib,
  stdenv,
  rustPlatform,
  pkg-config,
  patchelf,
  desktop-file-utils,
  alsa-lib,
  dbus,
  libGL,
  libjack2,
  libx11,
  libxcb,
  libxcursor,
  libxkbcommon,
  pipewire,
  vulkan-loader,
  wayland,
}:

let
  root = ../..;
  runtime = [
    alsa-lib
    libjack2
    dbus
    libGL
    libx11
    libxcb
    libxcursor
    libxkbcommon
    pipewire.jack
    vulkan-loader
    wayland
  ];
in
rustPlatform.buildRustPackage {
  pname = "zestkeys";
  version = (lib.importTOML (root + "/Cargo.toml")).workspace.package.version;

  src = lib.fileset.toSource {
    inherit root;
    fileset = lib.fileset.unions [
      (root + "/Cargo.toml")
      (root + "/Cargo.lock")
      (root + "/bundler.toml")
      (root + "/crates")
      (root + "/images")
      (root + "/pkg/stage.sh")
      (root + "/LICENSE")
    ];
  };

  cargoLock.lockFile = root + "/Cargo.lock";
  cargoBuildFlags = [ "--workspace" ];

  nativeBuildInputs = [
    pkg-config
    patchelf
  ];
  buildInputs = runtime;
  nativeInstallCheckInputs = [ desktop-file-utils ];

  installPhase = ''
    runHook preInstall
    patchShebangs pkg/stage.sh
    pkg/stage.sh $out target/${stdenv.hostPlatform.rust.cargoShortTarget}/release
    install -Dm644 LICENSE $out/share/licenses/zestkeys/LICENSE
    runHook postInstall
  '';

  postFixup = ''
    find $out/bin $out/lib -type f -exec patchelf --add-rpath ${lib.makeLibraryPath runtime} {} \;
  '';

  doInstallCheck = true;
  installCheckPhase = ''
    test "$(ls $out/bin | wc -l)" = 12
    desktop-file-validate $out/share/applications/*.desktop
  '';

  meta = {
    description = "Physically modelled piano, organ, guitar, bass, strings, winds, drums, pad, scat singer, synth and SID instruments";
    homepage = "https://github.com/lemonxah/zestkeys";
    license = lib.licenses.mit;
    platforms = [ "x86_64-linux" ];
    mainProgram = "zestkeys";
  };
}

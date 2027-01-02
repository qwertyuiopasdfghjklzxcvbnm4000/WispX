{
  lib,
  rustPlatform,
  makeBinaryWrapper,
  makeDesktopItem,
  makeFontsConf,
  copyDesktopItems,
  pkg-config,
  alsa-lib,
  dejavu_fonts,
  fontconfig,
  libx11,
  libxcb,
  libxcursor,
  libxi,
  libxkbcommon,
  wayland,
  pipewire,
  pulseaudio,
  whisper-cpp,
}:
let
  engine = whisper-cpp.override {
    cudaSupport = false;
    rocmSupport = false;
    vulkanSupport = true;
  };
  manifest = lib.importTOML ../Cargo.toml;
  # APP_ID in src/platform/linux/mod.rs; portals find the desktop entry by it.
  appId = "io.github.qwertyuiopasdfghjklzxcvbnm4000.WispX";
  # Only ALSA is linked. These are opened by name at run time.
  dlopenLibraries = [
    fontconfig
    libx11
    libxcb
    libxcursor
    libxi
    libxkbcommon
    wayland
  ];
in
rustPlatform.buildRustPackage {
  pname = manifest.package.name;
  inherit (manifest.package) version;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.lock
      ../Cargo.toml
      ../LICENSE
      ../assets
      ../build.rs
      ../licenses
      ../src
      ../tests
    ];
  };
  cargoLock.lockFile = ../Cargo.lock;

  nativeBuildInputs = [
    copyDesktopItems
    makeBinaryWrapper
    pkg-config
  ];
  buildInputs = [ alsa-lib ];

  # Point desktop entries at the wrapper, and use the packaged one where it is installed.
  patches = [ ./desktop-entry.patch ];

  # The rpath is only added after the tests, and the sandbox has no fonts or font cache.
  preCheck = ''
    export LD_LIBRARY_PATH=${lib.makeLibraryPath dlopenLibraries}
    export FONTCONFIG_FILE=${makeFontsConf { fontDirectories = [ dejavu_fonts ]; }}
    export XDG_CACHE_HOME="$TMPDIR/xdg-cache"
  '';
  postCheck = ''
    unset LD_LIBRARY_PATH FONTCONFIG_FILE XDG_CACHE_HOME
  '';

  desktopItems = [
    (makeDesktopItem {
      name = appId;
      desktopName = "WispX";
      genericName = "Dictation";
      comment = "Hold a shortcut to dictate, privately on your computer";
      exec = "WispX";
      icon = appId;
      categories = [
        "Utility"
        "Accessibility"
      ];
      startupNotify = false;
    })
  ];

  # libexec keeps the process name WispX. The tools go last on PATH so installed ones win.
  postInstall = ''
    install -Dm644 assets/wispx.png $out/share/icons/hicolor/32x32/apps/${appId}.png
    $out/bin/WispX --export-licenses $out/share/licenses/wispx
    mkdir $out/libexec
    mv $out/bin/WispX $out/libexec/WispX
    mkdir $out/libexec/engine
    ln -s ${lib.getExe' engine "whisper-cli"} $out/libexec/engine/whisper-cli
    makeWrapper $out/libexec/WispX $out/bin/WispX \
      --suffix PATH : ${
        lib.makeBinPath [
          pulseaudio
          pipewire
        ]
      }
    ln -s WispX $out/bin/wispx
  '';

  # An rpath, unlike LD_LIBRARY_PATH, isn't inherited by the programs WispX starts.
  postFixup = ''
    patchelf --add-rpath ${lib.makeLibraryPath dlopenLibraries} $out/libexec/WispX
  '';

  meta = {
    inherit (manifest.package) description;
    license = lib.licenses.gpl3Plus;
    homepage = "https://github.com/qwertyuiopasdfghjklzxcvbnm4000/WispX";
    mainProgram = "WispX";
    platforms = lib.platforms.linux;
  };
}

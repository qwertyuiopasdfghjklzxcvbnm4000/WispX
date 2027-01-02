# License inventory

WispX is licensed under GPL-3.0-or-later. Every part and crate it includes can be combined with it.
`scripts/licenses.py` writes this file and `THIRD-PARTY.txt` from `Cargo.lock` and
`components.json`, and stops if a license isn't on its list of compatible ones.

Where a project offers a choice, **Used under** is the license WispX takes.

## Fonts, speech engine, models and other parts

| Part | Version | License | Used under | Where | Source |
| --- | --- | --- | --- | --- | --- |
| WispX icons, logo, sounds and screenshots | this release | GPL-3.0-or-later | GPL-3.0-or-later | Windows, Linux | assets/icons, assets/wispx.ico, assets/wispx.png, docs/images, src/audio/sounds.rs |
| Hanken Grotesk | 3.013 | OFL-1.1 | OFL-1.1 | Windows, Linux | https://github.com/marcologous/hanken-grotesk |
| Newsreader | 1.003 | OFL-1.1 | OFL-1.1 | Windows, Linux | https://github.com/productiontype/Newsreader |
| Iced-Icons.ttf | iced_graphics 0.14.0 | OFL-1.1 AND MIT | OFL-1.1 AND MIT | Windows, Linux | https://github.com/iced-rs/iced/blob/3997291f318a8bc06fa522f5579836fb3feb94df/graphics/fonts/Iced-Icons.ttf |
| Cantarell Regular | 0.05, sctk-adwaita 0.10.1 | OFL-1.1 | OFL-1.1 | Linux | https://github.com/PolyMeilex/sctk-adwaita |
| KDE blur protocol | wayland-protocols-plasma 0.3.12 | LGPL-2.1-or-later | LGPL-2.1-or-later | Linux | https://invent.kde.org/libraries/plasma-wayland-protocols |
| .NET random number generator | System.Random | MIT | MIT | Windows, Linux | https://github.com/dotnet/runtime |
| whisper.cpp and ggml | 1.9.5 | MIT | MIT | Speech engine | https://github.com/ggml-org/whisper.cpp/tree/v1.9.5 |
| tinyBLAS | whisper.cpp 1.9.5 | MIT | MIT | Speech engine | ggml/src/ggml-cpu/llamafile/sgemm.cpp |
| YaRN | whisper.cpp 1.9.5 | MIT | MIT | Speech engine | https://github.com/jquesnelle/yarn |
| Arm Optimized Routines | whisper.cpp 1.9.5 | MIT OR Apache-2.0 WITH LLVM-exception | MIT | Speech engine | https://github.com/ARM-software/optimized-routines |
| stb_vorbis | 1.22, whisper.cpp 1.9.5 | MIT OR Unlicense | MIT | Speech engine | https://github.com/nothings/stb |
| miniaudio | whisper.cpp 1.9.5 | MIT-0 OR Unlicense | MIT-0 | Speech engine | https://github.com/mackron/miniaudio |
| Vulkan-Headers and Vulkan-Hpp | Vulkan SDK 1.4.370.0 | MIT OR Apache-2.0 | MIT | Speech engine | https://github.com/KhronosGroup/Vulkan-Hpp |
| SPIRV-Headers | Vulkan SDK 1.4.370.0 | MIT | MIT | Speech engine | https://github.com/KhronosGroup/SPIRV-Headers |
| Rust standard library | 1.99.1 | MIT OR Apache-2.0 | MIT | Windows, Linux | https://github.com/rust-lang/rust/tree/1.99.1 |
| GCC runtime libraries (libgcc, libstdc++) | from the compiler used | GPL-3.0-or-later WITH GCC-exception-3.1 | GPL-3.0-or-later WITH GCC-exception-3.1 | Windows, Speech engine | https://gcc.gnu.org |
| mingw-w64 runtime and winpthreads | from the compiler used | ZPL-2.1 AND MIT AND BSD-3-Clause | ZPL-2.1 AND MIT AND BSD-3-Clause | Windows, Speech engine for Windows | https://www.mingw-w64.org |
| MCF Gthread | 2.5.2 | LGPL-3.0-or-later WITH GCC-exception-3.1 | LGPL-3.0-or-later WITH GCC-exception-3.1 | Speech engine for Windows, only when built with an MCF thread model MinGW | https://github.com/lhmouse/mcfgthread/tree/v2.5-ga.2 |
| Whisper models in GGML format | 5359861c739e955e79d9a303bcbc70fb988958b1 | MIT | MIT | Downloaded when you ask | https://huggingface.co/ggerganov/whisper.cpp |
| glslc and CMake | Vulkan SDK 1.4.370.0, CMake 3.31.9 | Apache-2.0 AND BSD-3-Clause | Apache-2.0 AND BSD-3-Clause | Build tools | https://github.com/google/shaderc, https://cmake.org |

- **WispX icons, logo, sounds and screenshots:** Made for WispX. The sounds are synthesized by the program.
- **Hanken Grotesk:** Regular, Medium and SemiBold, cut from the variable font in Google Fonts at weights 400, 500 and 600. Their internal names were changed. The license reserves no font name.
- **Newsreader:** Regular, cut from the variable font in Google Fonts at a text and a display optical size. Renamed Newsreader Text and Newsreader Display. The license reserves no font name.
- **Iced-Icons.ttf:** A Fontello export embedded by iced. Its arrows and check mark are Font Awesome 4 outlines by Dave Gandy, matched against Fontello's copy. The remaining glyph is iced's logo.
- **Cantarell Regular:** Embedded by sctk-adwaita as the fallback for window titles.
- **KDE blur protocol:** Copyright 2015 Martin Gräßlin and Marco Martin. winit compiles in the code generated from blur.xml, although the crate itself is labeled MIT. The full license is listed with the crate.
- **.NET random number generator:** src/audio/sounds.rs reimplements its seeded sequence for the sounds.
- **whisper.cpp and ggml:** A separate program that WispX starts. Releases include it. The Nix package uses the one from nixpkgs.
- **YaRN:** Adapted in ggml/src/ggml-cpu/ops.cpp.
- **Arm Optimized Routines:** Adapted in ggml/src/ggml-cpu/vec.h.
- **miniaudio:** Includes dr_wav, dr_flac and dr_mp3.
- **Vulkan-Headers and Vulkan-Hpp:** Headers compiled into the Vulkan backend. The Vulkan loader comes from the system.
- **Rust standard library:** Its own notices, including those of the code it contains, are in RUST-STD.html.
- **GCC runtime libraries (libgcc, libstdc++):** Linked statically. The GPL text is in LICENSE.
- **mingw-w64 runtime and winpthreads:** Linked statically into the Windows programs. The speech engine uses winpthreads or MCF Gthread, depending on the MinGW compiler's thread model.
- **MCF Gthread:** Linked statically into the speech engine inside WispX.exe when x86_64-w64-mingw32-g++ -v reports the thread model mcf, as the MinGW in nixpkgs does for local builds. Releases built by CI use a POSIX thread model MinGW, which links winpthreads and contains no MCF Gthread. The GPL text that the LGPL refers to is in LICENSE.
- **Whisper models in GGML format:** Tiny, Base, Base English, Small, Small English, Large Turbo and Large, trained and released by OpenAI under the MIT license and converted by whisper.cpp. WispX downloads the one you choose and doesn't include any. Models you import yourself have their own licenses.
- **glslc and CMake:** Used to build the speech engine. Not distributed.

## Supplied by your system

WispX uses these when they're installed and doesn't include them. The Nix package adds
PulseAudio's and PipeWire's tools from nixpkgs as separate packages.

| Part | License | Used for | Source |
| --- | --- | --- | --- |
| ALSA library | LGPL-2.1-or-later | Linux, linked to record and play sound | https://github.com/alsa-project/alsa-lib |
| GNU C library | LGPL-2.1-or-later | Linux, linked | https://sourceware.org/glibc |
| GCC runtime library (libgcc_s) | GPL-3.0-or-later WITH GCC-exception-3.1 | Linux, linked | https://gcc.gnu.org |
| Wayland | MIT | Linux, loaded for windows and the pill on Wayland | https://gitlab.freedesktop.org/wayland/wayland |
| libX11, libxcb, libXcursor and libXi | MIT AND X11 AND HPND-sell-variant AND MIT-open-group | Linux, loaded for windows and shortcuts on X11 | https://gitlab.freedesktop.org/xorg/lib |
| libxkbcommon | MIT AND ISC AND X11 AND HPND AND HPND-sell-variant AND MIT-open-group | Linux, loaded for keyboard layouts | https://github.com/xkbcommon/libxkbcommon |
| fontconfig | HPND-sell-variant AND MIT | Linux, loaded to find fonts | https://gitlab.freedesktop.org/fontconfig/fontconfig |
| Vulkan loader | Apache-2.0 | Speech engine, linked to use the graphics card. The Vulkan driver it opens has its own license | https://github.com/KhronosGroup/Vulkan-Loader |
| PulseAudio (sound server, pactl, parec and pacat) | LGPL-2.1-or-later | Linux, run for Listen, lowering other audio and sounds. The server can be PipeWire instead | https://gitlab.freedesktop.org/pulseaudio/pulseaudio |
| PipeWire (pipewire-pulse and pw-cli) | MIT | Linux, the sound server when PulseAudio isn't, and pw-cli for lowering other audio | https://gitlab.freedesktop.org/pipewire/pipewire |
| XDG Desktop Portal and the desktop's own portal | LGPL-2.1-or-later | Linux, asked over D-Bus for shortcuts, typing and choosing files. Each desktop's portal has its own license | https://github.com/flatpak/xdg-desktop-portal |
| D-Bus message bus | AFL-2.1 OR GPL-2.0-or-later | Linux, connects WispX to the desktop services listed here | https://gitlab.freedesktop.org/dbus/dbus |
| AT-SPI | LGPL-2.1-or-later | Linux, asked over D-Bus for text near the cursor when you allow it | https://gitlab.gnome.org/GNOME/at-spi2-core |
| KWin and System Settings | GPL-2.0-or-later | Plasma, asked over D-Bus about windows, and run to change shortcuts | https://invent.kde.org/plasma |
| xdg-utils (xdg-open) | MIT | Linux, run to open folders | https://gitlab.freedesktop.org/xdg/xdg-utils |
| KDialog | GPL-2.0-or-later | Linux, run to choose files when no portal answers | https://invent.kde.org/utilities/kdialog |
| Zenity | LGPL-2.0-or-later | Linux, run to choose files when no portal answers and KDialog is missing | https://gitlab.gnome.org/GNOME/zenity |
| Windows system libraries, Explorer and PowerShell | Proprietary | Windows. System Libraries under section 1 of the GPL, and separate programs | https://www.microsoft.com/windows |

## Rust crates (522)

Every crate in `Cargo.lock`. Cargo locks crates for systems and options WispX doesn't
build, and those are marked **Not built**.

- Linux and Windows: 190
- Linux: 92
- Windows: 19
- Build only: 38
- Not built: 183

| Crate | Version | License | Used under | Built for |
| --- | --- | --- | --- | --- |
| [ab_glyph](https://crates.io/crates/ab_glyph/0.2.32) | 0.2.32 | Apache-2.0 | Apache-2.0 | Linux |
| [ab_glyph_rasterizer](https://crates.io/crates/ab_glyph_rasterizer/0.1.10) | 0.1.10 | Apache-2.0 | Apache-2.0 | Linux |
| [adler2](https://crates.io/crates/adler2/2.0.1) | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | MIT | Linux and Windows |
| [ahash](https://crates.io/crates/ahash/0.8.12) | 0.8.12 | MIT OR Apache-2.0 | MIT | Linux |
| [alsa](https://crates.io/crates/alsa/0.9.1) | 0.9.1 | Apache-2.0/MIT | MIT | Linux |
| [alsa-sys](https://crates.io/crates/alsa-sys/0.3.1) | 0.3.1 | MIT | MIT | Linux |
| [android-activity](https://crates.io/crates/android-activity/0.6.1) | 0.6.1 | MIT OR Apache-2.0 | MIT | Not built |
| [android-build](https://crates.io/crates/android-build/0.1.4) | 0.1.4 | MIT | MIT | Build only |
| [android-properties](https://crates.io/crates/android-properties/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [arboard](https://crates.io/crates/arboard/3.7.0) | 3.7.0 | MIT OR Apache-2.0 | MIT | Linux |
| [arc-swap](https://crates.io/crates/arc-swap/1.9.4) | 1.9.4 | MIT OR Apache-2.0 | MIT | Linux |
| [arrayref](https://crates.io/crates/arrayref/0.3.9) | 0.3.9 | BSD-2-Clause | BSD-2-Clause | Linux and Windows |
| [arrayvec](https://crates.io/crates/arrayvec/0.7.8) | 0.7.8 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [as-raw-xcb-connection](https://crates.io/crates/as-raw-xcb-connection/1.0.1) | 1.0.1 | MIT OR Apache-2.0 | MIT | Linux |
| [ashpd](https://crates.io/crates/ashpd/0.13.13) | 0.13.13 | MIT | MIT | Linux |
| [async-broadcast](https://crates.io/crates/async-broadcast/0.7.2) | 0.7.2 | MIT OR Apache-2.0 | MIT | Linux |
| [async-channel](https://crates.io/crates/async-channel/2.5.0) | 2.5.0 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [async-executor](https://crates.io/crates/async-executor/1.14.1) | 1.14.1 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [async-fs](https://crates.io/crates/async-fs/2.3.0) | 2.3.0 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [async-io](https://crates.io/crates/async-io/2.6.0) | 2.6.0 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [async-lock](https://crates.io/crates/async-lock/3.5.0) | 3.5.0 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [async-net](https://crates.io/crates/async-net/2.0.0) | 2.0.0 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [async-process](https://crates.io/crates/async-process/2.5.0) | 2.5.0 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [async-recursion](https://crates.io/crates/async-recursion/1.2.0) | 1.2.0 | MIT OR Apache-2.0 | MIT | Build only |
| [async-signal](https://crates.io/crates/async-signal/0.2.14) | 0.2.14 | Apache-2.0 OR MIT | MIT | Linux |
| [async-task](https://crates.io/crates/async-task/4.7.1) | 4.7.1 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [async-trait](https://crates.io/crates/async-trait/0.1.92) | 0.1.92 | MIT OR Apache-2.0 | MIT | Build only |
| [atomic-waker](https://crates.io/crates/atomic-waker/1.1.2) | 1.1.2 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [autocfg](https://crates.io/crates/autocfg/1.5.1) | 1.5.1 | Apache-2.0 OR MIT | MIT | Build only |
| [base64](https://crates.io/crates/base64/0.22.1) | 0.22.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [base64](https://crates.io/crates/base64/0.23.1) | 0.23.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [bit-set](https://crates.io/crates/bit-set/0.8.0) | 0.8.0 | Apache-2.0 OR MIT | MIT | Not built |
| [bit-vec](https://crates.io/crates/bit-vec/0.8.0) | 0.8.0 | Apache-2.0 OR MIT | MIT | Not built |
| [bitflags](https://crates.io/crates/bitflags/1.3.2) | 1.3.2 | MIT/Apache-2.0 | MIT | Linux and Windows |
| [bitflags](https://crates.io/crates/bitflags/2.13.2) | 2.13.2 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [block-buffer](https://crates.io/crates/block-buffer/0.12.3) | 0.12.3 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [block2](https://crates.io/crates/block2/0.5.1) | 0.5.1 | MIT | MIT | Not built |
| [block2](https://crates.io/crates/block2/0.6.2) | 0.6.2 | MIT | MIT | Not built |
| [blocking](https://crates.io/crates/blocking/1.7.0) | 1.7.0 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [bumpalo](https://crates.io/crates/bumpalo/3.20.3) | 3.20.3 | MIT OR Apache-2.0 | MIT | Not built |
| [bytemuck](https://crates.io/crates/bytemuck/1.25.2) | 1.25.2 | Zlib OR Apache-2.0 OR MIT | MIT | Linux and Windows |
| [bytemuck_derive](https://crates.io/crates/bytemuck_derive/1.12.1) | 1.12.1 | Zlib OR Apache-2.0 OR MIT | MIT | Build only |
| [byteorder-lite](https://crates.io/crates/byteorder-lite/0.1.0) | 0.1.0 | Unlicense OR MIT | MIT | Linux and Windows |
| [bytes](https://crates.io/crates/bytes/1.12.1) | 1.12.1 | MIT | MIT | Linux and Windows |
| [calloop](https://crates.io/crates/calloop/0.13.0) | 0.13.0 | MIT | MIT | Linux |
| [calloop](https://crates.io/crates/calloop/0.14.5) | 0.14.5 | MIT | MIT | Linux |
| [calloop-wayland-source](https://crates.io/crates/calloop-wayland-source/0.3.0) | 0.3.0 | MIT | MIT | Linux |
| [calloop-wayland-source](https://crates.io/crates/calloop-wayland-source/0.4.2) | 0.4.2 | MIT | MIT | Linux |
| [cc](https://crates.io/crates/cc/1.11.1) | 1.11.1 | MIT OR Apache-2.0 | MIT | Build only |
| [cesu8](https://crates.io/crates/cesu8/1.1.0) | 1.1.0 | Apache-2.0/MIT | MIT | Not built |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.5) | 1.0.5 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [cfg_aliases](https://crates.io/crates/cfg_aliases/0.2.2) | 0.2.2 | MIT | MIT | Build only |
| [clipboard-win](https://crates.io/crates/clipboard-win/5.4.3) | 5.4.3 | BSL-1.0 | BSL-1.0 | Windows |
| [clipboard_macos](https://crates.io/crates/clipboard_macos/0.1.1) | 0.1.1 | Apache-2.0 | Apache-2.0 | Not built |
| [clipboard_wayland](https://crates.io/crates/clipboard_wayland/0.2.2) | 0.2.2 | Apache-2.0 | Apache-2.0 | Linux |
| [clipboard_x11](https://crates.io/crates/clipboard_x11/0.4.3) | 0.4.3 | MIT | MIT | Linux |
| [codespan-reporting](https://crates.io/crates/codespan-reporting/0.12.0) | 0.12.0 | Apache-2.0 | Apache-2.0 | Not built |
| [color_quant](https://crates.io/crates/color_quant/1.1.0) | 1.1.0 | MIT | MIT | Linux and Windows |
| [combine](https://crates.io/crates/combine/4.6.9) | 4.6.9 | MIT | MIT | Not built |
| [concurrent-queue](https://crates.io/crates/concurrent-queue/2.5.0) | 2.5.0 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [const-oid](https://crates.io/crates/const-oid/0.10.3) | 0.10.3 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [cookie](https://crates.io/crates/cookie/0.18.2) | 0.18.2 | MIT OR Apache-2.0 | MIT | Not built |
| [cookie_store](https://crates.io/crates/cookie_store/0.22.1) | 0.22.1 | MIT OR Apache-2.0 | MIT | Not built |
| [core-foundation](https://crates.io/crates/core-foundation/0.10.1) | 0.10.1 | MIT OR Apache-2.0 | MIT | Not built |
| [core-foundation](https://crates.io/crates/core-foundation/0.9.4) | 0.9.4 | MIT OR Apache-2.0 | MIT | Not built |
| [core-foundation-sys](https://crates.io/crates/core-foundation-sys/0.8.7) | 0.8.7 | MIT OR Apache-2.0 | MIT | Not built |
| [core-graphics](https://crates.io/crates/core-graphics/0.23.2) | 0.23.2 | MIT OR Apache-2.0 | MIT | Not built |
| [core-graphics-types](https://crates.io/crates/core-graphics-types/0.1.3) | 0.1.3 | MIT OR Apache-2.0 | MIT | Not built |
| [core_maths](https://crates.io/crates/core_maths/0.1.1) | 0.1.1 | MIT | MIT | Linux and Windows |
| [coreaudio-rs](https://crates.io/crates/coreaudio-rs/0.13.0) | 0.13.0 | MIT/Apache-2.0 | MIT | Not built |
| [cosmic-text](https://crates.io/crates/cosmic-text/0.15.0) | 0.15.0 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [cpal](https://crates.io/crates/cpal/0.16.0) | 0.16.0 | Apache-2.0 | Apache-2.0 | Linux and Windows |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.3.2) | 0.3.2 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [crc32fast](https://crates.io/crates/crc32fast/1.5.4) | 1.5.4 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [crossbeam-queue](https://crates.io/crates/crossbeam-queue/0.3.14) | 0.3.14 | MIT OR Apache-2.0 | MIT | Linux |
| [crossbeam-utils](https://crates.io/crates/crossbeam-utils/0.8.23) | 0.8.23 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [crunchy](https://crates.io/crates/crunchy/0.2.4) | 0.2.4 | MIT | MIT | Not built |
| [cryoglyph](https://crates.io/crates/cryoglyph/0.1.0) | 0.1.0 | MIT OR Apache-2.0 OR Zlib | MIT | Not built |
| [crypto-common](https://crates.io/crates/crypto-common/0.2.2) | 0.2.2 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [ctor](https://crates.io/crates/ctor/0.10.1) | 0.10.1 | Apache-2.0 OR MIT | MIT | Linux |
| [cursor-icon](https://crates.io/crates/cursor-icon/1.2.0) | 1.2.0 | MIT OR Apache-2.0 OR Zlib | MIT | Linux and Windows |
| [dasp_sample](https://crates.io/crates/dasp_sample/0.11.0) | 0.11.0 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [data-url](https://crates.io/crates/data-url/0.3.2) | 0.3.2 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [deranged](https://crates.io/crates/deranged/0.5.9) | 0.5.9 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [digest](https://crates.io/crates/digest/0.11.3) | 0.11.3 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [dispatch](https://crates.io/crates/dispatch/0.2.0) | 0.2.0 | MIT | MIT | Not built |
| [dispatch2](https://crates.io/crates/dispatch2/0.3.1) | 0.3.1 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [displaydoc](https://crates.io/crates/displaydoc/0.2.7) | 0.2.7 | MIT OR Apache-2.0 | MIT | Not built |
| [dlib](https://crates.io/crates/dlib/0.5.3) | 0.5.3 | MIT | MIT | Linux |
| [document-features](https://crates.io/crates/document-features/0.2.12) | 0.2.12 | MIT OR Apache-2.0 | MIT | Not built |
| [downcast-rs](https://crates.io/crates/downcast-rs/1.2.1) | 1.2.1 | MIT/Apache-2.0 | MIT | Linux |
| [dpi](https://crates.io/crates/dpi/0.1.2) | 0.1.2 | Apache-2.0 AND MIT | Apache-2.0 AND MIT | Linux and Windows |
| [dtor](https://crates.io/crates/dtor/0.8.1) | 0.8.1 | Apache-2.0 OR MIT | MIT | Not built |
| [embed-resource](https://crates.io/crates/embed-resource/3.0.12) | 3.0.12 | MIT | MIT | Build only |
| [endi](https://crates.io/crates/endi/1.1.1) | 1.1.1 | MIT | MIT | Linux |
| [enumflags2](https://crates.io/crates/enumflags2/0.7.12) | 0.7.12 | MIT OR Apache-2.0 | MIT | Linux |
| [enumflags2_derive](https://crates.io/crates/enumflags2_derive/0.7.12) | 0.7.12 | MIT OR Apache-2.0 | MIT | Build only |
| [equivalent](https://crates.io/crates/equivalent/1.0.3) | 1.0.3 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [errno](https://crates.io/crates/errno/0.3.14) | 0.3.14 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [error-code](https://crates.io/crates/error-code/3.4.0) | 3.4.0 | BSL-1.0 | BSL-1.0 | Windows |
| [etagere](https://crates.io/crates/etagere/0.2.15) | 0.2.15 | MIT/Apache-2.0 | MIT | Not built |
| [euclid](https://crates.io/crates/euclid/0.22.14) | 0.22.14 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [event-listener](https://crates.io/crates/event-listener/5.4.2) | 5.4.2 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [event-listener-strategy](https://crates.io/crates/event-listener-strategy/0.5.4) | 0.5.4 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [fastrand](https://crates.io/crates/fastrand/2.5.0) | 2.5.0 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [fdeflate](https://crates.io/crates/fdeflate/0.3.7) | 0.3.7 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools/0.1.15) | 0.1.15 | MIT OR Apache-2.0 | MIT | Build only |
| [fixedbitset](https://crates.io/crates/fixedbitset/0.5.7) | 0.5.7 | MIT OR Apache-2.0 | MIT | Linux |
| [flate2](https://crates.io/crates/flate2/1.1.11) | 1.1.11 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [float-cmp](https://crates.io/crates/float-cmp/0.9.0) | 0.9.0 | MIT | MIT | Linux and Windows |
| [float_next_after](https://crates.io/crates/float_next_after/1.0.0) | 1.0.0 | MIT | MIT | Not built |
| [foldhash](https://crates.io/crates/foldhash/0.1.5) | 0.1.5 | Zlib | Zlib | Linux |
| [foldhash](https://crates.io/crates/foldhash/0.2.0) | 0.2.0 | Zlib | Zlib | Linux and Windows |
| [font-types](https://crates.io/crates/font-types/0.10.1) | 0.10.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [font-types](https://crates.io/crates/font-types/0.12.7) | 0.12.7 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [fontconfig-parser](https://crates.io/crates/fontconfig-parser/0.5.9) | 0.5.9 | MIT | MIT | Linux |
| [fontdb](https://crates.io/crates/fontdb/0.23.0) | 0.23.0 | MIT | MIT | Linux and Windows |
| [fontique](https://crates.io/crates/fontique/0.11.1) | 0.11.1 | Apache-2.0 OR MIT | MIT | Linux |
| [foreign-types](https://crates.io/crates/foreign-types/0.5.0) | 0.5.0 | MIT/Apache-2.0 | MIT | Not built |
| [foreign-types-macros](https://crates.io/crates/foreign-types-macros/0.2.4) | 0.2.4 | MIT/Apache-2.0 | MIT | Not built |
| [foreign-types-shared](https://crates.io/crates/foreign-types-shared/0.3.1) | 0.3.1 | MIT/Apache-2.0 | MIT | Not built |
| [form_urlencoded](https://crates.io/crates/form_urlencoded/1.2.2) | 1.2.2 | MIT OR Apache-2.0 | MIT | Not built |
| [fs4](https://crates.io/crates/fs4/0.13.1) | 0.13.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [futures](https://crates.io/crates/futures/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [futures-channel](https://crates.io/crates/futures-channel/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [futures-core](https://crates.io/crates/futures-core/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [futures-executor](https://crates.io/crates/futures-executor/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | MIT | Not built |
| [futures-io](https://crates.io/crates/futures-io/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [futures-lite](https://crates.io/crates/futures-lite/2.6.1) | 2.6.1 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [futures-macro](https://crates.io/crates/futures-macro/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | MIT | Build only |
| [futures-sink](https://crates.io/crates/futures-sink/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [futures-task](https://crates.io/crates/futures-task/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [futures-util](https://crates.io/crates/futures-util/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [gethostname](https://crates.io/crates/gethostname/1.1.0) | 1.1.0 | Apache-2.0 | Apache-2.0 | Linux |
| [getrandom](https://crates.io/crates/getrandom/0.2.17) | 0.2.17 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [getrandom](https://crates.io/crates/getrandom/0.3.4) | 0.3.4 | MIT OR Apache-2.0 | MIT | Linux |
| [getrandom](https://crates.io/crates/getrandom/0.4.3) | 0.4.3 | MIT OR Apache-2.0 | MIT | Linux |
| [gif](https://crates.io/crates/gif/0.13.3) | 0.13.3 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [glam](https://crates.io/crates/glam/0.25.0) | 0.25.0 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [guillotiere](https://crates.io/crates/guillotiere/0.6.2) | 0.6.2 | MIT/Apache-2.0 | MIT | Not built |
| [half](https://crates.io/crates/half/2.7.1) | 2.7.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [harfrust](https://crates.io/crates/harfrust/0.3.2) | 0.3.2 | MIT | MIT | Linux and Windows |
| [hashbrown](https://crates.io/crates/hashbrown/0.15.5) | 0.15.5 | MIT OR Apache-2.0 | MIT | Linux |
| [hashbrown](https://crates.io/crates/hashbrown/0.16.1) | 0.16.1 | MIT OR Apache-2.0 | MIT | Not built |
| [hashbrown](https://crates.io/crates/hashbrown/0.17.1) | 0.17.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [hermit-abi](https://crates.io/crates/hermit-abi/0.5.3) | 0.5.3 | MIT OR Apache-2.0 | MIT | Not built |
| [hex](https://crates.io/crates/hex/0.4.3) | 0.4.3 | MIT OR Apache-2.0 | MIT | Linux |
| [hexf-parse](https://crates.io/crates/hexf-parse/0.2.1) | 0.2.1 | CC0-1.0 | CC0-1.0 | Not built |
| [hound](https://crates.io/crates/hound/3.5.1) | 3.5.1 | Apache-2.0 | Apache-2.0 | Linux and Windows |
| [http](https://crates.io/crates/http/1.5.0) | 1.5.0 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [httparse](https://crates.io/crates/httparse/1.10.1) | 1.10.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [httpdate](https://crates.io/crates/httpdate/1.0.3) | 1.0.3 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [hybrid-array](https://crates.io/crates/hybrid-array/0.4.16) | 0.4.16 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [iced](https://crates.io/crates/iced/0.14.0) | 0.14.0 | MIT | MIT | Linux and Windows |
| [iced_core](https://crates.io/crates/iced_core/0.14.0) | 0.14.0 | MIT | MIT | Linux and Windows |
| [iced_debug](https://crates.io/crates/iced_debug/0.14.0) | 0.14.0 | MIT | MIT | Linux and Windows |
| [iced_futures](https://crates.io/crates/iced_futures/0.14.0) | 0.14.0 | MIT | MIT | Linux and Windows |
| [iced_graphics](https://crates.io/crates/iced_graphics/0.14.0) | 0.14.0 | MIT | MIT | Linux and Windows |
| [iced_program](https://crates.io/crates/iced_program/0.14.0) | 0.14.0 | MIT | MIT | Linux and Windows |
| [iced_renderer](https://crates.io/crates/iced_renderer/0.14.0) | 0.14.0 | MIT | MIT | Linux and Windows |
| [iced_runtime](https://crates.io/crates/iced_runtime/0.14.0) | 0.14.0 | MIT | MIT | Linux and Windows |
| [iced_tiny_skia](https://crates.io/crates/iced_tiny_skia/0.14.1) | 0.14.1 | MIT | MIT | Linux and Windows |
| [iced_wgpu](https://crates.io/crates/iced_wgpu/0.14.0) | 0.14.0 | MIT | MIT | Not built |
| [iced_widget](https://crates.io/crates/iced_widget/0.14.2) | 0.14.2 | MIT | MIT | Linux and Windows |
| [iced_winit](https://crates.io/crates/iced_winit/0.14.1) | 0.14.1 | MIT | MIT | Linux and Windows |
| [icu_collections](https://crates.io/crates/icu_collections/2.4.0) | 2.4.0 | Unicode-3.0 | Unicode-3.0 | Not built |
| [icu_locale_core](https://crates.io/crates/icu_locale_core/2.4.0) | 2.4.0 | Unicode-3.0 | Unicode-3.0 | Not built |
| [icu_normalizer](https://crates.io/crates/icu_normalizer/2.4.0) | 2.4.0 | Unicode-3.0 | Unicode-3.0 | Not built |
| [icu_normalizer_data](https://crates.io/crates/icu_normalizer_data/2.4.0) | 2.4.0 | Unicode-3.0 | Unicode-3.0 | Not built |
| [icu_properties](https://crates.io/crates/icu_properties/2.4.0) | 2.4.0 | Unicode-3.0 | Unicode-3.0 | Not built |
| [icu_properties_data](https://crates.io/crates/icu_properties_data/2.4.0) | 2.4.0 | Unicode-3.0 | Unicode-3.0 | Not built |
| [icu_provider](https://crates.io/crates/icu_provider/2.4.0) | 2.4.0 | Unicode-3.0 | Unicode-3.0 | Not built |
| [idna](https://crates.io/crates/idna/1.1.0) | 1.1.0 | MIT OR Apache-2.0 | MIT | Not built |
| [idna_adapter](https://crates.io/crates/idna_adapter/1.2.2) | 1.2.2 | Apache-2.0 OR MIT | MIT | Not built |
| [image](https://crates.io/crates/image/0.25.10) | 0.25.10 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [image-webp](https://crates.io/crates/image-webp/0.2.4) | 0.2.4 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [imagesize](https://crates.io/crates/imagesize/0.13.0) | 0.13.0 | MIT | MIT | Linux and Windows |
| [indexmap](https://crates.io/crates/indexmap/2.14.2) | 2.14.2 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [itoa](https://crates.io/crates/itoa/1.0.18) | 1.0.18 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [jni](https://crates.io/crates/jni/0.21.1) | 0.21.1 | MIT/Apache-2.0 | MIT | Not built |
| [jni](https://crates.io/crates/jni/0.22.4) | 0.22.4 | MIT OR Apache-2.0 | MIT | Not built |
| [jni-macros](https://crates.io/crates/jni-macros/0.22.4) | 0.22.4 | MIT OR Apache-2.0 | MIT | Not built |
| [jni-sys](https://crates.io/crates/jni-sys/0.3.1) | 0.3.1 | MIT OR Apache-2.0 | MIT | Not built |
| [jni-sys](https://crates.io/crates/jni-sys/0.4.1) | 0.4.1 | MIT OR Apache-2.0 | MIT | Not built |
| [jni-sys-macros](https://crates.io/crates/jni-sys-macros/0.4.1) | 0.4.1 | MIT OR Apache-2.0 | MIT | Not built |
| [jobserver](https://crates.io/crates/jobserver/0.1.35) | 0.1.35 | MIT OR Apache-2.0 | MIT | Not built |
| [js-sys](https://crates.io/crates/js-sys/0.3.107) | 0.3.107 | MIT OR Apache-2.0 | MIT | Not built |
| [kamadak-exif](https://crates.io/crates/kamadak-exif/0.6.2) | 0.6.2 | BSD-2-Clause | BSD-2-Clause | Linux and Windows |
| [ksni](https://crates.io/crates/ksni/0.3.7) | 0.3.7 | Unlicense | Unlicense | Linux |
| [kurbo](https://crates.io/crates/kurbo/0.10.4) | 0.10.4 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [kurbo](https://crates.io/crates/kurbo/0.11.3) | 0.11.3 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [libc](https://crates.io/crates/libc/0.2.191) | 0.2.191 | MIT OR Apache-2.0 | MIT | Linux |
| [libloading](https://crates.io/crates/libloading/0.8.9) | 0.8.9 | ISC | ISC | Linux |
| [libm](https://crates.io/crates/libm/0.2.16) | 0.2.16 | MIT | MIT | Linux and Windows |
| [libredox](https://crates.io/crates/libredox/0.1.25) | 0.1.25 | MIT | MIT | Not built |
| [lilt](https://crates.io/crates/lilt/0.8.2) | 0.8.2 | MIT | MIT | Linux and Windows |
| [linebender_resource_handle](https://crates.io/crates/linebender_resource_handle/0.1.1) | 0.1.1 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.12.1) | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | MIT | Linux |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.4.15) | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | MIT | Linux |
| [litemap](https://crates.io/crates/litemap/0.8.3) | 0.8.3 | Unicode-3.0 | Unicode-3.0 | Not built |
| [litrs](https://crates.io/crates/litrs/1.0.1) | 1.0.1 | MIT OR Apache-2.0 | MIT | Not built |
| [lock_api](https://crates.io/crates/lock_api/0.4.14) | 0.4.14 | MIT OR Apache-2.0 | MIT | Linux |
| [log](https://crates.io/crates/log/0.4.35) | 0.4.35 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [lru](https://crates.io/crates/lru/0.16.4) | 0.16.4 | MIT | MIT | Not built |
| [lyon](https://crates.io/crates/lyon/1.0.19) | 1.0.19 | MIT OR Apache-2.0 | MIT | Not built |
| [lyon_algorithms](https://crates.io/crates/lyon_algorithms/1.0.22) | 1.0.22 | MIT OR Apache-2.0 | MIT | Not built |
| [lyon_geom](https://crates.io/crates/lyon_geom/1.0.20) | 1.0.20 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [lyon_path](https://crates.io/crates/lyon_path/1.0.19) | 1.0.19 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [lyon_tessellation](https://crates.io/crates/lyon_tessellation/1.0.23) | 1.0.23 | MIT OR Apache-2.0 | MIT | Not built |
| [mach2](https://crates.io/crates/mach2/0.4.3) | 0.4.3 | BSD-2-Clause OR MIT OR Apache-2.0 | MIT | Not built |
| [memchr](https://crates.io/crates/memchr/2.8.3) | 2.8.3 | Unlicense OR MIT | MIT | Linux and Windows |
| [memmap2](https://crates.io/crates/memmap2/0.9.12) | 0.9.12 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [memoffset](https://crates.io/crates/memoffset/0.9.1) | 0.9.1 | MIT | MIT | Not built |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.8.9) | 0.8.9 | MIT OR Zlib OR Apache-2.0 | MIT | Linux and Windows |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.9.1) | 0.9.1 | MIT OR Zlib OR Apache-2.0 | MIT | Linux and Windows |
| [moxcms](https://crates.io/crates/moxcms/0.8.1) | 0.8.1 | BSD-3-Clause OR Apache-2.0 | Apache-2.0 | Linux and Windows |
| [mundy](https://crates.io/crates/mundy/0.2.3) | 0.2.3 | Apache-2.0 | Apache-2.0 | Linux |
| [mutate_once](https://crates.io/crates/mutate_once/0.1.2) | 0.1.2 | BSD-2-Clause | BSD-2-Clause | Linux and Windows |
| [naga](https://crates.io/crates/naga/27.0.3) | 27.0.3 | MIT OR Apache-2.0 | MIT | Not built |
| [ndk](https://crates.io/crates/ndk/0.9.0) | 0.9.0 | MIT OR Apache-2.0 | MIT | Not built |
| [ndk-context](https://crates.io/crates/ndk-context/0.1.1) | 0.1.1 | MIT OR Apache-2.0 | MIT | Not built |
| [ndk-sys](https://crates.io/crates/ndk-sys/0.6.0+11769913) | 0.6.0+11769913 | MIT OR Apache-2.0 | MIT | Not built |
| [nom](https://crates.io/crates/nom/8.0.0) | 8.0.0 | MIT | MIT | Linux |
| [num-conv](https://crates.io/crates/num-conv/0.2.2) | 0.2.2 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [num-derive](https://crates.io/crates/num-derive/0.4.2) | 0.4.2 | MIT OR Apache-2.0 | MIT | Not built |
| [num-traits](https://crates.io/crates/num-traits/0.2.19) | 0.2.19 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [num_enum](https://crates.io/crates/num_enum/0.7.6) | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | MIT | Not built |
| [num_enum_derive](https://crates.io/crates/num_enum_derive/0.7.6) | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | MIT | Not built |
| [num_threads](https://crates.io/crates/num_threads/0.1.8) | 0.1.8 | MIT OR Apache-2.0 | MIT | Linux |
| [objc-sys](https://crates.io/crates/objc-sys/0.3.5) | 0.3.5 | MIT | MIT | Not built |
| [objc2](https://crates.io/crates/objc2/0.5.3) | 0.5.3 | MIT | MIT | Not built |
| [objc2](https://crates.io/crates/objc2/0.6.5) | 0.6.5 | MIT | MIT | Not built |
| [objc2-app-kit](https://crates.io/crates/objc2-app-kit/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-app-kit](https://crates.io/crates/objc2-app-kit/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-audio-toolbox](https://crates.io/crates/objc2-audio-toolbox/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-cloud-kit](https://crates.io/crates/objc2-cloud-kit/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-cloud-kit](https://crates.io/crates/objc2-cloud-kit/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-contacts](https://crates.io/crates/objc2-contacts/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-core-audio](https://crates.io/crates/objc2-core-audio/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-core-audio-types](https://crates.io/crates/objc2-core-audio-types/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-core-data](https://crates.io/crates/objc2-core-data/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-core-data](https://crates.io/crates/objc2-core-data/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-core-foundation](https://crates.io/crates/objc2-core-foundation/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-core-graphics](https://crates.io/crates/objc2-core-graphics/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-core-image](https://crates.io/crates/objc2-core-image/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-core-image](https://crates.io/crates/objc2-core-image/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-core-location](https://crates.io/crates/objc2-core-location/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-core-text](https://crates.io/crates/objc2-core-text/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-core-video](https://crates.io/crates/objc2-core-video/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-encode](https://crates.io/crates/objc2-encode/4.1.0) | 4.1.0 | MIT | MIT | Not built |
| [objc2-foundation](https://crates.io/crates/objc2-foundation/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-foundation](https://crates.io/crates/objc2-foundation/0.3.2) | 0.3.2 | MIT | MIT | Not built |
| [objc2-io-surface](https://crates.io/crates/objc2-io-surface/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-link-presentation](https://crates.io/crates/objc2-link-presentation/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-metal](https://crates.io/crates/objc2-metal/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-quartz-core](https://crates.io/crates/objc2-quartz-core/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-quartz-core](https://crates.io/crates/objc2-quartz-core/0.3.2) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | MIT | Not built |
| [objc2-symbols](https://crates.io/crates/objc2-symbols/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-ui-kit](https://crates.io/crates/objc2-ui-kit/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-uniform-type-identifiers](https://crates.io/crates/objc2-uniform-type-identifiers/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [objc2-user-notifications](https://crates.io/crates/objc2-user-notifications/0.2.2) | 0.2.2 | MIT | MIT | Not built |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [openssl-probe](https://crates.io/crates/openssl-probe/0.2.2) | 0.2.2 | MIT OR Apache-2.0 | MIT | Linux |
| [opus-rs](https://crates.io/crates/opus-rs/0.1.41) | 0.1.41 | BSD-3-Clause | BSD-3-Clause | Linux and Windows |
| [orbclient](https://crates.io/crates/orbclient/0.3.55) | 0.3.55 | MIT | MIT | Not built |
| [ordered-stream](https://crates.io/crates/ordered-stream/0.2.0) | 0.2.0 | MIT OR Apache-2.0 | MIT | Linux |
| [os_pipe](https://crates.io/crates/os_pipe/1.2.3) | 1.2.3 | MIT | MIT | Linux |
| [owned_ttf_parser](https://crates.io/crates/owned_ttf_parser/0.25.1) | 0.25.1 | Apache-2.0 | Apache-2.0 | Linux |
| [parking](https://crates.io/crates/parking/2.2.1) | 2.2.1 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [parking_lot](https://crates.io/crates/parking_lot/0.12.5) | 0.12.5 | MIT OR Apache-2.0 | MIT | Linux |
| [parking_lot_core](https://crates.io/crates/parking_lot_core/0.9.12) | 0.9.12 | MIT OR Apache-2.0 | MIT | Linux |
| [parlance](https://crates.io/crates/parlance/0.1.1) | 0.1.1 | Apache-2.0 OR MIT | MIT | Linux |
| [pastey](https://crates.io/crates/pastey/0.2.3) | 0.2.3 | MIT OR Apache-2.0 | MIT | Build only |
| [percent-encoding](https://crates.io/crates/percent-encoding/2.3.2) | 2.3.2 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [petgraph](https://crates.io/crates/petgraph/0.8.3) | 0.8.3 | MIT OR Apache-2.0 | MIT | Linux |
| [pico-args](https://crates.io/crates/pico-args/0.5.0) | 0.5.0 | MIT | MIT | Linux and Windows |
| [pin-project](https://crates.io/crates/pin-project/1.1.13) | 1.1.13 | Apache-2.0 OR MIT | MIT | Not built |
| [pin-project-internal](https://crates.io/crates/pin-project-internal/1.1.13) | 1.1.13 | Apache-2.0 OR MIT | MIT | Not built |
| [pin-project-lite](https://crates.io/crates/pin-project-lite/0.2.17) | 0.2.17 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [piper](https://crates.io/crates/piper/0.2.5) | 0.2.5 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [pkg-config](https://crates.io/crates/pkg-config/0.3.34) | 0.3.34 | MIT OR Apache-2.0 | MIT | Build only |
| [plain](https://crates.io/crates/plain/0.2.3) | 0.2.3 | MIT/Apache-2.0 | MIT | Not built |
| [png](https://crates.io/crates/png/0.17.16) | 0.17.16 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [png](https://crates.io/crates/png/0.18.1) | 0.18.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [polling](https://crates.io/crates/polling/3.11.0) | 3.11.0 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [portable-atomic](https://crates.io/crates/portable-atomic/1.15.0) | 1.15.0 | Apache-2.0 OR MIT | MIT | Not built |
| [portable-atomic-util](https://crates.io/crates/portable-atomic-util/0.2.8) | 0.2.8 | Apache-2.0 OR MIT | MIT | Not built |
| [potential_utf](https://crates.io/crates/potential_utf/0.1.6) | 0.1.6 | Unicode-3.0 | Unicode-3.0 | Not built |
| [powerfmt](https://crates.io/crates/powerfmt/0.2.1) | 0.2.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [proc-macro-crate](https://crates.io/crates/proc-macro-crate/3.5.0) | 3.5.0 | MIT OR Apache-2.0 | MIT | Build only |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | MIT OR Apache-2.0 | MIT | Linux |
| [profiling](https://crates.io/crates/profiling/1.0.18) | 1.0.18 | MIT OR Apache-2.0 | MIT | Not built |
| [pxfm](https://crates.io/crates/pxfm/0.1.30) | 0.1.30 | BSD-3-Clause OR Apache-2.0 | Apache-2.0 | Linux and Windows |
| [quick-error](https://crates.io/crates/quick-error/2.0.1) | 2.0.1 | MIT/Apache-2.0 | MIT | Linux and Windows |
| [quick-xml](https://crates.io/crates/quick-xml/0.41.0) | 0.41.0 | MIT | MIT | Build only |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | MIT OR Apache-2.0 | MIT | Linux |
| [r-efi](https://crates.io/crates/r-efi/5.3.0) | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | MIT | Not built |
| [r-efi](https://crates.io/crates/r-efi/6.0.0) | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | MIT | Not built |
| [rangemap](https://crates.io/crates/rangemap/1.10.1) | 1.10.1 | MIT/Apache-2.0 | MIT | Linux and Windows |
| [raw-window-handle](https://crates.io/crates/raw-window-handle/0.6.2) | 0.6.2 | MIT OR Apache-2.0 OR Zlib | MIT | Linux and Windows |
| [read-fonts](https://crates.io/crates/read-fonts/0.35.0) | 0.35.0 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [read-fonts](https://crates.io/crates/read-fonts/0.41.0) | 0.41.0 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [redox_syscall](https://crates.io/crates/redox_syscall/0.4.1) | 0.4.1 | MIT | MIT | Not built |
| [redox_syscall](https://crates.io/crates/redox_syscall/0.5.18) | 0.5.18 | MIT | MIT | Not built |
| [redox_syscall](https://crates.io/crates/redox_syscall/0.9.5) | 0.9.5 | MIT | MIT | Not built |
| [renderdoc-sys](https://crates.io/crates/renderdoc-sys/1.1.0) | 1.1.0 | MIT OR Apache-2.0 | MIT | Not built |
| [resvg](https://crates.io/crates/resvg/0.45.1) | 0.45.1 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [rgb](https://crates.io/crates/rgb/0.8.53) | 0.8.53 | MIT | MIT | Linux and Windows |
| [ring](https://crates.io/crates/ring/0.17.14) | 0.17.14 | Apache-2.0 AND ISC | Apache-2.0 AND ISC | Linux and Windows |
| [roxmltree](https://crates.io/crates/roxmltree/0.20.0) | 0.20.0 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [roxmltree](https://crates.io/crates/roxmltree/0.21.2) | 0.21.2 | MIT OR Apache-2.0 | MIT | Linux |
| [rustc-hash](https://crates.io/crates/rustc-hash/1.1.0) | 1.1.0 | Apache-2.0/MIT | MIT | Linux and Windows |
| [rustc-hash](https://crates.io/crates/rustc-hash/2.1.3) | 2.1.3 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [rustc_version](https://crates.io/crates/rustc_version/0.4.1) | 0.4.1 | MIT OR Apache-2.0 | MIT | Build only |
| [rustix](https://crates.io/crates/rustix/0.38.44) | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | MIT | Linux |
| [rustix](https://crates.io/crates/rustix/1.1.6) | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | MIT | Linux and Windows |
| [rustls](https://crates.io/crates/rustls/0.23.46) | 0.23.46 | Apache-2.0 OR ISC OR MIT | MIT | Linux and Windows |
| [rustls-native-certs](https://crates.io/crates/rustls-native-certs/0.8.5) | 0.8.5 | Apache-2.0 OR ISC OR MIT | MIT | Linux |
| [rustls-pki-types](https://crates.io/crates/rustls-pki-types/1.15.1) | 1.15.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [rustls-platform-verifier](https://crates.io/crates/rustls-platform-verifier/0.7.1) | 0.7.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [rustls-platform-verifier-android](https://crates.io/crates/rustls-platform-verifier-android/0.2.0) | 0.2.0 | MIT OR Apache-2.0 | MIT | Not built |
| [rustls-webpki](https://crates.io/crates/rustls-webpki/0.103.16) | 0.103.16 | ISC | ISC | Linux and Windows |
| [rustversion](https://crates.io/crates/rustversion/1.0.23) | 1.0.23 | MIT OR Apache-2.0 | MIT | Build only |
| [rustybuzz](https://crates.io/crates/rustybuzz/0.20.1) | 0.20.1 | MIT | MIT | Linux and Windows |
| [same-file](https://crates.io/crates/same-file/1.0.6) | 1.0.6 | Unlicense/MIT | MIT | Not built |
| [schannel](https://crates.io/crates/schannel/0.1.30) | 0.1.30 | MIT | MIT | Not built |
| [scoped-tls](https://crates.io/crates/scoped-tls/1.0.1) | 1.0.1 | MIT/Apache-2.0 | MIT | Linux |
| [scopeguard](https://crates.io/crates/scopeguard/1.2.0) | 1.2.0 | MIT OR Apache-2.0 | MIT | Linux |
| [sctk-adwaita](https://crates.io/crates/sctk-adwaita/0.10.1) | 0.10.1 | MIT | MIT | Linux |
| [security-framework](https://crates.io/crates/security-framework/3.7.0) | 3.7.0 | MIT OR Apache-2.0 | MIT | Not built |
| [security-framework-sys](https://crates.io/crates/security-framework-sys/2.17.0) | 2.17.0 | MIT OR Apache-2.0 | MIT | Not built |
| [self_cell](https://crates.io/crates/self_cell/1.3.0) | 1.3.0 | Apache-2.0 OR GPL-2.0-only | Apache-2.0 | Linux and Windows |
| [semver](https://crates.io/crates/semver/1.0.28) | 1.0.28 | MIT OR Apache-2.0 | MIT | Build only |
| [serde](https://crates.io/crates/serde/1.0.229) | 1.0.229 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [serde_core](https://crates.io/crates/serde_core/1.0.229) | 1.0.229 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.229) | 1.0.229 | MIT OR Apache-2.0 | MIT | Build only |
| [serde_json](https://crates.io/crates/serde_json/1.0.154) | 1.0.154 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [serde_repr](https://crates.io/crates/serde_repr/0.1.21) | 0.1.21 | MIT OR Apache-2.0 | MIT | Build only |
| [serde_spanned](https://crates.io/crates/serde_spanned/1.1.3) | 1.1.3 | MIT OR Apache-2.0 | MIT | Build only |
| [sha2](https://crates.io/crates/sha2/0.11.3) | 0.11.3 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [shlex](https://crates.io/crates/shlex/2.0.1) | 2.0.1 | MIT OR Apache-2.0 | MIT | Build only |
| [signal-hook-registry](https://crates.io/crates/signal-hook-registry/1.4.8) | 1.4.8 | MIT OR Apache-2.0 | MIT | Linux |
| [simd-adler32](https://crates.io/crates/simd-adler32/0.3.10) | 0.3.10 | MIT | MIT | Linux and Windows |
| [simd_cesu8](https://crates.io/crates/simd_cesu8/1.2.0) | 1.2.0 | Apache-2.0 OR MIT | MIT | Not built |
| [simdutf8](https://crates.io/crates/simdutf8/0.1.5) | 0.1.5 | MIT OR Apache-2.0 | MIT | Not built |
| [simplecss](https://crates.io/crates/simplecss/0.2.2) | 0.2.2 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [siphasher](https://crates.io/crates/siphasher/1.0.4) | 1.0.4 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [skrifa](https://crates.io/crates/skrifa/0.37.0) | 0.37.0 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [skrifa](https://crates.io/crates/skrifa/0.44.0) | 0.44.0 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [slab](https://crates.io/crates/slab/0.4.12) | 0.4.12 | MIT | MIT | Linux and Windows |
| [slotmap](https://crates.io/crates/slotmap/1.1.1) | 1.1.1 | Zlib | Zlib | Linux and Windows |
| [smallvec](https://crates.io/crates/smallvec/1.16.5) | 1.16.5 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [smithay-client-toolkit](https://crates.io/crates/smithay-client-toolkit/0.19.2) | 0.19.2 | MIT | MIT | Linux |
| [smithay-client-toolkit](https://crates.io/crates/smithay-client-toolkit/0.20.0) | 0.20.0 | MIT | MIT | Linux |
| [smithay-clipboard](https://crates.io/crates/smithay-clipboard/0.7.3) | 0.7.3 | MIT | MIT | Linux |
| [smol](https://crates.io/crates/smol/2.0.2) | 2.0.2 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [smol_str](https://crates.io/crates/smol_str/0.2.2) | 0.2.2 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [softbuffer](https://crates.io/crates/softbuffer/0.4.8) | 0.4.8 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [stable_deref_trait](https://crates.io/crates/stable_deref_trait/1.2.1) | 1.2.1 | MIT OR Apache-2.0 | MIT | Not built |
| [static_assertions](https://crates.io/crates/static_assertions/1.1.0) | 1.1.0 | MIT OR Apache-2.0 | MIT | Not built |
| [strict-num](https://crates.io/crates/strict-num/0.1.1) | 0.1.1 | MIT | MIT | Linux and Windows |
| [subtle](https://crates.io/crates/subtle/2.6.1) | 2.6.1 | BSD-3-Clause | BSD-3-Clause | Linux and Windows |
| [svg_fmt](https://crates.io/crates/svg_fmt/0.4.5) | 0.4.5 | MIT/Apache-2.0 | MIT | Not built |
| [svgtypes](https://crates.io/crates/svgtypes/0.15.3) | 0.15.3 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [swash](https://crates.io/crates/swash/0.2.10) | 0.2.10 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | MIT OR Apache-2.0 | MIT | Build only |
| [syn](https://crates.io/crates/syn/3.0.9) | 3.0.9 | MIT OR Apache-2.0 | MIT | Linux |
| [synstructure](https://crates.io/crates/synstructure/0.14.0) | 0.14.0 | MIT | MIT | Not built |
| [sys-locale](https://crates.io/crates/sys-locale/0.3.2) | 0.3.2 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [task-local](https://crates.io/crates/task-local/0.1.1) | 0.1.1 | MIT OR Apache-2.0 | MIT | Linux |
| [tempfile](https://crates.io/crates/tempfile/3.27.0) | 3.27.0 | MIT OR Apache-2.0 | MIT | Not built |
| [thiserror](https://crates.io/crates/thiserror/1.0.69) | 1.0.69 | MIT OR Apache-2.0 | MIT | Linux |
| [thiserror](https://crates.io/crates/thiserror/2.0.21) | 2.0.21 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/1.0.69) | 1.0.69 | MIT OR Apache-2.0 | MIT | Build only |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/2.0.21) | 2.0.21 | MIT OR Apache-2.0 | MIT | Build only |
| [time](https://crates.io/crates/time/0.3.55) | 0.3.55 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [time-core](https://crates.io/crates/time-core/0.1.9) | 0.1.9 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [time-macros](https://crates.io/crates/time-macros/0.2.32) | 0.2.32 | MIT OR Apache-2.0 | MIT | Not built |
| [tiny-skia](https://crates.io/crates/tiny-skia/0.11.4) | 0.11.4 | BSD-3-Clause | BSD-3-Clause | Linux and Windows |
| [tiny-skia-path](https://crates.io/crates/tiny-skia-path/0.11.4) | 0.11.4 | BSD-3-Clause | BSD-3-Clause | Linux and Windows |
| [tiny-xlib](https://crates.io/crates/tiny-xlib/0.2.5) | 0.2.5 | MIT OR Apache-2.0 OR Zlib | MIT | Linux |
| [tinystr](https://crates.io/crates/tinystr/0.8.5) | 0.8.5 | Unicode-3.0 | Unicode-3.0 | Not built |
| [tinyvec](https://crates.io/crates/tinyvec/1.13.3) | 1.13.3 | Zlib OR Apache-2.0 OR MIT | MIT | Linux and Windows |
| [tokio](https://crates.io/crates/tokio/1.54.1) | 1.54.1 | MIT | MIT | Not built |
| [toml](https://crates.io/crates/toml/1.2.1+spec-1.1.0) | 1.2.1+spec-1.1.0 | MIT OR Apache-2.0 | MIT | Build only |
| [toml_datetime](https://crates.io/crates/toml_datetime/1.1.3+spec-1.1.0) | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | MIT | Build only |
| [toml_edit](https://crates.io/crates/toml_edit/0.25.19+spec-1.1.0) | 0.25.19+spec-1.1.0 | MIT OR Apache-2.0 | MIT | Build only |
| [toml_parser](https://crates.io/crates/toml_parser/1.1.5+spec-1.1.0) | 1.1.5+spec-1.1.0 | MIT OR Apache-2.0 | MIT | Build only |
| [toml_writer](https://crates.io/crates/toml_writer/1.2.0+spec-1.1.0) | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | MIT | Build only |
| [tracing](https://crates.io/crates/tracing/0.1.44) | 0.1.44 | MIT | MIT | Linux and Windows |
| [tracing-attributes](https://crates.io/crates/tracing-attributes/0.1.31) | 0.1.31 | MIT | MIT | Build only |
| [tracing-core](https://crates.io/crates/tracing-core/0.1.36) | 0.1.36 | MIT | MIT | Linux and Windows |
| [tree_magic_mini](https://crates.io/crates/tree_magic_mini/3.2.2) | 3.2.2 | MIT | MIT | Linux |
| [ttf-parser](https://crates.io/crates/ttf-parser/0.25.1) | 0.25.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [typenum](https://crates.io/crates/typenum/1.20.1) | 1.20.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [uds_windows](https://crates.io/crates/uds_windows/1.2.1) | 1.2.1 | MIT | MIT | Not built |
| [unicode-bidi](https://crates.io/crates/unicode-bidi/0.3.18) | 0.3.18 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [unicode-bidi-mirroring](https://crates.io/crates/unicode-bidi-mirroring/0.4.0) | 0.4.0 | MIT/Apache-2.0 | MIT | Linux and Windows |
| [unicode-ccc](https://crates.io/crates/unicode-ccc/0.4.0) | 0.4.0 | MIT/Apache-2.0 | MIT | Linux and Windows |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | MIT AND Unicode-3.0 | Linux |
| [unicode-linebreak](https://crates.io/crates/unicode-linebreak/0.1.5) | 0.1.5 | Apache-2.0 | Apache-2.0 | Linux and Windows |
| [unicode-properties](https://crates.io/crates/unicode-properties/0.1.5) | 0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 | MIT AND Unicode-3.0 | Linux and Windows |
| [unicode-script](https://crates.io/crates/unicode-script/0.5.9) | 0.5.9 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [unicode-segmentation](https://crates.io/crates/unicode-segmentation/1.13.3) | 1.13.3 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [unicode-vo](https://crates.io/crates/unicode-vo/0.1.0) | 0.1.0 | MIT/Apache-2.0 | MIT | Linux and Windows |
| [unicode-width](https://crates.io/crates/unicode-width/0.2.3) | 0.2.3 | MIT OR Apache-2.0 | MIT | Not built |
| [untrusted](https://crates.io/crates/untrusted/0.9.0) | 0.9.0 | ISC | ISC | Linux and Windows |
| [ureq](https://crates.io/crates/ureq/3.5.1) | 3.5.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [ureq-proto](https://crates.io/crates/ureq-proto/0.7.1) | 0.7.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [url](https://crates.io/crates/url/2.5.8) | 2.5.8 | MIT OR Apache-2.0 | MIT | Not built |
| [usvg](https://crates.io/crates/usvg/0.45.1) | 0.45.1 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [utf8-zero](https://crates.io/crates/utf8-zero/0.8.1) | 0.8.1 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [utf8_iter](https://crates.io/crates/utf8_iter/1.1.0) | 1.1.0 | Apache-2.0 OR MIT | MIT | Not built |
| [utf_types](https://crates.io/crates/utf_types/1.0.0) | 1.0.0 | Apache-2.0 OR MIT | MIT | Not built |
| [uuid](https://crates.io/crates/uuid/1.29.1) | 1.29.1 | Apache-2.0 OR MIT | MIT | Linux |
| [version_check](https://crates.io/crates/version_check/0.9.5) | 0.9.5 | MIT/Apache-2.0 | MIT | Build only |
| [vswhom](https://crates.io/crates/vswhom/0.1.0) | 0.1.0 | MIT | MIT | Not built |
| [vswhom-sys](https://crates.io/crates/vswhom-sys/0.1.3) | 0.1.3 | MIT | MIT | Not built |
| [walkdir](https://crates.io/crates/walkdir/2.5.0) | 2.5.0 | Unlicense/MIT | MIT | Not built |
| [wasi](https://crates.io/crates/wasi/0.11.1+wasi-snapshot-preview1) | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | MIT | Not built |
| [wasip2](https://crates.io/crates/wasip2/1.0.4+wasi-0.2.12) | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | MIT | Not built |
| [wasm-bindgen](https://crates.io/crates/wasm-bindgen/0.2.130) | 0.2.130 | MIT OR Apache-2.0 | MIT | Not built |
| [wasm-bindgen-futures](https://crates.io/crates/wasm-bindgen-futures/0.4.80) | 0.4.80 | MIT OR Apache-2.0 | MIT | Not built |
| [wasm-bindgen-macro](https://crates.io/crates/wasm-bindgen-macro/0.2.130) | 0.2.130 | MIT OR Apache-2.0 | MIT | Not built |
| [wasm-bindgen-macro-support](https://crates.io/crates/wasm-bindgen-macro-support/0.2.130) | 0.2.130 | MIT OR Apache-2.0 | MIT | Not built |
| [wasm-bindgen-shared](https://crates.io/crates/wasm-bindgen-shared/0.2.130) | 0.2.130 | MIT OR Apache-2.0 | MIT | Not built |
| [wasmtimer](https://crates.io/crates/wasmtimer/0.4.6) | 0.4.6 | MIT | MIT | Not built |
| [wayland-backend](https://crates.io/crates/wayland-backend/0.3.17) | 0.3.17 | MIT | MIT | Linux |
| [wayland-client](https://crates.io/crates/wayland-client/0.31.15) | 0.31.15 | MIT | MIT | Linux |
| [wayland-csd-frame](https://crates.io/crates/wayland-csd-frame/0.3.0) | 0.3.0 | MIT | MIT | Linux |
| [wayland-cursor](https://crates.io/crates/wayland-cursor/0.31.14) | 0.31.14 | MIT | MIT | Linux |
| [wayland-protocols](https://crates.io/crates/wayland-protocols/0.32.13) | 0.32.13 | MIT | MIT | Linux |
| [wayland-protocols-experimental](https://crates.io/crates/wayland-protocols-experimental/20250721.0.1) | 20250721.0.1 | MIT | MIT | Linux |
| [wayland-protocols-misc](https://crates.io/crates/wayland-protocols-misc/0.3.12) | 0.3.12 | MIT | MIT | Linux |
| [wayland-protocols-plasma](https://crates.io/crates/wayland-protocols-plasma/0.3.12) | 0.3.12 | MIT AND LGPL-2.1-or-later | MIT AND LGPL-2.1-or-later | Linux |
| [wayland-protocols-wlr](https://crates.io/crates/wayland-protocols-wlr/0.3.12) | 0.3.12 | MIT | MIT | Linux |
| [wayland-scanner](https://crates.io/crates/wayland-scanner/0.31.11) | 0.31.11 | MIT | MIT | Build only |
| [wayland-sys](https://crates.io/crates/wayland-sys/0.31.11) | 0.31.11 | MIT | MIT | Linux |
| [web-sys](https://crates.io/crates/web-sys/0.3.107) | 0.3.107 | MIT OR Apache-2.0 | MIT | Not built |
| [web-time](https://crates.io/crates/web-time/1.1.0) | 1.1.0 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [webpki-root-certs](https://crates.io/crates/webpki-root-certs/1.0.11) | 1.0.11 | CDLA-Permissive-2.0 | CDLA-Permissive-2.0 | Not built |
| [webpki-roots](https://crates.io/crates/webpki-roots/1.0.11) | 1.0.11 | CDLA-Permissive-2.0 | CDLA-Permissive-2.0 | Linux and Windows |
| [weezl](https://crates.io/crates/weezl/0.1.12) | 0.1.12 | MIT OR Apache-2.0 | MIT | Linux and Windows |
| [wgpu](https://crates.io/crates/wgpu/27.0.1) | 27.0.1 | MIT OR Apache-2.0 | MIT | Not built |
| [wgpu-core](https://crates.io/crates/wgpu-core/27.0.3) | 27.0.3 | MIT OR Apache-2.0 | MIT | Not built |
| [wgpu-core-deps-windows-linux-android](https://crates.io/crates/wgpu-core-deps-windows-linux-android/27.0.0) | 27.0.0 | MIT OR Apache-2.0 | MIT | Not built |
| [wgpu-hal](https://crates.io/crates/wgpu-hal/27.0.4) | 27.0.4 | MIT OR Apache-2.0 | MIT | Not built |
| [wgpu-types](https://crates.io/crates/wgpu-types/27.0.1) | 27.0.1 | MIT OR Apache-2.0 | MIT | Not built |
| [winapi-util](https://crates.io/crates/winapi-util/0.1.11) | 0.1.11 | Unlicense OR MIT | MIT | Not built |
| [window_clipboard](https://crates.io/crates/window_clipboard/0.5.1) | 0.5.1 | MIT | MIT | Linux and Windows |
| [windows](https://crates.io/crates/windows/0.54.0) | 0.54.0 | MIT OR Apache-2.0 | MIT | Windows |
| [windows](https://crates.io/crates/windows/0.62.2) | 0.62.2 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-collections](https://crates.io/crates/windows-collections/0.3.2) | 0.3.2 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-core](https://crates.io/crates/windows-core/0.54.0) | 0.54.0 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-core](https://crates.io/crates/windows-core/0.62.2) | 0.62.2 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-future](https://crates.io/crates/windows-future/0.3.2) | 0.3.2 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-implement](https://crates.io/crates/windows-implement/0.60.2) | 0.60.2 | MIT OR Apache-2.0 | MIT | Build only |
| [windows-interface](https://crates.io/crates/windows-interface/0.59.3) | 0.59.3 | MIT OR Apache-2.0 | MIT | Build only |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-numerics](https://crates.io/crates/windows-numerics/0.3.1) | 0.3.1 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-result](https://crates.io/crates/windows-result/0.1.2) | 0.1.2 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-result](https://crates.io/crates/windows-result/0.4.1) | 0.4.1 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-strings](https://crates.io/crates/windows-strings/0.5.1) | 0.5.1 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-sys](https://crates.io/crates/windows-sys/0.45.0) | 0.45.0 | MIT OR Apache-2.0 | MIT | Not built |
| [windows-sys](https://crates.io/crates/windows-sys/0.52.0) | 0.52.0 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-sys](https://crates.io/crates/windows-sys/0.59.0) | 0.59.0 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-targets](https://crates.io/crates/windows-targets/0.42.2) | 0.42.2 | MIT OR Apache-2.0 | MIT | Not built |
| [windows-targets](https://crates.io/crates/windows-targets/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | MIT | Windows |
| [windows-threading](https://crates.io/crates/windows-threading/0.2.1) | 0.2.1 | MIT OR Apache-2.0 | MIT | Windows |
| [windows_aarch64_gnullvm](https://crates.io/crates/windows_aarch64_gnullvm/0.42.2) | 0.42.2 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_aarch64_gnullvm](https://crates.io/crates/windows_aarch64_gnullvm/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc/0.42.2) | 0.42.2 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_i686_gnu](https://crates.io/crates/windows_i686_gnu/0.42.2) | 0.42.2 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_i686_gnu](https://crates.io/crates/windows_i686_gnu/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_i686_gnullvm](https://crates.io/crates/windows_i686_gnullvm/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_i686_msvc](https://crates.io/crates/windows_i686_msvc/0.42.2) | 0.42.2 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_i686_msvc](https://crates.io/crates/windows_i686_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu/0.42.2) | 0.42.2 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | MIT | Windows |
| [windows_x86_64_gnullvm](https://crates.io/crates/windows_x86_64_gnullvm/0.42.2) | 0.42.2 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_x86_64_gnullvm](https://crates.io/crates/windows_x86_64_gnullvm/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.42.2) | 0.42.2 | MIT OR Apache-2.0 | MIT | Not built |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | MIT | Not built |
| [winit](https://crates.io/crates/winit/0.30.13) | 0.30.13 | Apache-2.0 | Apache-2.0 | Linux and Windows |
| [winnow](https://crates.io/crates/winnow/1.0.5) | 1.0.5 | MIT | MIT | Linux |
| [winreg](https://crates.io/crates/winreg/0.56.0) | 0.56.0 | MIT | MIT | Not built |
| [wit-bindgen](https://crates.io/crates/wit-bindgen/0.57.1) | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | MIT | Not built |
| [wl-clipboard-rs](https://crates.io/crates/wl-clipboard-rs/0.9.5) | 0.9.5 | MIT OR Apache-2.0 | MIT | Linux |
| [writeable](https://crates.io/crates/writeable/0.6.4) | 0.6.4 | Unicode-3.0 | Unicode-3.0 | Not built |
| [x11-dl](https://crates.io/crates/x11-dl/2.21.0) | 2.21.0 | MIT | MIT | Linux |
| [x11rb](https://crates.io/crates/x11rb/0.13.2) | 0.13.2 | MIT OR Apache-2.0 | MIT | Linux |
| [x11rb-protocol](https://crates.io/crates/x11rb-protocol/0.13.2) | 0.13.2 | MIT OR Apache-2.0 | MIT | Linux |
| [xcursor](https://crates.io/crates/xcursor/0.3.11) | 0.3.11 | MIT | MIT | Linux |
| [xkbcommon-dl](https://crates.io/crates/xkbcommon-dl/0.4.2) | 0.4.2 | MIT | MIT | Linux |
| [xkeysym](https://crates.io/crates/xkeysym/0.2.1) | 0.2.1 | MIT OR Apache-2.0 OR Zlib | MIT | Linux |
| [xmlwriter](https://crates.io/crates/xmlwriter/0.1.0) | 0.1.0 | MIT | MIT | Linux and Windows |
| [yazi](https://crates.io/crates/yazi/0.2.2) | 0.2.2 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [yeslogic-fontconfig-sys](https://crates.io/crates/yeslogic-fontconfig-sys/6.0.1) | 6.0.1 | MIT | MIT | Linux |
| [yoke](https://crates.io/crates/yoke/0.8.4) | 0.8.4 | Unicode-3.0 | Unicode-3.0 | Not built |
| [yoke-derive](https://crates.io/crates/yoke-derive/0.8.4) | 0.8.4 | Unicode-3.0 | Unicode-3.0 | Not built |
| [zbus](https://crates.io/crates/zbus/5.19.0) | 5.19.0 | MIT | MIT | Linux |
| [zbus_macros](https://crates.io/crates/zbus_macros/5.19.0) | 5.19.0 | MIT | MIT | Build only |
| [zbus_names](https://crates.io/crates/zbus_names/4.3.5) | 4.3.5 | MIT | MIT | Linux |
| [zcheapstr](https://crates.io/crates/zcheapstr/1.2.0) | 1.2.0 | MIT | MIT | Linux |
| [zeno](https://crates.io/crates/zeno/0.3.3) | 0.3.3 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [zerocopy](https://crates.io/crates/zerocopy/0.8.63) | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | MIT | Linux and Windows |
| [zerocopy-derive](https://crates.io/crates/zerocopy-derive/0.8.63) | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | MIT | Build only |
| [zerofrom](https://crates.io/crates/zerofrom/0.1.8) | 0.1.8 | Unicode-3.0 | Unicode-3.0 | Not built |
| [zerofrom-derive](https://crates.io/crates/zerofrom-derive/0.1.8) | 0.1.8 | Unicode-3.0 | Unicode-3.0 | Not built |
| [zeroize](https://crates.io/crates/zeroize/1.9.1) | 1.9.1 | Apache-2.0 OR MIT | MIT | Linux and Windows |
| [zerotrie](https://crates.io/crates/zerotrie/0.2.5) | 0.2.5 | Unicode-3.0 | Unicode-3.0 | Not built |
| [zerovec](https://crates.io/crates/zerovec/0.11.9) | 0.11.9 | Unicode-3.0 | Unicode-3.0 | Not built |
| [zerovec-derive](https://crates.io/crates/zerovec-derive/0.11.7) | 0.11.7 | Unicode-3.0 | Unicode-3.0 | Not built |
| [zlib-rs](https://crates.io/crates/zlib-rs/0.6.8) | 0.6.8 | Zlib | Zlib | Not built |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | MIT | MIT | Linux and Windows |
| [zune-core](https://crates.io/crates/zune-core/0.4.12) | 0.4.12 | MIT OR Apache-2.0 OR Zlib | Zlib | Linux and Windows |
| [zune-jpeg](https://crates.io/crates/zune-jpeg/0.4.21) | 0.4.21 | MIT OR Apache-2.0 OR Zlib | Zlib | Linux and Windows |
| [zvariant](https://crates.io/crates/zvariant/5.15.1) | 5.15.1 | MIT | MIT | Linux |
| [zvariant_derive](https://crates.io/crates/zvariant_derive/5.15.1) | 5.15.1 | MIT | MIT | Build only |
| [zvariant_utils](https://crates.io/crates/zvariant_utils/4.2.0) | 4.2.0 | MIT | MIT | Linux |

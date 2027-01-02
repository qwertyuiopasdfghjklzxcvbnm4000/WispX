#!/usr/bin/env bash
set -euo pipefail
shopt -s inherit_errexit
export NIX_STORE="${NIX_STORE:-/nix/store}"

usage="usage: build-engine.sh linux|windows OUT_DIR"
target="${1:?$usage}"
case "$target" in
    linux | windows) ;;
    *)
        echo "unknown target: $target" >&2
        echo "$usage" >&2
        exit 2
        ;;
esac
out="$(realpath -m "${2:?$usage}")"
stamp="$out.stamp"
tools="$(realpath -m "${WISPX_TOOLS_DIR:-$(dirname "$0")/../artifacts/tools/linux}")"

version=1.9.5
source_sha=ff1a9053feb509ff9d7729703355541ae9690073a6b1c40eb692c962e0dc1720
sdk_version=1.4.370.0
sdk_sha=bb620dd5874ca198e07aebaff9a5824af6dc15074927dc93c43dc525bf42fdc4
cmake_version=3.31.9
cmake_sha=312d78e0b7c5c9b4a97a87a46c3e525aa84895fe8135c238c4616bba73dc9518

sdk="${WISPX_VULKAN_SDK:-$tools/vulkan-sdk-$sdk_version}"

needed=(curl g++ gcc tar xz)
[[ -n "${CMAKE_GENERATOR:-}" ]] || needed+=(make)
case "$target" in
    linux)
        cc="${CC:-gcc}"
        cxx="${CXX:-g++}"
        needed+=("$cc" "$cxx" strip)
        ;;
    windows)
        cc="${CC_x86_64_pc_windows_gnu:-x86_64-w64-mingw32-gcc}"
        cxx="${CXX_x86_64_pc_windows_gnu:-x86_64-w64-mingw32-g++}"
        rc="${RC_x86_64_pc_windows_gnu:-x86_64-w64-mingw32-windres}"
        needed+=("$cc" "$cxx" "$rc" x86_64-w64-mingw32-dlltool x86_64-w64-mingw32-strip)
        ;;
esac
missing=()
for tool in "${needed[@]}"; do
    command -v "$tool" >/dev/null || missing+=("$tool")
done
if [[ ${#missing[@]} -gt 0 ]]; then
    echo "missing tools to build the speech engine for $target: ${missing[*]}" >&2
    exit 1
fi

compilers() {
    local compiler
    for compiler in "$cc" "$cxx"; do
        realpath "$(command -v "$compiler")"
        "$compiler" -v 2>&1
    done
}
sdk_contents() {
    if [[ -z "${WISPX_VULKAN_SDK:-}" ]]; then
        echo "$sdk_version"
    elif [[ -x "$sdk/bin/glslc" ]]; then
        (
            cd "$sdk"
            find -L bin/glslc include/{spirv,vk_video,vulkan} share/cmake/SPIRV-Headers \
                -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum
        )
    fi
}
recipe() {
    echo "wispx-engine $target $({ cat "$0"; compilers; sdk_contents; } | sha256sum | cut -d ' ' -f 1)"
}

refuse() {
    echo "$1" >&2
    echo "Nothing was changed. Choose an empty or new folder." >&2
    exit 1
}
contents() {
    (cd "$1" && find . -mindepth 1 -printf '%P\n' | LC_ALL=C sort)
}
check_out() {
    if [[ -e "$stamp" || -L "$stamp" ]]; then
        [[ -f "$stamp" && ! -L "$stamp" ]] || refuse "$stamp isn't a stamp from this script."
        [[ "$(head -n 1 "$stamp")" == "wispx-engine "* ]] ||
            refuse "$stamp isn't a stamp from this script."
    fi
    [[ -e "$out" || -L "$out" ]] || return 0
    [[ -d "$out" && ! -L "$out" ]] || refuse "$out isn't a folder."
    [[ -n "$(contents "$out")" ]] || return 0
    [[ -f "$stamp" ]] || refuse "$out has files this script didn't put there."
    [[ "$(contents "$out")" == "$(tail -n +2 "$stamp" | cut -c 67-)" ]] ||
        refuse "$out has files this script didn't put there."
}
check_out
if [[ -d "$out" && "$(head -n 1 "$stamp" 2>/dev/null)" == "$(recipe)" ]] &&
    (cd "$out" && tail -n +2 "$stamp" | sha256sum --check --status 2>/dev/null); then
    echo "engine is up to date: $out"
    exit 0
fi

mkdir -p "$tools" "$(dirname "$out")"
work="$(mktemp -d "$tools/engine-build.XXXXXX")"
stage="$(mktemp -d "$(dirname "$out")/.engine-stage.XXXXXX")"
trap 'rm -rf -- "$work" "$stage"' EXIT
mkdir "$work/source" "$stage/engine"

fetch() {
    local url="$1" sha="$2" file="$3"
    if ! echo "$sha  $file" | sha256sum --check --status 2>/dev/null; then
        curl --proto '=https' --tlsv1.2 -fsSL --retry 3 "$url" -o "$work/download"
        echo "$sha  $work/download" | sha256sum --check --status || {
            echo "checksum mismatch: $url" >&2
            exit 1
        }
        mv "$work/download" "$file"
    fi
}

fetch "https://github.com/ggml-org/whisper.cpp/archive/refs/tags/v$version.tar.gz" \
    "$source_sha" "$tools/whisper.cpp-$version.tar.gz"
tar -xzf "$tools/whisper.cpp-$version.tar.gz" -C "$work/source" --strip-components=1

if [[ ! -x "$sdk/bin/glslc" ]]; then
    [[ ! -e "$sdk" ]] || { echo "$sdk has no bin/glslc" >&2; exit 1; }
    archive="vulkansdk-linux-x86_64-$sdk_version.tar.xz"
    fetch "https://sdk.lunarg.com/sdk/download/$sdk_version/linux/$archive" "$sdk_sha" "$work/$archive"
    mkdir "$work/sdk"
    tar -xJf "$work/$archive" -C "$work/sdk" --strip-components=2 \
        "$sdk_version/x86_64/bin/glslc" \
        "$sdk_version/x86_64/include" \
        "$sdk_version/x86_64/lib/VulkanLoader" \
        "$sdk_version/x86_64/share/cmake/SPIRV-Headers"
    mkdir -p "$(dirname "$sdk")"
    mv -T "$work/sdk" "$sdk"
fi
if ! command -v cmake >/dev/null 2>&1; then
    archive="cmake-$cmake_version-linux-x86_64.tar.gz"
    fetch "https://github.com/Kitware/CMake/releases/download/v$cmake_version/$archive" \
        "$cmake_sha" "$tools/$archive"
    tar -xzf "$tools/$archive" -C "$tools"
    export PATH="$tools/cmake-$cmake_version-linux-x86_64/bin:$PATH"
fi

flags=(
    -DCMAKE_BUILD_TYPE=Release
    -DCMAKE_C_COMPILER="$cc"
    -DCMAKE_CXX_COMPILER="$cxx"
    -DBUILD_SHARED_LIBS=ON
    -DGGML_BACKEND_DL=ON
    -DGGML_NATIVE=OFF
    -DGGML_CPU_ALL_VARIANTS=ON
    -DGGML_OPENMP=OFF
    -DGGML_CCACHE=OFF
    -DGGML_VULKAN=ON
    -DWHISPER_BUILD_IS_DEV=OFF
    -DWHISPER_BUILD_TESTS=OFF
    -DWHISPER_BUILD_SERVER=OFF
    -DCMAKE_PLATFORM_NO_VERSIONED_SONAME=ON
    -DVulkan_INCLUDE_DIR="$sdk/include"
    -DVulkan_GLSLC_EXECUTABLE="$sdk/bin/glslc"
    -DSPIRV-Headers_DIR="$sdk/share/cmake/SPIRV-Headers"
)
case "$target" in
    linux)
        static="-static-libgcc -static-libstdc++"
        flags+=(
            -DVulkan_LIBRARY="$(find -L "$sdk/lib" -name libvulkan.so -print -quit)"
            -DCMAKE_BUILD_RPATH_USE_ORIGIN=ON
            -DCMAKE_BUILD_WITH_INSTALL_RPATH=ON
            "-DCMAKE_INSTALL_RPATH=\$ORIGIN"
            -DCMAKE_INSTALL_RPATH_USE_LINK_PATH=OFF
        )
        strip=strip
        executable=whisper-cli
        ;;
    windows)
        static="-static -Wl,--exclude-libs,libgcc.a:libgcc_eh.a:libstdc++.a:libmcfgthread.a:libwinpthread.a:libpthread.a"
        printf 'LIBRARY vulkan-1.dll\nEXPORTS\n%s\n%s\n%s\n%s\n' \
            vkGetInstanceProcAddr vkGetDeviceProcAddr vkGetPhysicalDeviceFeatures2 vkCmdCopyBuffer \
            >"$work/vulkan-1.def"
        x86_64-w64-mingw32-dlltool -d "$work/vulkan-1.def" -l "$work/libvulkan-1.a"
        flags+=(
            -DVulkan_LIBRARY="$work/libvulkan-1.a"
            -DCMAKE_SYSTEM_NAME=Windows
            -DCMAKE_SYSTEM_PROCESSOR=x86_64
            -DCMAKE_RC_COMPILER="$rc"
            "-DCMAKE_CXX_FLAGS=-D_WIN32_WINNT=0x0A00"
            "-DCMAKE_C_FLAGS=-D_WIN32_WINNT=0x0A00"
        )
        strip=x86_64-w64-mingw32-strip
        executable=whisper-cli.exe
        ;;
esac

cmake -S "$work/source" -B "$work/build" "${flags[@]}" \
    "-DCMAKE_EXE_LINKER_FLAGS=$static" \
    "-DCMAKE_SHARED_LINKER_FLAGS=$static" \
    "-DCMAKE_MODULE_LINKER_FLAGS=$static"
cmake --build "$work/build" --parallel "$(nproc)" --target whisper-cli ggml

engine="$stage/engine"
cp "$work/build/bin/$executable" "$engine/"
find "$work/build/bin" -maxdepth 1 \( -name '*.dll' -o -name '*.so' \) ! -name '*parakeet*' \
    -exec cp -L {} "$engine/" \;
"$strip" --strip-unneeded "$engine"/*
cp "$work/source/LICENSE" "$engine/LICENSE-whisper.cpp"
{
    recipe
    contents "$engine" | (cd "$engine" && xargs -d '\n' sha256sum)
} >"$stage/stamp"

check_out
if [[ -d "$out" ]]; then
    mv -T "$out" "$stage/previous"
fi
mv -T "$engine" "$out"
mv -T "$stage/stamp" "$stamp"
ls -l "$out"

#!/usr/bin/env bash
set -euo pipefail
out="$(realpath -m "${1:?usage: source-archive.sh OUT.tar.gz}")"
[[ ! -d "$out" ]] || { echo "$out is a folder" >&2; exit 2; }
cd "$(dirname "$0")/.."
tools="$(realpath -m "${WISPX_TOOLS_DIR:-artifacts/tools/linux}")"

pinned() { sed -n "s/^$1=//p" scripts/build-engine.sh; }
whisper="whisper.cpp-$(pinned version).tar.gz"
sdk="${WISPX_VULKAN_SDK:-$tools/vulkan-sdk-$(pinned sdk_version)}"
echo "$(pinned source_sha)  $tools/$whisper" | sha256sum --check --quiet ||
    { echo "build the speech engine first: scripts/build-engine.sh" >&2; exit 1; }
for file in include/vulkan/vulkan.hpp share/cmake/SPIRV-Headers/SPIRV-HeadersConfig.cmake; do
    [[ -f "$sdk/$file" ]] || { echo "$sdk has no $file" >&2; exit 1; }
done

version="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
name="WispX-$version-source"
work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT
root="$work/$name"
mkdir -p "$root/.cargo" "$root/engine/include" "$root/engine/share/cmake"
git ls-files -z | while IFS= read -r -d '' file; do
    [[ ! -e "$file" ]] || printf '%s\0' "$file"
done | tar --null --files-from=- -cf - | tar -xf - -C "$root"
(cd "$root" && cargo vendor --locked --versioned-dirs vendor >.cargo/config.toml)
cp "$tools/$whisper" "$root/engine/"
cp -rL "$sdk/include/vulkan" "$sdk/include/vk_video" "$sdk/include/spirv" "$root/engine/include/"
cp -rL "$sdk/share/cmake/SPIRV-Headers" "$root/engine/share/cmake/"
mkdir -p "$(dirname "$out")"
tar --sort=name --owner=0 --group=0 --numeric-owner \
    --mtime="@$(git log -1 --format=%ct)" -czf "$work/archive" -C "$work" "$name"
mv -T "$work/archive" "$out"
ls -l "$out"

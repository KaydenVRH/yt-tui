#!/usr/bin/env bash
# Publish a release: a universal yt-tui binary (Apple silicon and Intel)
# attached to the GitHub release for this version. Prints what the Homebrew
# formula needs.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
out="target/release-$version"
rm -rf "$out" && mkdir -p "$out"
for target in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --target "$target"
done
lipo -create -output "$out/yt-tui" target/aarch64-apple-darwin/release/yt-tui target/x86_64-apple-darwin/release/yt-tui
codesign --force --sign - "$out/yt-tui"
lipo -archs "$out/yt-tui"

asset="$out/yt-tui-$version-macos.tar.gz"
COPYFILE_DISABLE=1 tar -czf "$asset" -C "$out" yt-tui
gh release view "v$version" >/dev/null 2>&1 || gh release create "v$version" --title "yt-tui $version" --notes "yt-tui $version"
gh release upload "v$version" "$asset" --clobber
echo
echo "url \"https://github.com/KaydenVRH/yt-tui/releases/download/v$version/$(basename "$asset")\""
echo "sha256 \"$(shasum -a 256 "$asset" | cut -d' ' -f1)\""

#!/usr/bin/env bash
# Builds a release binary and packages it for the current platform into
# dist/: a tar.gz on Linux, a zip on Windows (run from Git Bash). Run it from
# the repository root, e.g. `scripts/package.sh`.
set -euo pipefail

# `cargo pkgid` prints e.g. `path+file:///…/crates/app#0.1.0` or `…#app@0.1.0`.
pkgid=$(cargo pkgid -p app)
version=${pkgid##*[#@]}

cargo build --release --locked -p app

dist=dist
rm -rf "$dist"
mkdir -p "$dist"

case "$(uname -s)" in
  Linux)
    name="projectview-$version-linux-$(uname -m)"
    stage="$dist/$name"
    mkdir -p "$stage"
    cp target/release/projectview packaging/projectview.desktop packaging/icons/projectview.png \
      README.md LICENSE "$stage/"
    tar -C "$dist" -czf "$dist/$name.tar.gz" "$name"
    rm -rf "$stage"
    ;;
  MINGW* | MSYS* | CYGWIN*)
    name="projectview-$version-windows-x86_64"
    stage="$dist/$name"
    mkdir -p "$stage"
    cp target/release/projectview.exe README.md LICENSE "$stage/"
    (cd "$dist" && powershell -NoProfile -Command "Compress-Archive -Path '$name' -DestinationPath '$name.zip'")
    rm -rf "$stage"
    ;;
  *)
    echo "unsupported platform: $(uname -s)" >&2
    exit 1
    ;;
esac

ls -l "$dist"

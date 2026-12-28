#!/bin/sh
# Build both deliverables from a clean, tested source tree.
set -eu
cd "$(dirname "$0")"
version=$(sed -n 's/^version="\(.*\)"$/\1/p' Cargo.toml)
out="${1:-$PWD/dist}"
mkdir -p "$out"
out=$(realpath "$out")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
if command -v cargo >/dev/null; then
    cargo build --release --offline
    exe=target/release/fmb
else
    export CARGO_PKG_VERSION="$version"
    rustc --edition=2021 -O -C panic=abort --crate-type=lib --crate-name=fmb src/lib.rs -o "$tmp/libfmb.rlib"
    exe="$tmp/driver"
    rustc --edition=2021 -O -C panic=abort -C strip=symbols src/main.rs --extern fmb="$tmp/libfmb.rlib" -o "$exe"
fi
bin="$tmp/deb/usr/bin"
docs="$tmp/deb/usr/share/doc/fmb-fixmybug"
mkdir -p "$bin" "$docs" "$tmp/deb/DEBIAN" "$tmp/FMB/src"
install -m755 "$exe" "$bin/fmb"
for command in fmbc fmbp fmbr fmbj fmbcpp Fmbc Fmbp Fmbr Fmbj Fmbcpp; do
    ln -s fmb "$bin/$command"
done
cp -L "$bin"/* "$tmp/FMB/"
cp src/timer.py "$tmp/FMB/fmb-time"
chmod +x "$tmp/FMB/fmb-time"
cp src/*.s src/*.rs src/*.py "$tmp/FMB/src/"
cp -R lab tests launchers Cargo.toml Cargo.lock benchmark.py compare.py results-v0.6.txt package.sh "$tmp/FMB/"
chmod +x "$tmp/FMB/package.sh"
mkdir -p "$tmp/deb/usr/share/fmb"
cp -r lab "$tmp/deb/usr/share/fmb/"
install -m755 src/timer.py "$bin/fmb-time"
cp README.md race.py speed101.txt C-GUIDE.md BENCHMARK.md timings.json bench_fast.py "$docs/"
find examples -type f \( -name '*.c' -o -name '*.rs' -o -name '*.cpp' -o -name '*.py' -o -name '*.java' \) -exec cp --parents {} "$docs/" \;
cp -R "$docs"/* "$tmp/FMB/"
cat >"$tmp/deb/DEBIAN/control" <<CONTROL
Package: fmb-fixmybug
Version: $version
Section: devel
Priority: optional
Architecture: amd64
Maintainer: FMB Project <fmb@localhost>
Depends: libc6 (>= 2.39), libgcc-s1, python3 (>= 3.10), build-essential, coreutils, default-jdk-headless | openjdk-21-jdk-headless
Suggests: rustc
Description: FixMyBug classroom compiler and single-file language launchers
 Native educational C compiler with Python, Java, Rust and C++ adapters.
 The Rust launcher uses rustc from PATH, including existing rustup installs.
CONTROL
chmod 755 "$tmp/deb" "$tmp/deb/DEBIAN"
dpkg-deb --root-owner-group --build "$tmp/deb" "$out/fmb-fixmybug_${version}_amd64.deb"
(cd "$tmp"; zip -qr release.zip FMB)
mv "$tmp/release.zip" "$out/FMB-v$version.zip"

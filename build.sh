#!/bin/sh
# Downloads System76's cosmic-greeter, applies the patch and builds it. Changes nothing on your system.
set -eu
cd "$(dirname "$0")"
pin=$(cat UPSTREAM)

# Fetch without Git LFS first, so this also works where LFS is set up but not installed.
nolfs() { git -c filter.lfs.process= -c filter.lfs.smudge=cat -c filter.lfs.clean=cat -c filter.lfs.required=false "$@"; }

[ -d upstream ] || git clone --no-checkout https://github.com/pop-os/cosmic-greeter.git upstream
cd upstream
git cat-file -e "$pin" 2>/dev/null || git fetch origin
nolfs checkout --quiet --force "$pin"
nolfs clean -fdq src
# The fallback wallpaper is in LFS. Without it, accounts with no wallpaper get a plain background.
if command -v git-lfs >/dev/null; then git lfs install --local && git lfs pull; fi
nolfs apply ../patches/tahoe.patch
cargo build --release --locked --bin cosmic-greeter

mkdir -p ../out
cp "${CARGO_TARGET_DIR:-target}/release/cosmic-greeter" ../out/cosmic-greeter
echo "Built: out/cosmic-greeter. Next: ./install.sh"

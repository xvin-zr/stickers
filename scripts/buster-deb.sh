#!/usr/bin/env bash
set -euo pipefail

. /etc/os-release
if [[ "${ID:-}" != debian || "${VERSION_ID:-}" != 10 ]]; then
  echo "build the Linux package on Debian 10" >&2
  exit 1
fi

asset=${1:?package path}

# Debian 10 is archived; the stock image still points at deb.debian.org.
if ! grep -q archive.debian.org /etc/apt/sources.list; then
  cat >/etc/apt/sources.list <<'EOF'
deb [check-valid-until=no] http://archive.debian.org/debian buster main
deb [check-valid-until=no] http://archive.debian.org/debian-security buster/updates main
deb [check-valid-until=no] http://archive.debian.org/debian buster-updates main
EOF
fi

export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y --no-install-recommends \
  binutils build-essential ca-certificates curl dpkg-dev git \
  desktop-file-utils libwayland-dev libxkbcommon-dev mesa-vulkan-drivers \
  openbox pkg-config unzip x11-utils xauth xdotool xvfb xz-utils

if [[ ! -x "${CARGO_HOME:-$HOME/.cargo}/bin/cargo" ]]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
. "${CARGO_HOME:-$HOME/.cargo}/env"

if [[ ! -x "$HOME/.bun/bin/bun" ]]; then
  curl -fsSL https://bun.sh/install | bash
fi
export PATH="$HOME/.bun/bin:$PATH"

cargo test --locked
bun scripts/deb.ts "$asset"

ar t "$asset" | grep -qx control.tar.xz
ar t "$asset" | grep -qx data.tar.xz

apt-get install -y "./$asset"
desktop-file-validate /usr/share/applications/stickers.desktop
timeout 60 xvfb-run -a bash -ec 'openbox & bun scripts/linux.ts'

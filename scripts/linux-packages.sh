#!/usr/bin/env bash
# Installs what Tauri needs to build on GitHub's Linux machines, and any packages
# named after it. Only what the machines don't have already.
set -euo pipefail

packages=(libwebkit2gtk-4.1-dev librsvg2-dev "$@")

download() {
  sudo timeout "$1" apt-get update &&
    sudo timeout "$1" apt-get install -y --no-install-recommends --download-only "${packages[@]}"
}

# The mirror beside those machines takes a few seconds, but now and then it
# crawls for minutes. Ubuntu's own server, the next in the list, takes half a
# minute, so there's no point in waiting any longer.
if ! download 20; then
  echo "::notice::The nearest mirror was too slow, so the packages come from Ubuntu's own server."
  sudo sed -i '/azure/d' /etc/apt/apt-mirrors.txt
  download 180
fi
sudo apt-get install -y --no-install-recommends "${packages[@]}"

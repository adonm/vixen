#!/usr/bin/env bash
set -euo pipefail

# Provision swap on memory-constrained Linux CI runners (16 GiB RAM, 0 swap by default)
# so cold whole-program Blood release builds (`vixen.main`) never trigger the OOM killer.
if [[ "$(uname -s)" != "Linux" ]]; then
  exit 0
fi

if [[ "${GITHUB_ACTIONS:-}" != "true" ]]; then
  echo "==> Skipping CI swap setup (not running under GitHub Actions)"
  exit 0
fi

total_kb="$(awk '/^MemTotal:|^SwapTotal:/ { s += $2 } END { print s + 0 }' /proc/meminfo)"
target_kb=$((56 * 1024 * 1024))
if (( total_kb >= target_kb )); then
  echo "==> Sufficient virtual memory already available ($((total_kb / 1024 / 1024)) GiB)"
  free -h
  exit 0
fi

best_free_gb() {
  local best_dir="/" best_gb=0 dir avail
  for dir in /mnt /; do
    [[ -d "$dir" ]] || continue
    avail="$(df -BG --output=avail "$dir" 2>/dev/null | tail -n 1 | tr -dc '0-9')"
    avail="${avail:-0}"
    if (( avail > best_gb )); then
      best_gb="$avail"
      best_dir="$dir"
    fi
  done
  printf '%s %s\n' "$best_dir" "$best_gb"
}

read -r swap_dir free_gb <<<"$(best_free_gb)"
if (( free_gb < 52 )); then
  echo "==> Reclaiming unused preinstalled runner SDKs for swap headroom (${swap_dir}: ${free_gb} GiB free)..."
  sudo rm -rf \
    /usr/share/dotnet \
    /usr/local/lib/android \
    /opt/ghc \
    /usr/local/share/boost \
    /opt/hostedtoolcache/CodeQL 2>/dev/null || true
  read -r swap_dir free_gb <<<"$(best_free_gb)"
fi

swap_gb=$((free_gb - 8))
if (( swap_gb > 44 )); then
  swap_gb=44
fi

if (( swap_gb < 4 )); then
  echo "warning: insufficient disk space on ${swap_dir} (${free_gb} GiB free) to create swapfile" >&2
  df -h / /mnt 2>/dev/null || df -h /
  exit 0
fi

swap_file="${swap_dir%/}/vixen-ci.swap"
echo "==> Creating ${swap_gb} GiB swapfile at ${swap_file} (${free_gb} GiB free on ${swap_dir})..."
if ! sudo fallocate -l "${swap_gb}G" "$swap_file" 2>/dev/null; then
  sudo dd if=/dev/zero of="$swap_file" bs=1M count=$((swap_gb * 1024)) status=none
fi
sudo chmod 600 "$swap_file"
sudo mkswap "$swap_file" >/dev/null
sudo swapon "$swap_file"

free -h
swapon --show

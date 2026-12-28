#!/usr/bin/env bash
# Install the latest stable ISO PHASE for this user. No root or profile writes.
set -euo pipefail
[[ $(uname -sm) == "Linux x86_64" ]] || { echo "This build requires x86-64 Linux." >&2; exit 1; }
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
root="$data/iso-phase-releases"
entry="$HOME/.local/bin/iso-phase"
desktop="$data/applications/io.github.ysprinz.IsoPhase.desktop"
archive=iso-phase-linux-x86_64.tar.gz
url=https://github.com/ysprinz/ISO-PHASE/releases/latest/download
if [[ -e $entry || -L $entry ]]; then
    if [[ ! -L $entry || $(readlink "$entry") != "$root/current/iso-phase" ]]; then
        echo "Preserving your existing iso-phase command. For a live checkout use git pull --ff-only." >&2
        exit 1
    fi
fi
if [[ -f $desktop ]] && ! grep -Fxq 'X-IsoPhase-Release=true' "$desktop"; then
    echo "Preserving your custom or live desktop entry." >&2
    exit 1
fi
mkdir -p "$root" "$(dirname "$entry")" "$(dirname "$desktop")"
tmp=$(mktemp -d "$root/.download.XXXXXXXX")
trap 'rm -rf -- "$tmp"' EXIT
if [[ $# == 2 && $1 == --from ]]; then
    cp "$2/$archive" "$2/SHA256SUMS" "$tmp/"
elif [[ $# == 0 ]]; then
    for file in SHA256SUMS "$archive"; do
        curl -fSL --proto '=https' --retry 2 "$url/$file" -o "$tmp/$file"
    done
else
    echo "Usage: iso-phase --update [--from DIRECTORY]" >&2
    exit 2
fi
cd "$tmp"
hash=$(awk -v file="$archive" '$2==file {print $1}' SHA256SUMS)
[[ $hash =~ ^[a-f0-9]{64}$ ]] || { echo "Missing or invalid checksum" >&2; exit 1; }
printf '%s  %s\n' "$hash" "$archive" | sha256sum --check -
tar -xzf "$archive" --no-same-owner --no-same-permissions
pkg=iso-phase-linux-x86_64
test -x "$pkg/ytm-rs" && test -x "$pkg/iso-phase" && test -s "$pkg/icon.png" || exit 1
if ! ldd "$pkg/ytm-rs" >libs || grep -q 'not found' libs; then
    cat libs >&2
    echo "Required libraries unavailable. Current installation unchanged." >&2
    exit 1
fi
if [[ ! -d "$root/$hash" ]]; then mv -T "$pkg" "$root/$hash"; fi
ln -s "$root/$hash" current
mv -Tf current "$root/current"
if [[ ! -L $entry ]]; then ln -s "$root/current/iso-phase" "$entry"; fi
cat >player.desktop <<DESKTOP
[Desktop Entry]
Type=Application
Name=ISO PHASE
GenericName=Music Player
Exec="${entry//%/%%}"
Icon=$root/current/icon.png
StartupWMClass=io.github.ysprinz.IsoPhase
Terminal=false
Categories=AudioVideo;Audio;Player;
X-IsoPhase-Release=true
DESKTOP
install -m644 player.desktop "$desktop"
echo "ISO PHASE is ready. Open it from Applications or run $entry"

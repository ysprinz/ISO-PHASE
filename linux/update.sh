#!/usr/bin/env bash
# User installs switch an atomic symlink. Live builds stage separately and keep their checkout.
set -euo pipefail
[[ $(uname -sm) == "Linux x86_64" ]] || { echo "This build requires x86-64 Linux." >&2; exit 1; }
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
config=${XDG_CONFIG_HOME:-"$HOME/.config"}/iso-phase
root="$data/iso-phase-releases"
entry="$HOME/.local/bin/iso-phase"
desktop="$data/applications/io.github.ysprinz.IsoPhase.desktop"
archive=iso-phase-linux-x86_64.tar.gz
releases=https://github.com/ysprinz/ISO-PHASE/releases
live=false
auto=false
if [[ ${1:-} == --live ]]; then
    [[ ${2:-} =~ ^[0-9a-f]{64}$ && ${3:-} =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || exit 2
    live=true
    fingerprint=$2
    source_version=$3
    root=${XDG_CACHE_HOME:-"$HOME/.cache"}/signal-frequency/releases
    config="$config/live"
    shift 3
fi

enabled() {
    if [[ -f "$config/auto-update" ]]; then
        grep -qx on "$config/auto-update"
    else
        [[ $live == false ]]
    fi
}
if [[ ${1:-} == --auto-update ]]; then
    case "${2:-status}" in
        on|off)
            mkdir -p "$config"
            pref=$(mktemp "$config/.auto-update.XXXXXXXX")
            printf '%s\n' "$2" >"$pref"
            mv -Tf "$pref" "$config/auto-update"
            ;;
        status) ;;
        *) echo "Usage: iso-phase --auto-update [on|off|status]" >&2; exit 2 ;;
    esac
    if enabled; then echo "Automatic updates on"; else echo "Automatic updates off"; fi
    exit 0
fi
if [[ ${1:-} == --background ]]; then
    enabled || exit 0
    auto=true
    shift
fi

if ! $live; then
    if [[ -e $entry || -L $entry ]]; then
        if [[ ! -L $entry || $(readlink "$entry") != "$root/current/iso-phase" ]]; then
            echo "Preserving your existing iso-phase command. Use its own --update option." >&2
            exit 1
        fi
    fi
    if [[ -f $desktop ]] && ! grep -Fxq 'X-IsoPhase-Release=true' "$desktop"; then
        echo "Preserving your custom or live desktop entry." >&2
        exit 1
    fi
    mkdir -p "$(dirname "$entry")" "$(dirname "$desktop")"
fi
mkdir -p "$root"
exec 9>"$root/update.lock"
flock -n 9 || { echo "An update is already running." >&2; exit 1; }
if $auto; then
    now=$(date +%s)
    checked=$(stat -c %Y "$root/checked" 2>/dev/null || echo 0)
    if (( now >= checked && now - checked < 86400 )); then exit 0; fi
    touch "$root/checked"
fi
tmp=$(mktemp -d "$root/.download.XXXXXXXX")
trap 'rm -rf -- "$tmp"' EXIT
version=
if [[ $# == 2 && $1 == --from ]]; then
    cp "$2/$archive" "$2/SHA256SUMS" "$tmp/"
elif [[ $# == 0 ]]; then
    fetch=(curl -fsSL --proto '=https' --connect-timeout 10 --max-time 180 --retry 2)
    latest=$("${fetch[@]}" -I -o /dev/null -w '%{url_effective}' "$releases/latest")
    version=${latest#"$releases/tag/v"}
    [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Unexpected release tag" >&2; exit 1; }
    installed=0.0.0
    if [[ -x "$root/current/ytm-rs" && -s "$root/current/VERSION" ]]; then
        installed=$(cat "$root/current/VERSION")
    fi
    if $live; then
        if [[ ! -f "$root/current/source" || $(cat "$root/current/source") != "$fingerprint" ]]; then
            installed=$source_version
        fi
        installed=$(printf '%s\n' "$installed" "$source_version" | sort -V | tail -1)
    fi
    newest=$(printf '%s\n' "$installed" "$version" | sort -V | tail -1)
    if [[ $newest != "$version" ]] || { [[ $installed == "$version" ]] && { $live || [[ -x $entry && -f $desktop ]]; }; }; then
        echo "ISO PHASE $installed is current."
        exit 0
    fi
    for file in SHA256SUMS "$archive"; do
        "${fetch[@]}" -o "$tmp/$file" "$releases/download/v$version/$file"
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
if [[ -n $version && $(cat "$pkg/VERSION") != "$version" ]]; then
    echo "Archive version does not match its release." >&2
    exit 1
fi
if ! ldd "$pkg/ytm-rs" >libs || grep -q 'not found' libs; then
    cat libs >&2
    echo "Required libraries unavailable. Current installation unchanged." >&2
    exit 1
fi
if $live; then
    printf '%s\n' "$fingerprint" >"$pkg/source"
    hash=$hash-$fingerprint
fi
if [[ ! -d "$root/$hash" ]]; then mv -T "$pkg" "$root/$hash"; fi
ln -s "$root/$hash" current
mv -Tf current "$root/current"
touch "$root/checked"
if $live; then
    echo "ISO PHASE staged for the next launch. Your source checkout is unchanged."
    exit 0
fi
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

#!/usr/bin/env bash
# Offline smoke test for both Linux launchers. Never use the real desktop profile.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME="$tmp/home with spaces" XDG_DATA_HOME="$tmp/data" XDG_CACHE_HOME="$tmp/cache" XDG_CONFIG_HOME="$tmp/config"
export PATH="$tmp:$PATH" FIXTURE="$tmp/server"
mkdir -p "$FIXTURE" "$HOME"
command="$HOME/.local/bin/iso-phase"
current="$XDG_DATA_HOME/iso-phase-releases/current"
live=(python3 linux/iso-phase-live.py)
cat >"$tmp/curl" <<'MOCK'
#!/usr/bin/env bash
set -eu
echo request >>"$FIXTURE/log"
if [[ ${FAIL:-} == 1 ]]; then exit 22; fi
url=${!#}
if [[ $url == */latest ]]; then
    echo "https://github.com/ysprinz/ISO-PHASE/releases/tag/v$(cat "$FIXTURE/tag")"
else
    [[ $url == */download/v"$(cat "$FIXTURE/tag")"/* ]]
    cp "$FIXTURE/${url##*/}" "${@: -2:1}"
fi
MOCK
chmod +x "$tmp/curl"
pkg=iso-phase-linux-x86_64
mkdir "$tmp/$pkg"
cp linux/{iso-phase,render.sh,update.sh} "$tmp/$pkg/"
cp /bin/true "$tmp/$pkg/ytm-rs"
cp assets/iso-phase/png/256.png "$tmp/$pkg/icon.png"
release() {
    echo "$1" >"$FIXTURE/tag"
    cp "$FIXTURE/tag" "$tmp/$pkg/VERSION"
    tar -czf "$FIXTURE/$pkg.tar.gz" -C "$tmp" "$pkg"
    (cd "$FIXTURE"; sha256sum "$pkg.tar.gz" >SHA256SUMS)
}
release 3.1.0
bash linux/update.sh --from "$FIXTURE"
[[ $(cat "$current/VERSION") == 3.1.0 ]]
"$command" --auto-update off
release 3.1.1
bash "$current/update.sh" --background
[[ ! -e "$FIXTURE/log" ]]
"$command" --auto-update on
touch -d '2 days ago' "$XDG_DATA_HOME/iso-phase-releases/checked"
"$command" --system
for i in {1..100}; do
    [[ $(cat "$current/VERSION") == 3.1.1 ]] && break
    sleep .05
done
[[ $(cat "$current/VERSION") == 3.1.1 ]]
bash "$current/update.sh" --background
[[ $(wc -l <"$FIXTURE/log") == 3 ]]
"$command" --update
[[ $(wc -l <"$FIXTURE/log") == 4 ]]
release 3.0.0
"$command" --update
[[ $(cat "$current/VERSION") == 3.1.1 ]]
release 3.1.2
echo broken >>"$FIXTURE/$pkg.tar.gz"
if "$command" --update; then exit 1; fi
if FAIL=1 "$command" --update; then exit 1; fi
[[ $(cat "$current/VERSION") == 3.1.1 ]]
release 3.1.2
"${live[@]}" --auto-update status | grep -q off
"${live[@]}" --auto-update on
"${live[@]}" --update
[[ $(cat "$XDG_CACHE_HOME/signal-frequency/releases/current/VERSION") == 3.1.2 ]]
[[ $(cat "$current/VERSION") == 3.1.1 ]]
python3 -B - <<'PY'
import runpy
m=runpy.run_path("linux/iso-phase-live.py")
assert m["staged_player"](m["revision"]()).name == "ytm-rs"
assert m["staged_player"]("edited") == m["APP"]
PY
echo "Linux update checks passed."

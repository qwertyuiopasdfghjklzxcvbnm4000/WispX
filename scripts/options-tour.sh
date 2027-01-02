#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
exe="$(realpath "${1:-target/debug/WispX}")"
out="$(realpath -m "${2:-artifacts/options-tour}")"
for tool in xvfb-run python3; do
    command -v "$tool" >/dev/null || { echo "$tool is not installed"; exit 1; }
done

root="$(mktemp -d /tmp/wispx-tour.XXXXXX)"
trap 'rm -rf "$root"' EXIT
mkdir -p "$root"/{.codex,config/WispX,data,cache,run}
chmod 700 "$root/run"
python3 - "$root" <<'EOF'
import base64, datetime, json, pathlib, sys

root = pathlib.Path(sys.argv[1])

def encode(value):
    return base64.urlsafe_b64encode(json.dumps(value).encode()).decode().rstrip("=")

token = f'{encode({"alg": "none"})}.{encode({"email": "ada.lovelace@example.com"})}.sig'
login = {"id_token": token, "access_token": "fixture", "account_id": "fixture"}
(root / ".codex/auth.json").write_text(json.dumps({"auth_mode": "chatgpt", "tokens": login}))

words = [220, 410, 330, 580, 760, 480, 640, 910, 720, 1050,
         880, 620, 1190, 940, 1320, 1010, 780, 1240, 1470, 1120]
today = datetime.date.today()
month = [today - datetime.timedelta(days=age) for age in range(29, -1, -1)]
days = [day for day in month if day.weekday() < 5 or day == today][-len(words):]
stats = {
    str(day): {"Words": count, "Dictations": -(-count // 75), "SpokenMs": count * 60000 // 145}
    for day, count in zip(days, words)
}
(root / "config/WispX/stats.json").write_text(json.dumps({"Days": stats}))
settings = {"Dictionary": ["WispX", "src/platform/linux/context.rs", "Maya Okonkwo"]}
(root / "config/WispX/settings.json").write_text(json.dumps(settings))
EOF

tour() {
    mkdir -p "$root/$1"
    env -u WAYLAND_DISPLAY -u DBUS_SESSION_BUS_ADDRESS -u CODEX_HOME -u APPDATA \
        HOME="$root" XDG_CONFIG_HOME="$root/config" XDG_DATA_HOME="$root/data" \
        XDG_CACHE_HOME="$root/cache" XDG_RUNTIME_DIR="$root/run" TMPDIR="$root/$1" \
        WISPX_TOUR_THEME="$1" \
        timeout 60 xvfb-run -a -n "$2" -s "-screen 0 1400x1100x24" "$exe" --options-tour "$out/$1"
}
tour light 120 &
light=$!
tour dark 160 &
dark=$!
wait "$light"
wait "$dark"

for theme in light dark; do
    count="$(find "$out/$theme" -name '*.png' -size +10k | wc -l)"
    [[ "$count" -eq 23 ]] || { echo "FAIL: $theme has $count of 23 pages"; exit 1; }
    if cmp -s "$out/$theme/1-account.png" "$out/$theme/1-account-revealed.png"; then
        echo "FAIL: revealing the email changed nothing ($theme)"
        exit 1
    fi
done
echo "ok: $out"

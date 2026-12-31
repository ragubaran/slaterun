#!/bin/sh
# install.sh must refuse an archive whose checksum is missing or wrong.
set -eu
cd "$(dirname "$0")"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT INT TERM

mkdir -p "$tmp/bin"
# Fake curl: the archive and SHA256SUMS come from $tmp.
cat > "$tmp/bin/curl" <<'CURL'
#!/bin/sh
while [ $# -gt 0 ]; do
  case "$1" in -o) out="$2"; shift ;; http*) url="$1" ;; esac
  shift
done
cp "$FIXTURES/${url##*/}" "$out"
CURL
chmod +x "$tmp/bin/curl"

case "$(uname -s)" in Linux) os=unknown-linux-gnu ;; *) os=apple-darwin ;; esac
case "$(uname -m)" in x86_64|amd64) arch=x86_64 ;; *) arch=aarch64 ;; esac
name="slaterun-v0.0.0-${arch}-${os}"
mkdir "$tmp/$name"
printf '#!/bin/sh\n' > "$tmp/$name/slaterun"
tar -czf "$tmp/$name.tar.gz" -C "$tmp" "$name"
if command -v sha256sum >/dev/null 2>&1; then sha() { sha256sum "$1"; }; else sha() { shasum -a 256 "$1"; }; fi
good="$(sha "$tmp/$name.tar.gz" | awk '{print $1}')"

run() {
  rm -rf "$tmp/out"
  FIXTURES="$tmp" PATH="$tmp/bin:$PATH" SLATERUN_VERSION=v0.0.0 \
    SLATERUN_INSTALL_DIR="$tmp/out" sh ./install.sh >/dev/null 2>&1
}
fail() { echo "FAIL: $1" >&2; exit 1; }

echo "$good  $name.tar.gz" > "$tmp/SHA256SUMS"
run && [ -x "$tmp/out/slaterun" ] || fail "good checksum must install"

echo "0000  $name.tar.gz" > "$tmp/SHA256SUMS"
run && fail "wrong checksum must not install"

echo "$good  other.tar.gz" > "$tmp/SHA256SUMS"
run && fail "missing checksum line must not install"
[ ! -e "$tmp/out/slaterun" ] || fail "missing checksum line left a binary"

echo "ok"

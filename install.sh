#!/bin/sh
set -eu
cd "$(dirname "$0")"
bin="${CARGO_HOME:-$HOME/.cargo}/bin"
if [ -f Cargo.toml ]; then
  command -v cargo >/dev/null || { echo "Install stable Rust from https://rustup.rs and retry." >&2; exit 1; }
  cargo install --locked --root "${CARGO_HOME:-$HOME/.cargo}" --path .
else
  mkdir -p "$bin"
  install -m 755 lc-solve lc-solve-app "$bin/"
fi
if [ "$(uname -s)" = Darwin ]; then
  app="$HOME/Applications/LC Solve.app"
  mkdir -p "$app/Contents/MacOS"
  install -m 755 "$bin/lc-solve-app" "$app/Contents/MacOS/lc-solve-app"
  cat >"$app/Contents/Info.plist" <<'PLIST'
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>lc-solve-app</string>
<key>CFBundleName</key><string>LC Solve</string>
<key>CFBundleIdentifier</key><string>com.ozgitelson.lcsolve</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>LSUIElement</key><true/>
</dict></plist>
PLIST
  codesign --force --sign - "$app"
  if [ -z "${CI:-}" ]; then open "$app"; fi
fi
echo "Installed LC Solve and its CLI in $bin."

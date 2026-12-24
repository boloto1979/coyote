default: check test

ui:
    cd ui && npm install --no-fund --no-audit && npm run build

check: ui
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cd ui && npm run check

test: ui
    cargo test --workspace

run *args: ui
    cargo run -p app-desktop -- {{args}}

cli *args:
    cargo run -q -p app-cli -- {{args}}

demo: ui
    #!/usr/bin/env bash
    set -euo pipefail
    export APP_DATA_DIR=$(mktemp -d)
    trap 'rm -rf "$APP_DATA_DIR"' EXIT
    cargo run -q -p app-cli -- --data-dir "$APP_DATA_DIR" add news.ycombinator.com
    python3 -c "import sqlite3, sys; db = sqlite3.connect(sys.argv[1]); db.execute('DELETE FROM articles'); db.commit()" "$APP_DATA_DIR/data.db"
    cargo run -q -p app-desktop -- --background

name := "coyote"
appid := "io.github.boloto1979.Coyote"
prefix := env("HOME") / ".local"
bin-dst := prefix / "bin" / name
desktop-dst := prefix / "share/applications" / appid + ".desktop"
applet-dst := prefix / "bin" / name + "-applet"
applet-desktop-dst := prefix / "share/applications" / appid + ".Applet.desktop"
service-dst := prefix / "share/dbus-1/services" / appid + ".service"
autostart-dst := env("XDG_CONFIG_HOME", env("HOME") / ".config") / "autostart" / appid + ".desktop"
icon-dst := prefix / "share/icons/hicolor/scalable/apps" / appid + ".svg"

install-local: install-app
    #!/usr/bin/env bash
    set -euo pipefail
    if command -v cosmic-panel > /dev/null; then
        just install-applet
    else
        echo "COSMIC panel not found: skipping the applet. Coyote will use the system tray."
    fi

install-app: ui
    cargo build --release -p app-desktop
    install -Dm0755 target/release/app-desktop {{bin-dst}}
    install -Dm0644 assets/images/coyote-icone.svg {{icon-dst}}
    install -Dm0644 data/app.desktop {{desktop-dst}}
    sed -i 's|^Exec=.*|Exec={{bin-dst}}|' {{desktop-dst}}
    install -Dm0644 data/app.service {{service-dst}}
    sed -i 's|^Exec=.*|Exec={{bin-dst}} --background|' {{service-dst}}
    -gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.ReloadConfig

install-applet:
    cargo build --release -p app-applet
    install -Dm0755 target/release/app-applet {{applet-dst}}
    install -Dm0644 data/applet.desktop {{applet-desktop-dst}}
    sed -i 's|^Exec=.*|Exec={{applet-dst}}|' {{applet-desktop-dst}}

uninstall-local:
    rm -f {{bin-dst}} {{desktop-dst}} {{icon-dst}} {{applet-dst}} {{applet-desktop-dst}} {{service-dst}} {{autostart-dst}}

voice-dir := env("HOME") / ".local/share" / name / "voice"
voice := "pt_BR-faber-medium.onnx"
voice-url := "https://huggingface.co/rhasspy/piper-voices/resolve/97f2183611472245675bc257b5849a85ad0e853e/pt/pt_BR/faber/medium"

setup-voice:
    mkdir -p {{voice-dir}}
    python3 -m venv {{voice-dir}}/venv
    {{voice-dir}}/venv/bin/pip install -q piper-tts==1.9.2
    curl -fL -o {{voice-dir}}/{{voice}} {{voice-url}}/{{voice}}
    curl -fL -o {{voice-dir}}/{{voice}}.json {{voice-url}}/{{voice}}.json
    echo "75e913eb463db0b6ac7ddf68d3e4c9ac19ace36dc3b710a81039b448352b8ffc  {{voice-dir}}/{{voice}}" | sha256sum -c
    echo "6b6801319e5a70aa4d75c63343515f55d1cd671ecd1ac511586bc16216812261  {{voice-dir}}/{{voice}}.json" | sha256sum -c

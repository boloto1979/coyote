#!/bin/sh
set -eu

directory="${XDG_DATA_HOME:-$HOME/.local/share}/coyote/voice"
voice="pt_BR-faber-medium.onnx"
source="https://huggingface.co/rhasspy/piper-voices/resolve/97f2183611472245675bc257b5849a85ad0e853e/pt/pt_BR/faber/medium"

mkdir -p "$directory"
cd "$directory"
python3 -m venv venv
venv/bin/pip install -q piper-tts==1.9.2
curl -fL -o "$voice" "$source/$voice"
curl -fL -o "$voice.json" "$source/$voice.json"
sha256sum -c <<EOF
75e913eb463db0b6ac7ddf68d3e4c9ac19ace36dc3b710a81039b448352b8ffc  $voice
6b6801319e5a70aa4d75c63343515f55d1cd671ecd1ac511586bc16216812261  $voice.json
EOF

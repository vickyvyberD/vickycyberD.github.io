#!/bin/sh
# C++ packs the map, Rust draws it, and one self-contained page comes out. Needs g++, rustc with the wasm32-unknown-unknown target, python3 and node.
set -e; cd "$(dirname "$0")"; OUT=${2:-../index.html}; B=${1:-$(mktemp -d)}; mkdir -p "$B"
g++ -std=c++20 -O2 -Wall -Wextra pack.cpp -o "$B/pack"; "$B/pack" board.json "$B/city.bin" "$B/tiles.json"
rustc --edition 2021 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=${OPT:-2} -C lto -C panic=abort -C strip=symbols city.rs -o "$B/city.wasm"
[ -f page.html ] || exit 0
python3 -I - "$B" "$OUT" <<'P'
import sys,base64,pathlib
b,out=map(pathlib.Path,sys.argv[1:]);s=pathlib.Path('page.html').read_text()
e=lambda p:base64.b64encode(pathlib.Path(p).read_bytes()).decode()
for k,v in {'/*RULES*/':pathlib.Path('rules.js').read_text(),'%WASM%':e(b/'city.wasm'),'%CITY%':e(b/'city.bin'),'%FONT%':e('jersey20.woff2'),'/*TILES*/[]':(b/'tiles.json').read_text().strip()}.items():
    assert s.count(k)==1,k;s=s.replace(k,v)
out.write_text(s);print(out,len(s.encode()),'bytes')
P
node check.mjs "$OUT"

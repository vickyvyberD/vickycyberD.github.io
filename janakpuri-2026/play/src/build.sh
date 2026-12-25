#!/bin/sh
# C++ packs the map; the page, the rules, the board and the pictures go into one self-contained file. Needs g++, python3 and node.
set -e; cd "$(dirname "$0")"; OUT=${2:-../index.html}; B=${1:-$(mktemp -d)}; mkdir -p "$B"
g++ -std=c++20 -O2 -Wall -Wextra pack.cpp -o "$B/pack"; "$B/pack" board.json "$B/city.bin" "$B/tiles.json"
python3 -I - "$B" "$OUT" <<'P'
import sys,base64,pathlib
b,out=map(pathlib.Path,sys.argv[1:]);T=lambda p:pathlib.Path(p).read_text();s=T('page.html')
e=lambda p:base64.b64encode(pathlib.Path(p).read_bytes()).decode()
for k,v in [('/*CSS*/',T('style.css')),('/*RULES*/',T('rules.js')),('/*SCENE*/',T('scene.js')),('%CITY%',e(b/'city.bin')),('%KALAM%',e('kalam.woff2')),('%MUKTA%',e('mukta.woff2')),('/*TILES*/[]',T(b/'tiles.json').strip()),('/*ART*/{}',T('art.json'))]:
    assert s.count(k)==1,k;s=s.replace(k,v)
out.write_text(s);print(out,len(s.encode()),'bytes')
P

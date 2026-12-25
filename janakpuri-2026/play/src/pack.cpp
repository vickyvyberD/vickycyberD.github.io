// Packs board.json (map geometry cut onto 79 hex tiles) into city.bin, then unpacks it again and checks nothing moved.
//   g++ -std=c++20 -O2 -Wall -Wextra pack.cpp -o pack && ./pack board.json city.bin tiles.json
// Format: whole metres, zigzag varints, every point stored as a step from the one before it.
#include <cmath>
#include <cstdint>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>
using namespace std;
struct P { int x, y; };
struct Shape { int tag = 0; vector<P> pts; };                 // tag: height in metres, or road class
struct Tile { int x = 0, y = 0; vector<Shape> b, p, r; };

struct Out { vector<uint8_t> v;
  void u(uint32_t n) { while (n > 127) { v.push_back(uint8_t(n | 128)); n >>= 7; } v.push_back(uint8_t(n)); }
  void s(int n) { u((uint32_t(n) << 1) ^ uint32_t(n >> 31)); } };
struct In { const vector<uint8_t>& v; size_t i = 0;
  uint32_t u() { uint32_t n = 0; for (int k = 0;; k += 7) { uint8_t c = v.at(i++); n |= uint32_t(c & 127) << k; if (c < 128) return n; } }
  int s() { uint32_t n = u(); return int(n >> 1) ^ -int(n & 1); } };

static vector<P> metres(const vector<double>& n, size_t from, bool ring) {      // decimetres to metres, repeats dropped
  vector<P> o;
  for (size_t i = from; i + 1 < n.size(); i += 2) { P p{int(lround(n[i] / 10)), int(lround(n[i + 1] / 10))}; if (o.empty() || o.back().x != p.x || o.back().y != p.y) o.push_back(p); }
  if (ring && o.size() > 1 && o.front().x == o.back().x && o.front().y == o.back().y) o.pop_back();
  return o;
}
static void put(Out& o, const vector<Shape>& list, P& at, bool tag) {
  o.u(uint32_t(list.size()));
  for (auto& s : list) { if (tag) o.u(uint32_t(s.tag)); o.u(uint32_t(s.pts.size())); P first = s.pts[0]; for (auto p : s.pts) { o.s(p.x - at.x); o.s(p.y - at.y); at = p; } if (!tag) continue; at = first; }
}
static vector<Shape> get(In& in, P& at, bool tag) {
  vector<Shape> l(in.u());
  for (auto& s : l) { if (tag) s.tag = int(in.u()); s.pts.resize(in.u()); for (auto& p : s.pts) { p.x = at.x + in.s(); p.y = at.y + in.s(); at = p; } if (tag) at = s.pts[0]; }
  return l;
}
static void nearest(vector<Shape>& l, P at) {                                   // visit shapes by closeness so the steps stay in one byte
  for (size_t i = 0; i < l.size(); i++) { size_t b = i; long best = 1L << 40; for (size_t j = i; j < l.size(); j++) { long dx = l[j].pts[0].x - at.x, dy = l[j].pts[0].y - at.y, d = dx * dx + dy * dy; if (d < best) { best = d; b = j; } } swap(l[i], l[b]); at = l[i].pts[0]; }
}
int main(int c, char** a) try {
  if (c != 4) throw runtime_error("usage: pack board.json city.bin tiles.json");
  ifstream f(a[1]); if (!f) throw runtime_error("cannot read board.json");
  vector<Tile> T; vector<Shape> M; ostringstream names; size_t dropped = 0; string line;
  while (getline(f, line)) {
    if (line.size() < 5 || line[1] != '"') continue;
    if (line.back() == ',') line.pop_back();
    const char k = line[2]; vector<double> n;
    if (k == 't') { char* e; const char* s = line.c_str() + 5; long q = strtol(s, &e, 10), r = strtol(e + 1, &e, 10); T.push_back({int(lround(300 * (q + r / 2.0))), int(lround(1.5 * 300 / sqrt(3.0) * r)), {}, {}, {}}); names << (T.size() > 1 ? ",\n" : "[\n") << line; continue; }
    size_t i = 5; if (k == 'm') i = 9;                                          // ["m","B",...
    const char* s = line.c_str() + i; while (*s && *s != ']') { char* e; n.push_back(strtod(s, &e)); if (e == s) throw runtime_error("bad number: " + line.substr(0, 40)); s = *e == ',' ? e + 1 : e; }
    if (k == 'm') { M.push_back({line[6] == 'B' ? 0 : 1, metres(n, 0, false)}); continue; }
    Tile& t = T.at(size_t(n[0])); Shape h;
    if (k == 'b') h = {int(lround(n[1] / 10)), metres(n, 2, true)}; else if (k == 'p') h = {0, metres(n, 1, true)}; else h = {int(n[1]), metres(n, 2, false)};
    if (h.pts.size() < (k == 'r' ? 2u : 3u)) { dropped++; continue; }
    (k == 'b' ? t.b : k == 'p' ? t.p : t.r).push_back(h);
  }
  Out o; o.u(uint32_t(T.size())); P at{0, 0};
  for (auto& t : T) { nearest(t.b, {t.x, t.y}); nearest(t.r, {t.x, t.y}); o.s(t.x - at.x); o.s(t.y - at.y); at = {t.x, t.y}; put(o, t.b, at, true); at = {t.x, t.y}; put(o, t.p, at, false); at = {t.x, t.y}; put(o, t.r, at, true); at = {t.x, t.y}; }
  at = {0, 0}; put(o, M, at, true);
  // read it back
  In in{o.v}; size_t nb = 0, np = 0, nr = 0, pts = 0; at = {0, 0};
  auto same = [&](const vector<Shape>& x, const vector<Shape>& y) { if (x.size() != y.size()) throw runtime_error("count differs"); for (size_t i = 0; i < x.size(); i++) { if (x[i].tag != y[i].tag || x[i].pts.size() != y[i].pts.size()) throw runtime_error("shape differs"); for (size_t j = 0; j < x[i].pts.size(); j++, pts++) if (x[i].pts[j].x != y[i].pts[j].x || x[i].pts[j].y != y[i].pts[j].y) throw runtime_error("point differs"); } };
  if (in.u() != T.size()) throw runtime_error("tile count differs");
  for (auto& t : T) { at.x += in.s(); at.y += in.s(); P home = at; if (home.x != t.x || home.y != t.y) throw runtime_error("tile moved"); same(get(in, at, true), t.b); at = home; same(get(in, at, false), t.p); at = home; same(get(in, at, true), t.r); at = home; nb += t.b.size(); np += t.p.size(); nr += t.r.size(); }
  at = {0, 0}; same(get(in, at, true), M); if (in.i != o.v.size()) throw runtime_error("bytes left over");
  ofstream(a[2], ios::binary).write(reinterpret_cast<const char*>(o.v.data()), streamsize(o.v.size())); ofstream(a[3]) << names.str() << "\n]\n";
  cout << T.size() << " tiles, " << nb << " buildings, " << np << " parks, " << nr << " roads, " << M.size() << " metro pieces, " << pts << " points, " << dropped << " too small to draw, " << o.v.size() << " bytes, round trip exact\n";
} catch (const exception& e) { cerr << "pack: " << e.what() << "\n"; return 1; }

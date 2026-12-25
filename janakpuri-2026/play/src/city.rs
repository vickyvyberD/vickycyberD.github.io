//! Draws Janakpuri as pixel art into a plain RGBA buffer. No libraries, no allocator, no GPU.
//!   rustc +stable --edition 2021 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=z -C lto -C panic=abort -C strip=symbols city.rs -o city.wasm
//! The page copies city.bin into `inbuf`, calls `load`, writes the state of each tile into `state`, then calls `view` and `render`.
#![no_std]
#![allow(static_mut_refs)]
#[panic_handler]
fn oops(_: &core::panic::PanicInfo) -> ! { core::arch::wasm32::unreachable() }

// Stable Rust keeps these three behind the full standard library, which would double the file.
fn floor(x: f32) -> f32 { let i = x as i32 as f32; if i > x { i - 1. } else { i } }
fn near(x: f32) -> f32 { floor(x + 0.5) }
fn sqrt(x: f32) -> f32 { if x <= 0. { return 0. } let mut r = f32::from_bits((x.to_bits() >> 1) + 0x1fbd1df5); for _ in 0..3 { r = (r + x / r) / 2. } r }

const MAXPX: usize = 1100 * 900;
const NT: usize = 96; // tiles
const NS: usize = 6000; // shapes
const NP: usize = 20000; // points
const NV: usize = 170; // things that move
const RW: usize = 120;
const RH: usize = 72;
const HEX: f32 = 173.205;

const fn c(h: u32) -> u32 { 0xff000000 | (h & 255) << 16 | (h & 0xff00) | h >> 16 & 255 }
const INK: u32 = c(0x1d1a22);
const WHITE: u32 = c(0xffffff);
const YELLOW: u32 = c(0xf7c51e);
const HAZ: [u32; 5] = [0, c(0x7a5747), c(0xe8701a), c(0x1f7fc0), c(0xc4157a)];
const WALLS: [u32; 8] = [c(0xf2a7a0), c(0xf6d58a), c(0x9fd3c4), c(0xf4ead2), c(0xa9c3ea), c(0xe99a68), c(0xd9b6dd), c(0xf7efe2)];
const PAINT: [u32; 6] = [c(0xd63b2f), c(0xf4f1ea), c(0x2f62c4), c(0x3a3a44), c(0xb9bfc9), c(0xf0a52b)];

/// Sprites, one letter per pixel. Everything faces left; `v` takes the vehicle's own paint, `d` a darker shade of it.
const SPR: [&[&str]; 14] = [
    &["..yyyyyyy...", ".yyyyyyyyy..", ".cckyykkyyy.", "cckkyskkkgg.", "cgkkgsskkggg", "gggggggggggg", "wggwgggggwgr", ".kkk.ggg.kkk", ".kkk.....kkk"],
    &["....vvvvvv....", "...vccvccvv...", "..vcccvcccvv..", "vvvvvvvvvvvvvv", "yvvvvvvvvvvvvr", "ddkkddddddkkdd", "..kk......kk.."],
    &[".vvvvvvvvvvvvvvvvvvvvvv.", "vvvvvvvvvvvvvvvvvvvvvvvv", "vccvcccvcccvcccvcccvccdv", "vccvcccvcccvcccvcccvccdv", "vccvcccvcccvcccvcccvccdv", "wwwwwwwwwwwwwwwwwwwwwwww", "vvvvvvvvvvvvvvvvvvvvvvvv", "yvvvvvvvvvvvvvvvvvvvvvvr", "ddkkkddddddddddddkkkdddd", "..kkk............kkk...."],
    &["..rr....", "..rs....", "..vvv...", "wvsvvv..", ".k.bbb..", ".kodbbnn", ".kooooo.", "kk.oookk", "kk....kk"],
    &["k.k..........", "www..........", "wwwwwwwwwww..", "kwwnnwwwnnwwk", "swwwnnwwwwwwk", "...wwwwwwww.k", "...ww...ww...", "...w.w..w.w..", "...k.k..k.k.."],
    &[".kk.", ".ss.", "vvvv", "vvvv", ".bb.", ".bb.", ".k.k"],
    // seen from the front or back
    &[".yyyyyy.", "yyyyyyyy", "ykccccky", "gkccsskg", "gggggggg", "gwggggwg", "gggkkggg", "kk.kk.kk"],
    &["..vvvv..", ".vccccv.", ".vccccv.", "vvvvvvvv", "wvvvvvvw", "dddddddd", "kk....kk"],
    &[".vvvvvvvv.", "vvkkkkkkvv", "vvyyyyyyvv", "vccccccccv", "vccccccccv", "vccccccccv", "vwwwwwwwwv", "vvvvvvvvvv", "yvvvvvvvvy", "dddddddddd", ".kk....kk."],
    // furniture
    &["....lll....", "..lllllll..", ".lllllhlll.", "lllhlllllll", "lmlllllllml", "mllllhlllmm", ".mmllllmmm.", "..mmmmmmm..", ".....n.....", "....nn.....", "....nn....."],
    &["..ll..", ".llhl.", "llllll", ".mllm.", "..n...", "..n..."],
    &["rwrwrwrwrwrw", "rwrwrwrwrwrw", "rwrwrwrwrwrw", "n..s....k..n", "n.vv...oo..n", "nnnnnnnnnnnn", "nyyynnooonnn", "nnnnnnnnnnnn"],
    &["....kkkk....", "....kkkk....", "..wwwwwwww..", ".wwwwwwwwww.", "wwwwwppwwwww", "wccwwppwwccw", "wccpppppppcw", "wwwpppppppww", "wccwwppwwccw", "wccwwppwwccw", "wwwwwkkwwwww", "wwwwwkkwwwww"],
    &["ccccccccccccc", "ccccccccccccc", "b...........b", "b...s.......b", "b...vv..s...b", "b...bb.oo...b", "b..nnnnnnn..b", "b...n...n...b"],
];
/// Round signs for places that matter to the rules
const SIGN: [&[&str]; 3] = [
    &["..bbbbb..", ".bbbbbbb.", "bwbbbbbwb", "bwwbbbwwb", "bwbwbwbwb", "bwbbwbbwb", "bwbbbbbwb", ".bbbbbbb.", "..bbbbb.."],
    &["..ooooo..", ".oowwwoo.", "oowooowoo", "owwwwwwwo", "owwwwwwwo", "owwwwwwwo", "owwwwwwwo", ".ooooooo.", "..ooooo.."],
    &["..ppppp..", ".pppwppp.", "ppppwpppp", "ppppwpppp", "pwwwwwwwp", "ppppwpppp", "ppppwpppp", ".pppwppp.", "..ppppp.."],
];

#[derive(Clone, Copy)]
struct Shape { at: u16, n: u16, tile: u8, tag: u8, near: u8, hue: u8, cx: i16, cy: i16 }
#[derive(Clone, Copy)]
struct Mover { road: u16, seg: u16, along: f32, back: bool, kind: u8, hue: u8, x: f32, y: f32, dx: f32, dy: f32 }
#[derive(Clone, Copy)]
struct Item { next: u16, kind: u8, i: u16 }

struct World {
    px: [u32; MAXPX], radar: [u32; RW * RH], inbuf: [u8; 80000], state: [[u8; 10]; NT],
    shape: [Shape; NS], pts: [(i16, i16); NP], tile: [(i16, i16); NT], order: [u8; NT],
    head: [u16; 1200], item: [Item; 5000], mover: [Mover; NV], span: [(i16, i16, i16); 4096],
    nt: usize, ns: usize, np: usize, b1: usize, p1: usize, r1: usize, items: usize, spans: usize, seed: u32,
    w: i32, h: i32, mpp: f32, ca: f32, sa: f32, ou: f32, ov: f32, to_radar: bool,
}
static mut G: World = unsafe { core::mem::zeroed() };
const SQUASH: f32 = 0.74;

impl World {
    fn rnd(&mut self) -> u32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5; self.seed }
    // ---- pixels ----
    fn dot(&mut self, x: i32, y: i32, k: u32) {
        if self.to_radar { if x >= 0 && y >= 0 && x < RW as i32 && y < RH as i32 { self.radar[y as usize * RW + x as usize] = k } }
        else if x >= 0 && y >= 0 && x < self.w && y < self.h { self.px[(y * self.w + x) as usize] = k }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, k: u32) { for j in y..y + h { for i in x..x + w { self.dot(i, j, k) } } }
    fn line(&mut self, a: (i32, i32), b: (i32, i32), k: u32, dash: i32, off: i32) {
        let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
        if a.0.max(b.0) < 0 || a.1.max(b.1) < 0 || a.0.min(b.0) > self.w || a.1.min(b.1) > self.h { return }
        let (sx, sy) = (if a.0 < b.0 { 1 } else { -1 }, if a.1 < b.1 { 1 } else { -1 });
        let (mut x, mut y, mut e, mut n) = (a.0, a.1, dx + dy, off);
        loop {
            if dash == 0 || n % (dash * 2) < dash { self.dot(x, y, k) }
            if x == b.0 && y == b.1 { break }
            n += 1; let t = 2 * e;
            if t >= dy { e += dy; x += sx }
            if t <= dx { e += dx; y += sy }
        }
    }
    /// Work out which pixels a polygon covers; `paint` can then stamp it at any offset
    fn cover(&mut self, p: &[(i32, i32)]) {
        self.spans = 0;
        let (mut lo, mut hi, mut xl, mut xh) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
        for q in p { lo = lo.min(q.1); hi = hi.max(q.1); xl = xl.min(q.0); xh = xh.max(q.0) }
        let (w, h) = if self.to_radar { (RW as i32, RH as i32) } else { (self.w, self.h) };
        if xh < 0 || hi < -40 || xl > w || lo > h + 60 { return }
        if hi - lo < 1 || xh - xl < 1 { self.span[0] = (lo as i16, xl as i16, xh.max(xl + 1) as i16); self.spans = 1; return }
        for y in lo.max(-40)..hi.min(h + 60) {
            let (mut xs, mut n) = ([0i32; 32], 0); let mut j = p.len() - 1;
            for i in 0..p.len() {
                let (a, b) = (p[i], p[j]); j = i;
                if (a.1 > y) != (b.1 > y) && n < 32 {
                    let x = near(a.0 as f32 + (y as f32 + 0.5 - a.1 as f32) * (b.0 - a.0) as f32 / (b.1 - a.1) as f32) as i32;
                    let mut m = n; while m > 0 && xs[m - 1] > x { xs[m] = xs[m - 1]; m -= 1 }
                    xs[m] = x; n += 1;
                }
            }
            let mut i = 0;
            while i + 1 < n { if self.spans < 4096 && xs[i + 1] > xs[i] { self.span[self.spans] = (y as i16, xs[i].max(-1) as i16, xs[i + 1].min(w) as i16); self.spans += 1 } i += 2 }
        }
    }
    /// Stamp the covered pixels moved down by `dy`, mixing in `b` for `mix` of every 16 pixels
    fn paint(&mut self, dy: i32, a: u32, b: u32, mix: i32) {
        for s in 0..self.spans { let (y, x0, x1) = self.span[s]; let y = y as i32 + dy; for x in x0 as i32..x1 as i32 { let k = if mix > 0 && self.grain(x, y) < mix { b } else { a }; self.dot(x, y, k) } }
    }
    /// Ordered 4 by 4 dither that sticks to the map, not to the screen
    fn grain(&self, x: i32, y: i32) -> i32 { let (x, y) = if self.to_radar { (x, y) } else { (x + self.ou as i32, y - self.ov as i32) }; const B: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]; B[((y & 3) * 4 + (x & 3)) as usize] }
    fn blit(&mut self, s: &[&str], x: i32, y: i32, flip: bool, v: u32) { // x, y: middle of the sprite's feet
        let w = s[0].len() as i32; let (x0, y0) = (x - w / 2, y - s.len() as i32);
        if x0 > self.w || y0 > self.h || x0 + w < 0 || y < 0 { return }
        for (j, row) in s.iter().enumerate() { for (i, ch) in row.bytes().enumerate() {
            let k = match ch { b'k' => INK, b'w' => WHITE, b'y' => YELLOW, b'g' => c(0x1c8a4b), b'r' => c(0xd63b2f), b'b' => c(0x2f62c4), b'c' => c(0xa6dbe8), b'n' => c(0x8a5a3a), b's' => c(0xa8683f), b'o' => c(0xe8701a),
                b'p' => HAZ[4], b'l' => c(0x4f9a3a), b'h' => c(0x86c04e), b'm' => c(0x2f6e35), b'v' => v, b'd' => shade(v, 11), _ => continue };
            let i = i as i32; self.dot(x0 + if flip { w - 1 - i } else { i }, y0 + j as i32, k)
        } }
    }
    // ---- map to screen ----
    fn to(&self, x: f32, y: f32) -> (i32, i32) {
        let (u, v) = (x * self.ca + y * self.sa, -x * self.sa + y * self.ca);
        (floor(u / self.mpp) as i32 - self.ou as i32 + if self.to_radar { RW as i32 } else { self.w } / 2, self.ov as i32 - floor(v * SQUASH / self.mpp) as i32 + if self.to_radar { RH as i32 } else { self.h } / 2)
    }
    fn hex(&self, t: usize, k: f32) -> [(i32, i32); 6] {
        let (x, y) = (self.tile[t].0 as f32, self.tile[t].1 as f32); let r = HEX * k; let q = r * 0.8660254;
        [self.to(x, y + r), self.to(x + q, y + r / 2.), self.to(x + q, y - r / 2.), self.to(x, y - r), self.to(x - q, y - r / 2.), self.to(x - q, y + r / 2.)]
    }
    fn outline(&self, s: Shape, dy: i32) -> ([(i32, i32); 160], usize) {
        let mut o = [(0, 0); 160]; let n = (s.n as usize).min(160);
        for i in 0..n { let p = self.pts[s.at as usize + i]; let q = self.to(p.0 as f32, p.1 as f32); o[i] = (q.0, q.1 + dy) }
        (o, n)
    }
    fn lift(&self, t: usize) -> i32 { self.state[t][7] as i8 as i32 }
    /// Ground colour of a tile: its condition, or how short of shelter it is while something is being placed
    fn ground(&self, t: usize) -> (u32, u32, i32) {
        let s = self.state[t];
        if s[1] > 0 { let k = toward(c(0xf4ecdf), HAZ[(s[1] as usize).min(4)], [0, 5, 10, 16][(s[2] & 3) as usize]); return (k, k, 0) }
        const G: [u32; 6] = [c(0x3b3340), c(0x5c4a50), c(0x86695f), c(0xb08e74), c(0xd3b48c), c(0xe9d3a6)];
        let v = s[0].min(100) as i32 * 80 / 100; let i = (v / 16).min(4) as usize;
        (G[i], G[i + 1], v - i as i32 * 16)
    }
    // ---- one frame ----
    fn push(&mut self, y: i32, kind: u8, i: usize) {
        if y < 0 || y >= 1200 || self.items >= 5000 { return }
        self.item[self.items] = Item { next: self.head[y as usize], kind, i: i as u16 }; self.items += 1; self.head[y as usize] = self.items as u16;
    }
    fn draw(&mut self, ms: i32, back: u32, back2: u32) {
        self.to_radar = false; let (w, h, m) = (self.w, self.h, self.mpp); let tile = 300. / m; // tile width in pixels
        for y in 0..h { for x in 0..w { let k = if self.grain(x, y) == 0 && ((x + self.ou as i32) >> 2) * 7 + ((y - self.ov as i32) >> 2) * 13 & 7 < 3 { back2 } else { back }; self.px[(y * w + x) as usize] = k } }
        // slabs, far side first
        let deep = (34. / m) as i32 + 2;
        for o in 0..self.nt { let t = self.order[o] as usize; let p = self.hex(t, 0.975); self.cover(&p); let l = self.lift(t); if self.spans == 0 { continue }
            let (a, b, mix) = self.ground(t); let side = shade(if mix > 7 { b } else { a }, 9);
            for d in (1..=deep).rev() { self.paint(d + l, if d == deep { shade(side, 10) } else { side }, side, 0) }
            self.paint(l, a, b, mix) }
        for i in self.b1..self.p1 { let s = self.shape[i]; let t = s.tile as usize; let (o, n) = self.outline(s, self.lift(t)); self.cover(&o[..n]); let sick = self.state[t][0] < 35; self.paint(0, if sick { c(0x7d8350) } else { c(0x76ad4c) }, if sick { c(0x5f6541) } else { c(0x5a9440) }, 4) }
        // roads: thin ones first so main roads lie on top
        const RWID: [f32; 5] = [30., 23., 15., 8., 5.];
        for class in (0..5usize).rev() { let wide = RWID[class] / m; if wide < 0.55 { continue }
            for i in self.p1..self.r1 { let s = self.shape[i]; if s.tag as usize != class { continue }
                let (o, n) = self.outline(s, self.lift(s.tile as usize)); let k = if class > 2 { let (a, b, x) = self.ground(s.tile as usize); shade(if x > 7 { b } else { a }, 13) } else { c(0x55525e) };
                for j in 0..n - 1 { self.road(o[j], o[j + 1], wide, k) }
                if class < 2 && wide > 5. { for j in 0..n - 1 { self.line(o[j], o[j + 1], if class == 0 { YELLOW } else { WHITE }, 3, 0) } } } }
        for i in self.r1..self.ns { let s = self.shape[i]; let (o, n) = self.outline(s, 0); for j in 0..n - 1 { let k = if s.tag == 0 { c(0x2f62c4) } else { c(0xb3126d) }; self.line(o[j], o[j + 1], k, 0, 0); if m < 6. { self.line((o[j].0, o[j].1 + 1), (o[j + 1].0, o[j + 1].1 + 1), k, 3, 0) } } }
        // outlines for the tile in hand
        for want in 1..3u8 { for t in 0..self.nt { if self.state[t][8] == want { let mut p = self.hex(t, 0.95); for q in p.iter_mut() { q.1 += self.lift(t) } for e in 0..6 { let (a, b) = (p[e], p[(e + 1) % 6]); let k = if want == 2 { INK } else { WHITE };
            self.line(a, b, k, if want == 1 { 4 } else { 0 }, ms / 90 % 8); self.line((a.0, a.1 + 1), (b.0, b.1 + 1), k, if want == 1 { 4 } else { 0 }, ms / 90 % 8) } } } }
        // everything that stands up, sorted by the row its feet are on
        self.head[..h as usize + 60].fill(0); self.items = 0;
        for i in 0..self.b1 { let s = self.shape[i]; if self.state[s.tile as usize][3] > 0 && s.near < 88 { continue } let q = self.to(s.cx as f32, s.cy as f32); if q.0 > -40 && q.0 < w + 40 && q.1 > -20 { self.push(q.1, 0, i) } }
        if tile > 44. { for i in 0..NV { let v = self.mover[i]; let q = self.to(v.x, v.y); if q.0 > -20 && q.0 < w + 20 { self.push(q.1, 1, i) } } }
        for t in 0..self.nt { let q = self.to(self.tile[t].0 as f32, self.tile[t].1 as f32); if self.state[t][3] > 0 { self.push(q.1 + (tile * 0.1) as i32, 2, t) } if self.state[t][5] > 0 { self.push(q.1 + (tile * 0.27) as i32, 3, t) } if self.state[t][6] > 0 { self.push((q.1 + (tile * 0.3) as i32).max(0), 4, t) } }
        for y in 0..h as usize + 60 { let mut n = self.head[y]; while n > 0 { let it = self.item[n as usize - 1]; n = it.next; let i = it.i as usize;
            match it.kind { 0 => self.house(self.shape[i]), 1 => self.moving(i, ms), 2 => self.piece(i, y as i32, tile, ms), 3 => { let x = self.to(self.tile[i].0 as f32, self.tile[i].1 as f32).0; self.pipe(x, y as i32 + self.lift(i), (tile * 0.26) as i32) } _ => if tile > 60. && self.state[i][6] & 2 > 0 { let x = self.to(self.tile[i].0 as f32, self.tile[i].1 as f32).0; let l = self.lift(i); self.blit(SPR[11], x + (tile * 0.3) as i32, y as i32 + l, false, PAINT[i % 6]) } } } }
        for t in 0..self.nt { let q = self.to(self.tile[t].0 as f32, self.tile[t].1 as f32); let f = self.state[t][6]; let mut x = q.0 - (((f & 1) + (f >> 1 & 1) + (f >> 2 & 1)) as i32 - 1) * 5; let y = q.1 + self.lift(t) - (tile * 0.25) as i32 + ((ms / 260 + t as i32) % 4 == 0) as i32;
            for k in 0..3 { if f >> k & 1 > 0 && !(k == 2 && self.state[t][3] > 0) { if tile > 40. { self.blit(SIGN[k], x, y, false, 0) } else { self.rect(x - 2, y - 4, 4, 4, INK); self.rect(x - 1, y - 3, 2, 2, [c(0x7fb0ff), YELLOW, c(0xff7ac0)][k]) } x += 10 } } }
    }
    fn road(&mut self, a: (i32, i32), b: (i32, i32), wide: f32, k: u32) {
        if wide < 1.6 { return self.line(a, b, k, 0, 0) }
        let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32); let l = sqrt(dx * dx + dy * dy).max(1.); let (nx, ny) = (-dy / l * wide / 2., dx / l * wide / 2. * 0.86); let (ex, ey) = (dx / l * wide * 0.3, dy / l * wide * 0.3);
        let r = |x: f32, y: f32| (near(x) as i32, near(y) as i32); let (ax, ay, bx, by) = (a.0 as f32 - ex, a.1 as f32 - ey, b.0 as f32 + ex, b.1 as f32 + ey);
        self.cover(&[r(ax + nx, ay + ny), r(ax - nx, ay - ny), r(bx - nx, by - ny), r(bx + nx, by + ny)]); self.paint(0, k, k, 0)
    }
    fn house(&mut self, s: Shape) {
        let t = s.tile as usize; let cond = self.state[t][0] as i32; let (o, n) = self.outline(s, self.lift(t)); self.cover(&o[..n]); if self.spans == 0 { return }
        let tall = ((s.tag as f32 * 2.1 / self.mpp) as i32).clamp(1, 60); let sick = ((55 - cond) / 6).clamp(0, 9);
        let wall = toward(WALLS[s.hue as usize & 7], c(0x4d4450), sick); let side = shade(wall, 12); let glass = if cond < 20 { INK } else { c(0x4b5a72) }; let big = self.mpp < 4.2;
        self.paint_shadow(tall / 2);
        let (y0, y1) = (self.span[0].0, self.span[self.spans - 1].0);
        for d in 0..tall { let win = big && d % 4 == 2 && d < tall - 1; for i in 0..self.spans { let (y, a, b) = self.span[i]; if d > 0 && y < y1 - 1 && i + 6 < self.spans { continue } for x in a as i32..b as i32 { let k = if win && (x + self.ou as i32) % 3 == 0 && x > a as i32 && x < b as i32 - 1 { glass } else { side }; self.dot(x, y as i32 - d, k) } } }
        self.paint(-tall, wall, wall, 0);
        if big && y1 - y0 > 3 { for i in 0..self.spans { let (y, a, b) = self.span[i]; let k = shade(wall, 18); self.dot(a as i32, y as i32 - tall, k); if y == y0 { for x in a..b { self.dot(x as i32, y as i32 - tall, k) } } }
            if s.hue & 0x18 != 0 { let (y, a, b) = self.span[self.spans / 2]; let x = (a + b) as i32 / 2; if b - a > 5 { self.rect(x, y as i32 - tall - 3, 3, 3, INK); self.dot(x, y as i32 - tall - 3, c(0x5a5666)) } } } // the black water tank on every Delhi roof
    }
    fn paint_shadow(&mut self, off: i32) { for i in 0..self.spans { let (y, _, b) = self.span[i]; let y = y as i32; for x in b as i32..b as i32 + off.min(9) { if x >= 0 && y >= 0 && x < self.w && y < self.h { let j = (y * self.w + x) as usize; self.px[j] = shade(self.px[j], 12) } } } }
    fn moving(&mut self, i: usize, ms: i32) {
        let v = self.mover[i]; let near_tile = self.closest(v.x, v.y); let q = self.to(v.x, v.y); let l = near_tile.map_or(0, |t| self.lift(t)); let (u, w) = (v.dx * self.ca + v.dy * self.sa, -v.dx * self.sa + v.dy * self.ca);
        let hop = if v.kind == 0 || v.kind == 3 { (ms / 110 + i as i32 * 3) % 5 / 4 } else { 0 }; let side = u * u > w * w * 0.7 || v.kind > 2; let k = PAINT[v.hue as usize % 6];
        let (x, y) = (q.0, q.1 + l - hop + 2);
        self.blit(SPR[if side { v.kind as usize } else { 6 + v.kind as usize }], x, y, u > 0., if v.kind == 2 { [c(0x2f8fd0), c(0xd63b2f), c(0x1c8a4b)][v.hue as usize % 3] } else { k })
    }
    fn closest(&self, x: f32, y: f32) -> Option<usize> { let mut b = (HEX * HEX, None); for t in 0..self.nt { let (a, e) = (self.tile[t].0 as f32 - x, self.tile[t].1 as f32 - y); let d = a * a + e * e; if d < b.0 { b = (d, Some(t)) } } b.1 }
    fn pipe(&mut self, x: i32, y: i32, w: i32) {
        let (r, a) = ((w / 6).clamp(2, 8), HAZ[3]); self.rect(x - w / 2, y - r * 2, w, r * 2, a); self.rect(x - w / 2, y - r * 2, w, (r / 2).max(1), c(0x7cc4f0)); self.rect(x - w / 2, y - (r / 2).max(1), w, (r / 2).max(1), c(0x124c78));
        for e in [-w / 2, w / 2 - 1] { self.rect(e + x - 1, y - r * 2 - 1, 3, r * 2 + 2, c(0x124c78)) } self.rect(x - w / 2 - 2, y - r * 2 + 1, 1, r * 2 - 1, INK)
    }
    fn piece(&mut self, t: usize, y: i32, tile: f32, ms: i32) {
        let x = self.to(self.tile[t].0 as f32, self.tile[t].1 as f32).0; let y = y + self.lift(t); let s = self.state[t]; let (rx, ry) = ((tile * 0.27) as i32, (tile * 0.16) as i32); let cy = y - ry / 2;
        for j in -ry..=ry { let w = (sqrt((1. - (j * j) as f32 / (ry * ry + 1) as f32).max(0.)) * rx as f32) as i32; self.rect(x - w, cy + j, w * 2, 1, if s[3] == 2 { c(0x9c7a4a) } else { c(0xd8d2c6) }); if s[3] != 2 && w > 3 && j & 3 == 0 { for i in (-w..w).step_by(4) { self.dot(x + i, cy + j, c(0xb9b2a6)) } } }
        match s[3] {
            1 if tile < 30. => self.blit(SPR[8], x, cy + 5, false, c(0x1c9a5a)),
            2 if tile < 30. => self.blit(SPR[10], x, cy + 3, false, 0),
            4 if tile < 30. => self.blit(SIGN[2], x, cy + 4, false, 0),
            1 => { if tile > 70. { self.blit(SPR[13], x - rx / 3, cy - 1, false, PAINT[t % 6]) } let go = if tile > 70. { ((ms / 60 + t as i32 * 40) % 240 - 200).max(0) / 10 } else { 0 }; self.blit(SPR[2], x + 1 + if go > 2 { 4 - go } else { go }, cy + ry / 2 + 3, false, c(0x1c9a5a)) }
            2 => { const P: [(i32, i32); 9] = [(0, -8), (-6, -5), (6, -5), (-9, 0), (0, 0), (9, -1), (-5, 5), (5, 5), (0, 8)]; let grown = s[4]; for (i, p) in P.iter().enumerate() { if tile < 60. && i % 3 != 1 { continue } let sway = ((ms / 420 + i as i32 + t as i32) % 5 == 0) as i32; self.blit(if grown >= 2 { SPR[9] } else { SPR[10] }, x + p.0 * rx / 11 + sway, cy + p.1 * ry / 10 + if grown >= 2 { 5 } else { 2 }, i & 1 == 1, 0); if grown == 0 && i & 1 == 0 { self.dot(x + p.0 * rx / 11, cy + p.1 * ry / 10, WHITE) } } }
            3 => { let w = rx * 3 / 2; self.pipe(x, cy, w); self.pipe(x, cy + ry * 2 / 3 + 1, w); if tile > 60. && (ms / 300 + t as i32) % 3 > 0 { self.rect(x - w / 2 - 5, cy + ry / 2, 3, 2, c(0x7cc4f0)) } }
            _ => { self.blit(SPR[12], x, cy + ry / 2, false, 0); if tile > 70. { self.blit(SPR[5], x - 10, cy + ry / 2 + 2, false, PAINT[t % 6]); self.blit(SPR[5], x + 10, cy + ry / 2 + 1, true, PAINT[(t + 2) % 6]) } }
        }
    }
    /// Haze, glare and rain, drawn over the city as dithered pixels
    fn air(&mut self, ms: i32, smog: i32, heat: i32, wet: i32) {
        let (w, h) = (self.w, self.h);
        if heat > 0 { for y in 0..h { let s = ((ms / 90 + y) % 24 < heat && y % 3 == 0) as usize; let r = (y * w) as usize; if s > 0 { self.px.copy_within(r..r + w as usize - 1, r + 1) } } }
        if smog + heat > 0 { for y in 0..h { for x in 0..w { let i = (y * w + x) as usize; let p = self.px[i];
            let drift = ((x + ms / 70) >> 4) * 5 + ((y + ms / 160) >> 3) * 3; let puff = (drift ^ (drift >> 2)) & 3; let mut p = toward(p, c(0xe08a2a), heat / 3); p = toward(p, c(0x9c8371), (smog * (2 + puff) / 7).min(11)); self.px[i] = p } } }
        if wet > 0 { let n = w * h / 5200 * wet; for i in 0..n { let a = (i as u32).wrapping_mul(2654435761); let sp = 260 + (a >> 28) as i32 * 6; let y = ((a >> 8) as i32 % (h + 20) + ms * sp / 1000) % (h + 20); let x = ((a >> 4) as i32 % (w + 60) - y / 4 + 60).rem_euclid(w + 30);
            for j in 0..5 { let q = (x + j / 2, y - 5 - j); if q.0 >= 0 && q.1 >= 0 && q.0 < w && q.1 < h { let k = (q.1 * w + q.0) as usize; self.px[k] = toward(self.px[k], c(0xe6f6ff), 9) } } if i % 3 == 0 { let q = (x * 7 % w, (a >> 12) as i32 % h); if (ms / 120 + i) % 4 == 0 { self.dot(q.0 - 1, q.1, c(0xcfeaf8)); self.dot(q.0 + 1, q.1, c(0xcfeaf8)); self.dot(q.0, q.1 - 1, c(0xcfeaf8)) } } }
            for i in 0..(w * h) as usize { self.px[i] = toward(self.px[i], c(0x35566e), wet / 4) } }
    }
    fn drive(&mut self, dt: f32) {
        const SPEED: [f32; 6] = [42., 52., 36., 58., 3., 9.];
        for i in 0..NV { let mut v = self.mover[i]; if v.road == 0 { self.spawn(i); continue }
            let s = self.shape[v.road as usize]; let (a, b) = if v.back { (v.seg + 1, v.seg) } else { (v.seg, v.seg + 1) }; let (p, q) = (self.pts[(s.at + a) as usize], self.pts[(s.at + b) as usize]);
            let (dx, dy) = ((q.0 - p.0) as f32, (q.1 - p.1) as f32); let l = sqrt(dx * dx + dy * dy).max(0.5); v.along += SPEED[v.kind as usize] * dt * (0.8 + (i % 5) as f32 * 0.1);
            let k = (v.along / l).min(1.); v.dx = dx / l; v.dy = dy / l; let keep = if v.kind == 5 { 13. } else { [8., 6., 4., 2., 1.][s.tag as usize % 5] }; // India drives on the left
            v.x = p.0 as f32 + dx * k - v.dy * keep; v.y = p.1 as f32 + dy * k + v.dx * keep;
            if v.along >= l { v.along = 0.; if v.back && v.seg > 0 { v.seg -= 1 } else if !v.back && v.seg + 2 < s.n { v.seg += 1 } else { let e = q; let from = v.road; let mut n = 0; // end of this stretch: take any road that starts here
                for j in self.p1..self.r1 { if j as u16 == from { continue } let r = self.shape[j]; if r.tag > 3 || (v.kind == 2 && r.tag > 1) || (v.kind != 4 && r.tag > s.tag + 1) { continue } for end in 0..2 { let z = self.pts[r.at as usize + if end == 0 { 0 } else { r.n as usize - 1 }]; let (ax, ay) = ((z.0 - e.0) as i32, (z.1 - e.1) as i32); if ax * ax + ay * ay < 22 * 22 { n += 1; if self.rnd() % n == 0 { v.road = j as u16; v.back = end == 1; v.seg = if end == 1 { r.n - 2 } else { 0 } } } } }
                if n == 0 { v.back = !v.back } } }
            self.mover[i] = v }
    }
    fn spawn(&mut self, i: usize) {
        for _ in 0..60 { let kind = [0, 0, 0, 1, 1, 3, 3, 3, 4, 5, 5, 2][i % 12]; let j = self.p1 + self.rnd() as usize % (self.r1 - self.p1); let s = self.shape[j]; let ok = match kind { 2 => s.tag < 2, 4 | 5 => s.tag == 3 || s.tag == 2, _ => s.tag < 4 && (s.tag < 3 || self.rnd() % 4 == 0) }; if !ok { continue }
            let back = self.rnd() & 1 == 1; let seg = (self.rnd() % (s.n as u32 - 1)) as u16; let hue = self.rnd() as u8; let along = (self.rnd() % 20) as f32; self.mover[i] = Mover { road: j as u16, seg, along, back, kind, hue, x: 0., y: 0., dx: 1., dy: 0. }; return }
    }
}
fn shade(k: u32, n: u32) -> u32 { let f = |s: u32| ((k >> s & 255) * n / 16).min(255) << s; 0xff000000 | f(0) | f(8) | f(16) }
fn toward(a: u32, b: u32, n: i32) -> u32 { let n = n.clamp(0, 16) as u32; let f = |s: u32| ((a >> s & 255) * (16 - n) + (b >> s & 255) * n) / 16 << s; 0xff000000 | f(0) | f(8) | f(16) }

struct Read { i: usize }
impl Read {
    fn u(&mut self, g: &World) -> u32 { let (mut n, mut k) = (0, 0); loop { let b = g.inbuf[self.i]; self.i += 1; n |= ((b & 127) as u32) << k; if b < 128 { return n } k += 7 } }
    fn s(&mut self, g: &World) -> i16 { let n = self.u(g); ((n >> 1) as i32 ^ -((n & 1) as i32)) as i16 }
    fn list(&mut self, g: &mut World, at: &mut (i16, i16), tagged: bool, tile: usize) {
        for _ in 0..self.u(g) { let tag = if tagged { self.u(g) as u8 } else { 0 }; let n = self.u(g) as usize; let first = g.np; let (mut sx, mut sy) = (0i32, 0i32);
            for _ in 0..n { at.0 += self.s(g); at.1 += self.s(g); g.pts[g.np] = *at; g.np += 1; sx += at.0 as i32; sy += at.1 as i32 }
            let (cx, cy) = (sx / n as i32, sy / n as i32); let c = g.tile[tile]; let (dx, dy) = ((cx - c.0 as i32) as f32, (cy - c.1 as i32) as f32);
            g.shape[g.ns] = Shape { at: first as u16, n: n as u16, tile: tile as u8, tag, near: sqrt(dx * dx + dy * dy).min(255.) as u8, hue: (first as u32).wrapping_mul(2654435761).rotate_left(9) as u8, cx: cx as i16, cy: cy as i16 }; g.ns += 1; if tagged { *at = g.pts[first] } }
    }
}
#[no_mangle] pub unsafe extern "C" fn inbuf() -> *mut u8 { G.inbuf.as_mut_ptr() }
#[no_mangle] pub unsafe extern "C" fn state() -> *mut u8 { G.state.as_mut_ptr() as *mut u8 }
/// For the test that compares what was loaded here with board.json
#[no_mangle] pub unsafe extern "C" fn points() -> *const (i16, i16) { G.pts.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn pixels() -> *const u32 { G.px.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn radar_pixels() -> *const u32 { G.radar.as_ptr() }
/// Reads the packed map. Three passes, because the renderer wants all buildings, then all parks, then all roads.
#[no_mangle] pub unsafe extern "C" fn load() -> usize {
    let g = &mut G; g.seed = 2026; g.ns = 0; g.np = 0;
    for pass in 0..3 { let mut r = Read { i: 0 }; g.nt = r.u(g) as usize; let mut home = (0i16, 0i16);
        for t in 0..g.nt { home.0 += r.s(g); home.1 += r.s(g); g.tile[t] = home;
            for k in 0..3 { let mut at = home; let keep = (g.ns, g.np); r.list(g, &mut at, k != 1, t); if k != pass { g.ns = keep.0; g.np = keep.1 } } }
        match pass { 0 => g.b1 = g.ns, 1 => g.p1 = g.ns, _ => { g.r1 = g.ns; let mut at = (0, 0); r.list(g, &mut at, true, 0) } } }
    for _ in 0..40 { g.drive(0.25) } // let the traffic spread out before anyone sees it
    g.ns
}
#[no_mangle] pub unsafe extern "C" fn view(w: i32, h: i32, cx: f32, cy: f32, mpp: f32, ca: f32, sa: f32) {
    let g = &mut G; g.w = w; g.h = h.min(MAXPX as i32 / w); g.mpp = mpp; g.ca = ca; g.sa = sa; g.ou = floor((cx * ca + cy * sa) / mpp); g.ov = floor((-cx * sa + cy * ca) * SQUASH / mpp);
    for i in 0..g.nt { let key = |t: u8| -(g.tile[t as usize].0 as f32) * sa + g.tile[t as usize].1 as f32 * ca; let mut j = i; while j > 0 && key(g.order[j - 1]) < key(i as u8) { g.order[j] = g.order[j - 1]; j -= 1 } g.order[j] = i as u8 }
}
#[no_mangle] pub unsafe extern "C" fn render(ms: i32, dt: f32, back: u32, back2: u32, smog: i32, heat: i32, wet: i32) { let g = &mut G; if dt > 0. { g.drive(dt) } g.draw(ms, c(back), c(back2)); g.air(ms, smog, heat, wet) }
/// Small round map of the whole board, with a box for what the main view shows
#[no_mangle] pub unsafe extern "C" fn radar(cx: f32, cy: f32, mpp: f32) {
    let g = &mut G; let keep = (g.mpp, g.ou, g.ov); let (u, v) = (keep.1 * keep.0, keep.2 * keep.0); g.to_radar = true; g.radar.fill(0); g.mpp = mpp; g.ou = floor((cx * g.ca + cy * g.sa) / mpp); g.ov = floor((-cx * g.sa + cy * g.ca) * SQUASH / mpp);
    for t in 0..g.nt { let p = g.hex(t, 1.06); g.cover(&p); let (a, b, m) = g.ground(t); g.paint(0, a, b, m) }
    for i in g.r1..g.ns { let s = g.shape[i]; let (o, n) = g.outline(s, 0); for j in 0..n - 1 { g.line(o[j], o[j + 1], if s.tag == 0 { c(0x2f62c4) } else { c(0xb3126d) }, 0, 0) } }
    for t in 0..g.nt { let k = g.state[t][3]; if k > 0 { let q = g.to(g.tile[t].0 as f32, g.tile[t].1 as f32); g.rect(q.0 - 1, q.1 - 1, 3, 3, INK); g.dot(q.0, q.1, [WHITE, c(0x5fe39a), c(0x86c04e), c(0x7cc4f0), c(0xff7ac0)][k as usize % 5]) } }
    let (x, y) = (near(u / mpp - g.ou) as i32 + RW as i32 / 2, near(g.ov - v / mpp) as i32 + RH as i32 / 2); let (w, h) = ((g.w as f32 * keep.0 / mpp) as i32, (g.h as f32 * keep.0 / mpp) as i32);
    let (x0, y0, x1, y1) = ((x - w / 2).max(0), (y - h / 2).max(0), (x + w / 2).min(RW as i32 - 1), (y + h / 2).min(RH as i32 - 1)); for (a, b) in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))] { g.line(a, b, WHITE, 0, 0) }
    g.to_radar = false; g.mpp = keep.0; g.ou = keep.1; g.ov = keep.2
}

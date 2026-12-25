//! Draws Janakpuri as pixel art into a plain RGBA buffer. No libraries, no allocator, no GPU.
//! The page copies city.bin into `inbuf`, calls `load`, writes the state of each tile into `state`, then calls `view` and `render`.
//!
//! How a frame is made: everything that stands still (ground, roads, houses, trees) is drawn once into `base`, with a depth for every pixel,
//! and kept until the camera or the board changes. Each frame copies that, adds what moves, then lays the month's weather over the top.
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
const NS: usize = 14000; // shapes
const NP: usize = 60000; // points
const NV: usize = 520; // things that move
const NG: usize = 14000; // trees and street lamps
const RW: usize = 120;
const RH: usize = 72;
const HEX: f32 = 173.205;
const SQUASH: f32 = 0.74;
const GROUND: i16 = -20000;
const ROAD: i16 = -19999; // still ground, but rain leaves puddles on it

// ---- colour. Shadows lean to violet and lights lean to cream, so every material sits in the same sunlight ----
const fn c(h: u32) -> u32 { 0xff000000 | (h & 255) << 16 | (h & 0xff00) | h >> 16 & 255 }
fn toward(a: u32, b: u32, n: i32) -> u32 { let n = n.clamp(0, 16) as u32; let m = 16 - n; 0xff000000 | (((a & 0xff00ff) * m + (b & 0xff00ff) * n) >> 4 & 0xff00ff) | (((a >> 8 & 255) * m + (b >> 8 & 255) * n) >> 4) << 8 }
fn dark(k: u32, n: i32) -> u32 { toward(k, c(0x2b2048), n) }
fn lite(k: u32, n: i32) -> u32 { toward(k, c(0xfff4d2), n) }
const INK: u32 = c(0x231c30);
const WHITE: u32 = c(0xfffaf0);
const YELLOW: u32 = c(0xf7c51e);
const GREEN: u32 = c(0x2a9455);
const HAZ: [u32; 5] = [0, c(0x7a5747), c(0xe8701a), c(0x1f7fc0), c(0xc4157a)];
/// Plaster first, because Delhi is mostly plaster; the painted houses come last and are picked rarely
const WALLS: [u32; 12] = [c(0xeed6a2), c(0xe2b56a), c(0xd98e63), c(0xeae0cb), c(0xc9775a), c(0xe6bd84), c(0xdc9f80), c(0xcdb998), c(0xe8806f), c(0x6fb5a6), c(0x7b9fd0), c(0xf3c44e)];
const ROOFS: [u32; 6] = [c(0xd9c7a8), c(0xcbb596), c(0xe4d7bf), c(0xc58a6c), c(0xbfb3a4), c(0xd3b58c)];
const PAINT: [u32; 6] = [c(0xd8432f), c(0xf1ede2), c(0x3466c2), c(0x2f2f3a), c(0xaab4c0), c(0xe8892b)];
/// Five tones for each kind of tree: neem, ashoka, gulmohar in flower, amaltas in flower, jamun
const LEAF: [[u32; 5]; 5] = [
    [c(0x1c3a3c), c(0x2a5a3f), c(0x43803f), c(0x6fa845), c(0xabcf5c)], [c(0x17313a), c(0x1f4c40), c(0x2f6b43), c(0x4d8e48), c(0x80b456)],
    [c(0x4a2436), c(0x8f2f33), c(0xd0472e), c(0xf0793a), c(0xffb95e)], [c(0x4d5230), c(0x8f8a2f), c(0xd6ad30), c(0xf6d850), c(0xfff2a0)], [c(0x1a2f3d), c(0x24494a), c(0x336b52), c(0x55915a), c(0x8dbb6c)]];

/// Sprites, one letter per pixel; `v` takes a colour of its own and `d` a darker shade of it
const TANK: &[&str] = &["qqk", "qkk", "kkk", "kkk"]; // the black water tank on every other Delhi roof
const TANKW: &[&str] = &["wwv", "wvv", "vvv", "k.k"];
const SOLAR: &[&str] = &["bcbcbcb", "cbbbbbc", "bbbbbbb"];
const DISH: &[&str] = &[".ww", "wwk", ".k."];
const WASH: &[&str] = &["kkkkkkkk", "rrwwooyy", "rrwwooyy", ".r.w..y."];
const LAMP: &[&str] = &["kkk..", "y..k.", "...k.", "...k.", "...k.", "...k.", "...k.", "...k.", "...k.", "...k.", "..kkk"];
const STALL: &[&str] = &["rrwwrrwwrrwwrr", "rrwwrrwwrrwwrr", "rrwwrrwwrrwwrr", "k.r.w.r.w.r..k", "k...ss....ss.k", "k..vvvv..oo..k", "kooyyggrryyook", "nnnnnnnnnnnnnn", "nmmmmmmmmmmmmn", "nnnnnnnnnnnnnn"];
const BUSF: &[&str] = &[".kkkkkkkk.", "kvvvvvvvvk", "kvyyyyyyvk", "kvccccccvk", "kvccccccvk", "kvwwwwwwvk", "kvvvvvvvvk", "kyvvvvvvyk", "kddddddddk", ".kk....kk."];
const BUSH: &[&str] = &["..lll...", ".llhhll.", "llhlllll", "mllllllm", ".mmmmmm."];
const SAPLING: &[&str] = &["..h..", ".lhl.", "llhll", ".mlm.", "..n..", "..n.."];
const SIGN: [&[&str]; 3] = [
    &["..kkkkkkk..", ".kbbbbbbbk.", "kbbbbbbbbbk", "kbwbbbbbwbk", "kbwwbbbwwbk", "kbwbwbwbwbk", "kbwbbwbbwbk", "kbwbbbbbwbk", "kbbbbbbbbbk", ".kbbbbbbbk.", "..kkkkkkk..", "....kkk....", ".....k.....", ".....k....."],
    &["..kkkkkkk..", ".kooowoook.", "koowoooowok", "koowoooowok", "kowwwwwwwok", "kowwwwwwwok", "kowwwwwwwok", "koowwwwwook", "koooooooook", ".koooooook.", "..kkkkkkk..", "....kkk....", ".....k.....", ".....k....."],
    &["..kkkkkkk..", ".kpppppppk.", "kppppwppppk", "kppppwppppk", "kppppwppppk", "kpwwwwwwwpk", "kppppwppppk", "kppppwppppk", "kppppwppppk", ".kpppppppk.", "..kkkkkkk..", "....kkk....", ".....k.....", ".....k....."],
];

#[derive(Clone, Copy)]
struct Shape { at: u32, n: u16, tile: u8, tag: u8, near: u8, hue: u8, cx: i16, cy: i16 }
#[derive(Clone, Copy)]
struct Mover { road: u16, seg: u16, along: f32, back: bool, kind: u8, hue: u8, x: f32, y: f32, dx: f32, dy: f32 }
#[derive(Clone, Copy)]
struct Tree { x: i16, y: i16, tile: u8, kind: u8, size: u8, seed: u8 } // kind: 0 to 4 as in LEAF, 5 bush, 6 street lamp
const CW: usize = 24; // one tree drawing
const CH: usize = 32;

struct World {
    px: [u32; MAXPX], base: [u32; MAXPX], deep: [i16; MAXPX], shade: [u8; MAXPX], radar: [u32; RW * RH], inbuf: [u8; 80000], state: [[u8; 10]; NT],
    shape: [Shape; NS], pts: [(i16, i16); NP], tile: [(i16, i16); NT], order: [u8; NT], from: [[u16; 3]; NT + 1], fill: [u16; NT + 1],
    tree: [Tree; NG], leaf: [[u32; CW * CH]; 70], noise: [u8; 128 * 128], mover: [Mover; NV], span: [(i16, i16, i16); 4096],
    nt: usize, ns: usize, np: usize, b1: usize, p1: usize, r1: usize, m1: usize, trees: usize, spans: usize, seed: u32, key: u32,
    w: i32, h: i32, mpp: f32, ca: f32, sa: f32, ou: f32, ov: f32, to_radar: bool, live: bool,
}
static mut G: World = unsafe { core::mem::zeroed() };
fn mixup(x: i32, y: i32) -> u32 { let h = (x as u32).wrapping_mul(0x9e3779b1) ^ (y as u32).wrapping_mul(0x85ebca77); let h = (h ^ h >> 15).wrapping_mul(0x2c1b3c6d); h ^ h >> 13 }

impl World {
    fn rnd(&mut self) -> u32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5; self.seed }
    // ---- pixels ----
    /// Ground, or the radar
    fn dot(&mut self, x: i32, y: i32, k: u32) {
        if self.to_radar { if x >= 0 && y >= 0 && x < RW as i32 && y < RH as i32 { self.radar[y as usize * RW + x as usize] = k } }
        else if x >= 0 && y >= 0 && x < self.w && y < self.h { self.base[(y * self.w + x) as usize] = k }
    }
    /// Something that stands on row `z` of the ground: nearer things hide farther ones, whatever order they come in
    fn put(&mut self, x: i32, y: i32, z: i32, k: u32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { return }
        let i = (y * self.w + x) as usize; if (z as i16) < self.deep[i] { return }
        if self.live { self.px[i] = k } else { self.base[i] = k; self.deep[i] = z as i16 }
    }
    fn slab(&mut self, x: i32, y: i32, w: i32, h: i32, z: i32, k: u32) { for j in y..y + h { for i in x..x + w { self.put(i, j, z, k) } } }
    fn line(&mut self, a: (i32, i32), b: (i32, i32), dash: i32, off: i32, mut f: impl FnMut(&mut Self, i32, i32)) {
        let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
        if a.0.max(b.0) < 0 || a.1.max(b.1) < -60 || a.0.min(b.0) > self.w || a.1.min(b.1) > self.h + 60 { return }
        let (sx, sy) = (if a.0 < b.0 { 1 } else { -1 }, if a.1 < b.1 { 1 } else { -1 });
        let (mut x, mut y, mut e, mut n) = (a.0, a.1, dx + dy, off);
        loop {
            if dash == 0 || n % (dash * 2) < dash { f(self, x, y) }
            if x == b.0 && y == b.1 { break }
            n += 1; let t = 2 * e;
            if t >= dy { e += dy; x += sx }
            if t <= dx { e += dx; y += sy }
        }
    }
    /// Work out which pixels a polygon covers
    fn cover(&mut self, p: &[(i32, i32)]) {
        self.spans = 0;
        let (mut lo, mut hi, mut xl, mut xh) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
        for q in p { lo = lo.min(q.1); hi = hi.max(q.1); xl = xl.min(q.0); xh = xh.max(q.0) }
        let (w, h) = if self.to_radar { (RW as i32, RH as i32) } else { (self.w, self.h) };
        if xh < -30 || hi < -40 || xl > w || lo > h + 60 { return }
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
            while i + 1 < n { if self.spans < 4096 && xs[i + 1] > xs[i] { self.span[self.spans] = (y as i16, xs[i].max(-30) as i16, xs[i + 1].min(w) as i16); self.spans += 1 } i += 2 }
        }
    }
    fn paint(&mut self, dy: i32, mut f: impl FnMut(&Self, i32, i32) -> u32) { for s in 0..self.spans { let (y, a, b) = self.span[s]; let y = y as i32 + dy; for x in a as i32..b as i32 { let k = f(self, x, y); self.dot(x, y, k) } } }
    /// Mark the covered ground as road, or as in shadow
    fn mark(&mut self, dx: i32, dy: i32, road: bool) { for s in 0..self.spans { let (y, a, b) = self.span[s]; let y = y as i32 + dy; if y < 0 || y >= self.h { continue } for x in (a as i32 + dx).max(0)..(b as i32 + dx).min(self.w) { let i = (y * self.w + x) as usize; if road { self.deep[i] = ROAD } else { self.shade[i] = 1 } } } }
    /// Map-anchored coordinates, so textures stay put while the camera moves
    fn pin(&self, x: i32, y: i32) -> (i32, i32) { if self.to_radar { (x, y) } else { (x + self.ou as i32, y - self.ov as i32) } }
    /// Ordered 4 by 4 dither
    fn grain(&self, x: i32, y: i32) -> i32 { let (x, y) = self.pin(x, y); const B: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]; B[((y & 3) * 4 + (x & 3)) as usize] }
    fn cloud(&self, x: i32, y: i32) -> i32 { self.noise[((y & 127) * 128 + (x & 127)) as usize] as i32 }
    fn blit(&mut self, s: &[&str], x: i32, y: i32, z: i32, v: u32) { // x, y: middle of the sprite's feet
        let (x0, y0) = (x - s[0].len() as i32 / 2, y - s.len() as i32);
        for (j, row) in s.iter().enumerate() { for (i, ch) in row.bytes().enumerate() {
            let k = match ch { b'k' => INK, b'w' => WHITE, b'y' => YELLOW, b'g' => GREEN, b'r' => c(0xd8432f), b'b' => c(0x2c5fb5), b'c' => c(0xa9dcea), b'n' => c(0x8d5f40), b'm' => c(0x5d3d38), b's' => c(0xa8683f), b'o' => c(0xee8a2a),
                b'p' => HAZ[4], b'l' => LEAF[0][2], b'h' => LEAF[0][4], b'q' => c(0x7b7a90), b'v' => v, b'd' => dark(v, 5), _ => continue };
            self.put(x0 + i as i32, y0 + j as i32, z, k)
        } }
    }
    // ---- map to screen ----
    fn to(&self, x: f32, y: f32) -> (i32, i32) {
        let (u, v) = (x * self.ca + y * self.sa, -x * self.sa + y * self.ca);
        (floor(u / self.mpp) as i32 - self.ou as i32 + if self.to_radar { RW as i32 } else { self.w } / 2, self.ov as i32 - floor(v * SQUASH / self.mpp) as i32 + if self.to_radar { RH as i32 } else { self.h } / 2)
    }
    fn mid(&self, t: usize) -> (i32, i32) { let q = self.to(self.tile[t].0 as f32, self.tile[t].1 as f32); (q.0, q.1 + self.lift(t)) }
    fn hex(&self, t: usize, k: f32) -> [(i32, i32); 6] {
        let (x, y) = (self.tile[t].0 as f32, self.tile[t].1 as f32); let r = HEX * k; let q = r * 0.8660254;
        [self.to(x, y + r), self.to(x + q, y + r / 2.), self.to(x + q, y - r / 2.), self.to(x, y - r), self.to(x - q, y - r / 2.), self.to(x - q, y + r / 2.)]
    }
    fn outline(&self, s: Shape, dy: i32) -> ([(i32, i32); 160], usize) {
        let mut o = [(0, 0); 160]; let n = (s.n as usize).min(160);
        for i in 0..n { let p = self.pts[s.at as usize + i]; let q = self.to(p.0 as f32, p.1 as f32); o[i] = (q.0, q.1 + dy) }
        (o, n)
    }
    fn lift(&self, t: usize) -> i32 { if self.to_radar { 0 } else { self.state[t][7] as i8 as i32 } }
    /// How run down a tile looks, 0 to 9
    fn sick(&self, t: usize) -> i32 { ((62 - self.state[t][0] as i32) / 6).clamp(0, 9) }
    fn lens(&self, t: usize) -> Option<u32> { let s = self.state[t]; if s[1] == 0 { None } else { Some(toward(c(0xf6eedd), HAZ[(s[1] as usize).min(4)], [0, 5, 10, 16][(s[2] & 3) as usize])) } }
    /// Ground colour of a tile: how short of shelter it is while something is being placed, or its condition
    fn ground(&self, t: usize, x: i32, y: i32) -> u32 {
        let (px, py) = self.pin(x, y); let n = self.cloud(px, py) + self.grain(x, y) * 2 - 16; let h = mixup(px, py) & 127;
        if let Some(k) = self.lens(t) { return if n > 158 { lite(k, 2) } else if n < 92 { dark(k, 1) } else { k } }
        const E: [u32; 6] = [c(0x44385a), c(0x685063), c(0x8f7068), c(0xb8926f), c(0xd6b482), c(0xe4c88f)];
        let v = self.state[t][0].min(100) as i32; let e = v * 5; let i = (e / 100).min(4); let earth = if e - i * 100 > self.grain(x, y) * 6 + 2 { E[i as usize + 1] } else { E[i as usize] };
        if self.to_radar { return earth }
        // grass spreads over the healthy tiles in patches, and goes yellow before it dies
        if n < v * 3 / 2 - 14 { let g = toward(c(0x8a8a4e), c(0x86b04f), (v - 40) / 4); let g = if n < v * 3 / 2 - 60 { toward(g, c(0x5f9a48), 9) } else { g }; return if h < 3 { lite(g, 6) } else if h < 7 { dark(g, 3) } else { g } }
        if h < 2 { lite(earth, 6) } else if h < 6 { dark(earth, 3) } else if n > 168 { lite(earth, 3) } else { earth }
    }
    // ---- houses ----
    /// A block with walls that follow its real footprint. `z`: ground row; `up`: pixels tall; `fl`: pixels per floor
    fn block(&mut self, o: &[(i32, i32)], up: i32, fl: i32, wall: u32, roof: u32, seed: u32, shop: bool) {
        let n = o.len(); let mut area = 0; let (mut xl, mut xh, mut yh) = (i32::MAX, i32::MIN, i32::MIN);
        for i in 0..n { let (a, b) = (o[i], o[(i + 1) % n]); area += a.0 * b.1 - b.0 * a.1; xl = xl.min(a.0); xh = xh.max(a.0); yh = yh.max(a.1) }
        if xh < 0 || xl > self.w || yh < 0 || yh - up > self.h + 40 { return }
        let turn = if area >= 0 { 1 } else { -1 };
        for i in 0..n { let (mut a, mut b) = (o[i], o[(i + 1) % n]); if (b.0 - a.0) * turn >= 0 { continue }
            let side = (b.1 - a.1) * turn; if a.0 > b.0 { core::mem::swap(&mut a, &mut b) }
            let w = b.0 - a.0; let k = if side < 0 { lite(wall, 2) } else if side > 0 { dark(wall, 5) } else { dark(wall, 2) }; // the sun is on the left
            let trim = lite(k, 5); let ledge = dark(k, 4); let edge = (w % 4) / 2;
            for u in 0..w { let x = a.0 + u; if x < 0 || x >= self.w { continue } let y = a.1 + (b.1 - a.1) * u / w; let bay = (u + 4 - edge) & 3; let open = w > 4 && u > 0 && u < w - 1 && (bay == 1 || bay == 2); let cell = mixup((u + 4 - edge) >> 2 ^ seed as i32, i as i32);
                for d in 0..up { let r = d % fl; let f = d / fl; let roll = (cell >> (f * 5 & 24)) & 31;
                    let mut p = if d == up - 1 { trim } else if d == 0 { dark(k, 6) } else if u == w - 1 { dark(k, 6) } else if u == 0 && side >= 0 { trim } else { k };
                    if fl >= 4 && d < up - 1 {
                        if shop && f == 0 { p = if r == fl - 1 { if (u >> 1) & 1 == 0 { [c(0xd8432f), GREEN, c(0x2c5fb5), YELLOW][(seed >> 7 & 3) as usize] } else { WHITE } } else if u == 0 || u == w - 1 { ledge } else if r == 0 { [c(0xe8892b), YELLOW, c(0x8fbf4d), WHITE][(cell & 3) as usize] } else { c(0x3c2d3f) } }
                        else if r == 0 && f > 0 { p = ledge }
                        else if open && r >= fl - 3 && r < fl - 1 { p = match roll { 0..=2 => c(0xffd879), 3..=9 => c(0x7d9fb8), _ => c(0x3d4766) }; if r == fl - 2 && bay == 1 { p = lite(p, 4) } }
                        else if open && r == fl - 4 && roll > 24 { p = WHITE } // window AC
                        else if f == 0 && open && u + 4 > w / 2 && u < w / 2 + 2 && w > 9 { p = c(0x6b4036) } // front door
                    } else if fl >= 2 && r == fl - 1 && open { p = dark(k, 6) }
                    self.put(x, y - d, y, p) } } }
        self.cover(o); if self.spans == 0 { return }
        let floor_ = roof; let big = fl >= 4;
        for i in 0..self.spans { let (y, a, b) = self.span[i]; let y = y as i32; for x in a as i32..b as i32 { let (px, py) = self.pin(x, y); let k = if big && mixup(px, py) & 31 == 0 { dark(floor_, 2) } else { floor_ }; self.put(x, y - up, y + 1, k) } }
        if !big { return }
        for i in 0..n { let (a, b) = (o[i], o[(i + 1) % n]); let front = (b.0 - a.0) * turn < 0; if !front { self.line(a, b, 0, 0, |g, x, y| g.put(x, y - up + 1, y + 1, lite(roof, 6))) } }
        for i in 0..n { let (a, b) = (o[i], o[(i + 1) % n]); let k = if (b.0 - a.0) * turn < 0 { lite(wall, 8) } else { dark(wall, 8) }; self.line(a, b, 0, 0, |g, x, y| g.put(x, y - up, y + 2, k)) }
        // life on the roof: stair room, water tanks, solar panels, washing
        let z = yh; let pick = |g: &Self, f: i32| { let s = g.span[(g.spans as i32 * f / 8).min(g.spans as i32 - 1) as usize]; (s.0 as i32 - up, s.1 as i32, s.2 as i32) };
        let (y, a, b) = pick(self, 4);
        if b - a > 11 && self.spans > 5 { let (x, t) = (b - 8, y); let k = dark(wall, 1); self.slab(x, t - 6, 6, 3, z, lite(roof, 5)); self.slab(x, t - 3, 6, 4, z, k); self.slab(x + 2, t - 2, 2, 3, z, c(0x5b3a3c)); self.slab(x, t - 3, 6, 1, z, lite(k, 6)); self.slab(x + 6, t - 1, 2, 2, z, dark(roof, 5)) }
        let (y, a, b) = pick(self, 5);
        if b - a > 6 && self.spans > 3 && seed >> 9 & 3 != 0 { let white = seed >> 11 & 3 == 0; let (tank, k) = if white { (TANKW, c(0xb9c4cf)) } else { (TANK, INK) }; self.slab(a + 5, y - 1, 2, 1, z, dark(roof, 6)); self.blit(tank, a + 4, y, z, k); if seed & 3 == 0 && b - a > 18 { self.blit(tank, a + 8, y, z, k) } }
        let (y, a, b) = pick(self, 7);
        if b - a > 15 && self.spans > 9 { match seed >> 3 & 3 { 0 | 1 => self.blit(SOLAR, (a + b) / 2, y, z, INK), 2 => self.blit(WASH, (a + b) / 2, y, z, INK), _ => self.blit(DISH, (a + b) / 2, y, z, INK) } }
    }
    fn house(&mut self, s: Shape, plain: bool, shop: bool) {
        let t = s.tile as usize; let (o, n) = self.outline(s, self.lift(t)); let q = o[0]; if q.0 < -80 || q.0 > self.w + 80 || q.1 < -60 || q.1 > self.h + 90 { return }
        let fl = (near(8. / self.mpp) as i32).clamp(1, 7); let floors = near(s.tag as f32 / 3.6).max(1.) as i32; let up = (floors * fl + 1).min(70);
        // each block keeps to a couple of colours, so a street reads as a street
        let own = mixup(t as i32, 7); let h = s.hue as u32; let pick = match h & 15 { 0..=5 => own & 7, 6..=9 => own >> 4 & 7, 10..=12 => h >> 4 & 7, _ => 8 + (h >> 4 & 3) }; let mut wall = WALLS[pick as usize]; let mut roof = ROOFS[(if h & 3 < 2 { own >> 8 } else { h >> 3 }) as usize % 6];
        if plain { wall = toward(wall, c(0xdcc39c), 4); roof = toward(roof, c(0xd6c3a2), 5) }
        let sick = self.sick(t); wall = toward(wall, c(0x5d4c62), sick); roof = toward(roof, c(0x6a5868), sick);
        if let Some(k) = self.lens(t) { wall = toward(wall, k, 10); roof = toward(roof, k, 10) }
        self.block(&o[..n], up, fl, wall, roof, h.wrapping_mul(2654435761) >> 7, shop)
    }
    // ---- trees ----
    fn grow(&mut self) { // draw every tree once, so that placing one is a copy
        for r in 2..9usize { for kind in 0..5usize { for v in 0..2usize { let id = (r - 2) * 10 + kind * 2 + v; self.seed = 77 + id as u32 * 7919; let rf = r as f32; let tall = kind == 1;
            let trunk = if r < 4 { 1. } else { rf * 0.45 + 1. }; let (rx, ry) = if tall { (rf * 0.5 + 0.4, rf * 1.35) } else { (rf + 0.3, rf * 0.82 + 0.3) }; let (cx, cy) = (CW as f32 / 2., CH as f32 - trunk - ry);
            for j in 0..trunk as i32 + 2 { for i in 0..if r > 4 { 2 } else { 1 } { let p = (CH as i32 - 1 - j) as usize * CW + CW / 2 + i as usize; self.leaf[id][p] = if i == 0 { c(0x7a4f3c) } else { c(0x4b3038) } } }
            let mut blob = [(cx, cy, rx * 0.8, ry * 0.8); 9]; let nb = if r < 4 { 1 } else { 9 }; if nb == 1 { blob[0] = (cx, cy, rx, ry) }
            for b in 1..nb { let (ca, sa) = [(1., 0.), (0.7, 0.7), (0., 1.), (-0.7, 0.7), (-1., 0.), (-0.7, -0.7), (0., -1.), (0.7, -0.7)][b - 1]; let k = 0.44 + (self.rnd() % 20) as f32 / 100.; blob[b] = (cx + ca * rx * k, cy + sa * ry * k, rx * 0.5, ry * 0.46) }
            for y in 0..CH { for x in 0..CW { let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5); let mut best = (9., 0., 0.);
                for b in (0..nb).rev() { let (bx, by, bw, bh) = blob[b]; let (u, w) = ((fx - bx) / bw, (fy - by) / bh); let d = u * u + w * w; if d < 1. && (best.0 > 1. || (b > 0 && d < best.0)) { best = (d, u, w) } }
                if best.0 > 1. { continue }
                let clump = (mixup(x as i32 >> 1, y as i32 >> 1 ^ id as i32) & 15) as f32 / 15. - 0.5; let l = 0.46 - best.1 * 0.2 - best.2 * 0.27 - (fy - cy) / ry * 0.2 - (fx - cx) / rx * 0.1 + clump * 0.2 - if best.0 > 0.72 && best.2 > 0. { 0.18 } else { 0. };
                self.leaf[id][y * CW + x] = LEAF[kind][((l * 5.) as i32).clamp(0, 4) as usize] } } } } }
    }
    fn plant(&mut self, kind: usize, r: i32, v: usize, x: i32, y: i32, z: i32, tint: u32, n: i32) {
        let id = (r.clamp(2, 8) as usize - 2) * 10 + kind * 2 + (v & 1); if x < -12 || x > self.w + 12 || y < 0 || y > self.h + 32 { return }
        for j in 0..CH { for i in 0..CW { let k = self.leaf[id][j * CW + i]; if k != 0 { self.put(x + i as i32 - CW as i32 / 2, y + j as i32 + 1 - CH as i32, z, if n > 0 { toward(k, tint, n) } else { k }) } } }
    }
    fn blobshade(&mut self, x: i32, y: i32, r: i32) { let b = (r * 5 / 8).max(1); for j in -b..=b { let w = (sqrt(1. - (j * j) as f32 / ((b * b) as f32 + 0.5)) * r as f32) as i32; for i in x - w..=x + w { if i >= 0 && y + j >= 0 && i < self.w && y + j < self.h { let q = ((y + j) * self.w + i) as usize; self.shade[q] = 1 } } } }
    // ---- vehicles: small voxel models, turned to face the way they drive ----
    fn stack(&mut self, kind: u8, hue: u8, x: i32, y: i32, dir: (f32, f32), up: i32, z: i32, s: f32) {
        let (l, w, h) = SIZE[kind as usize]; let (lf, wf) = (l as f32 / 2., w as f32 / 2.); let r = (sqrt(lf * lf + wf * wf) * s) as i32 + 1; if x < -r || y < -r || x > self.w + r || y > self.h + r + 20 { return }
        let b = r * 3 / 4 + 1; let (u, v) = dir;
        for lay in -1..=((h as f32 * s) as i32 - 1) { let k = (lay.max(0) as f32 / s) as i32;
            for py in -b..=b { for px in -r..=r { let (gx, gy) = (px as f32 / s, -py as f32 / SQUASH / s); let i = floor(gx * u + gy * v + lf) as i32; let j = floor(gx * v - gy * u + wf) as i32;
                if i < 0 || j < 0 || i >= l || j >= w { continue }
                if lay < 0 { let (qx, qy) = (x + px + 2, y + py + 1); if up == 0 && qx >= 0 && qy >= 0 && qx < self.w && qy < self.h { let at = (qy * self.w + qx) as usize; if self.deep[at] <= ROAD { if self.live { self.px[at] = dark(self.base[at], 6) } else { self.base[at] = dark(self.base[at], 6) } } } continue }
                let q = vox(kind, hue, i, j, k); if q == 0 { continue }
                let top = k + 1 >= h || vox(kind, hue, i, j, k + 1) == 0; self.put(x + px, y + py - lay - up, z, if top { q } else { dark(q, 4) }) } } }
    }
    fn heading(&self, dx: f32, dy: f32) -> (f32, f32) { (dx * self.ca + dy * self.sa, -dx * self.sa + dy * self.ca) }
    // ---- what stands still ----
    fn quad(&mut self, a: (i32, i32), b: (i32, i32), wide: f32) {
        let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32 / SQUASH); let l = sqrt(dx * dx + dy * dy).max(0.5); let (nx, ny) = (-dy / l * wide / 2., dx / l * wide / 2. * SQUASH);
        let r = |x: f32, y: f32| (near(x) as i32, near(y) as i32); let (ax, ay, bx, by) = (a.0 as f32, a.1 as f32, b.0 as f32, b.1 as f32); self.cover(&[r(ax + nx, ay + ny), r(ax - nx, ay - ny), r(bx - nx, by - ny), r(bx + nx, by + ny)])
    }
    fn disc(&mut self, q: (i32, i32), wide: f32) { let r = wide / 2.; let b = near(r * SQUASH) as i32; self.spans = 0; for j in -b..=b { let k = j as f32 / (r * SQUASH + 0.3); let w = near(sqrt(1. - k * k) * r) as i32; let y = q.1 + j; if w > 0 && y >= 0 && y < self.h { self.span[self.spans] = (y as i16, (q.0 - w).clamp(0, self.w) as i16, (q.0 + w).clamp(0, self.w) as i16); self.spans += 1 } } }
    fn size(&self, s: Shape) -> i32 { let fl = (near(8. / self.mpp) as i32).clamp(1, 7); (near(s.tag as f32 / 3.6).max(1.) as i32 * fl + 1).min(70) }
    fn hidden(&self, t: usize, near: i32) -> bool { self.state[t][3] > 0 && near < 88 }
    fn still(&mut self, back: u32, wet: bool) {
        let (w, h, m) = (self.w, self.h, self.mpp); let tile = 300. / m; let n = (w * h) as usize; let big = m < 3.4;
        self.deep[..n].fill(GROUND); self.shade[..n].fill(0);
        for y in 0..h { for x in 0..w { let (px, py) = self.pin(x, y); let v = self.cloud(px >> 1, py >> 1) + self.grain(x, y); self.base[(y * w + x) as usize] = if v > 172 { lite(back, 4) } else if v > 140 { lite(back, 2) } else if v < 96 { dark(back, 2) } else { back } } }
        // the board, far side first, with bare earth showing at its rim
        let thick = (60. / m) as i32 + 3; let moving = (0..self.nt).any(|t| self.lift(t) != 0);
        for o in 0..self.nt { let t = self.order[o] as usize; let p = self.hex(t, 1.004); self.cover(&p); if self.spans == 0 { continue } let l = self.lift(t); let at = self.tile[t];
            let rim = moving || (0..self.nt).filter(|&j| { let (a, b) = ((self.tile[j].0 - at.0) as f32, (self.tile[j].1 - at.1) as f32); a * a + b * b < 96100. }).count() < 7;
            if rim { for d in (1..=thick).rev() { let k = if d < 3 { c(0x5b7a42) } else { toward(c(0xa9714f), c(0x4a2f4c), (d - 3) * 14 / thick) }; self.paint(d + l, |g, x, y| { let (px, _) = g.pin(x, y); if d > 3 && mixup(px >> 2, d >> 1) & 7 == 0 { lite(k, 4) } else if d > 3 && d % 5 == 0 { dark(k, 4) } else { k } }) } }
            self.paint(l, |g, x, y| g.ground(t, x, y)) }
        if tile > 40. { for t in 0..self.nt { let mut p = self.hex(t, 1.); let l = self.lift(t); for q in p.iter_mut() { q.1 += l } for e in 0..6 { self.line(p[e], p[(e + 1) % 6], if big { 3 } else { 0 }, 0, |g, x, y| { let k = dark(g.ground(t, x, y), 3); g.dot(x, y, k) }) } } }
        // parks: mown grass inside a hedge
        for i in self.b1..self.p1 { let s = self.shape[i]; let t = s.tile as usize; let (o, n) = self.outline(s, self.lift(t)); self.cover(&o[..n]); if self.spans == 0 { continue } let sick = self.sick(t); let lens = self.lens(t);
            let tint = |k: u32| { let k = toward(k, c(0x8d7a50), sick); if let Some(q) = lens { toward(k, q, 9) } else { k } }; let g3 = [tint(c(0x5f9f49)), tint(c(0x7ab652)), tint(c(0x9acb62))];
            self.paint(0, |g, x, y| { let (px, py) = g.pin(x, y); let v = g.cloud(px, py) + g.grain(x, y) * 2; let r = mixup(px, py) & 255; if r < 5 { g3[2] } else if r == 9 { [WHITE, c(0xffb0c8), YELLOW][(px & 1) as usize + (py & 1) as usize] } else if v > 156 { g3[1] } else if v < 116 { g3[0] } else { toward(g3[0], g3[1], 9) } });
            if big && self.spans > 34 { let q = self.to(s.cx as f32, s.cy as f32); if self.span[..self.spans].iter().any(|v| v.0 as i32 == q.1 && (v.1 as i32) < q.0 - 16 && v.2 as i32 > q.0 + 16) { let q = (q.0, q.1 + self.lift(t)); self.quad((q.0 - 11, q.1 + 3), (q.0 + 11, q.1 - 3), 8.); let k = tint(c(0xd9bd86)); self.paint(0, |_, _, _| k); for e in [-8, 8] { self.line((q.0 + e - 1, q.1 - 3), (q.0 + e + 1, q.1 + 3), 0, 0, |g, x, y| g.dot(x, y, WHITE)) } } } // every park has a cricket pitch
            let (a, b) = (tint(c(0x2f6b43)), tint(c(0x6fa845))); for j in 0..n { self.line(o[j], o[(j + 1) % n], 0, 0, |g, x, y| { g.dot(x, y, a); if big { g.dot(x, y - 1, b) } }) } }
        // roads: footpath, then tarmac, then paint. Small lanes first so main roads lie on top
        const RWID: [f32; 5] = [31., 24., 16., 9.5, 4.]; const TAR: [u32; 5] = [c(0x625f73), c(0x625f73), c(0x6f6b7c), c(0x8d8589), c(0xc7a67c)];
        for pass in 0..3 { for class in (0..5usize).rev() { let wide = RWID[class] / m; if wide < 0.9 { continue }
            if (pass == 0 && (class > 3 || !big)) || (pass == 2 && (class > 2 || wide < 6.)) { continue }
            for i in self.p1..self.r1 { let s = self.shape[i]; if s.tag as usize != class { continue } let t = s.tile as usize; let (o, n) = self.outline(s, self.lift(t)); let sick = self.sick(t);
                let mut k = if pass == 0 { toward(c(0xd9c9ab), c(0x6a5868), sick) } else { toward(TAR[class], c(0x4f465c), sick / 2) }; if let Some(q) = self.lens(t) { k = toward(k, q, if class > 2 { 9 } else { 4 }) }
                if pass == 2 { for j in 0..n - 1 { self.line(o[j], o[j + 1], 4, 0, |g, x, y| { g.dot(x, y, if class == 0 { YELLOW } else { c(0xe9e2d6) }) }) } continue }
                let wide = if pass == 0 { wide + if class < 3 { 4. } else { 2. } } else { wide };
                for j in 0..n { if j + 1 < n { if wide < 1.8 { self.line(o[j], o[j + 1], 0, 0, |g, x, y| g.dot(x, y, k)); continue } self.quad(o[j], o[j + 1], wide); self.tar(k, pass == 1 && class < 4) } if wide > 3. { self.disc(o[j], wide); self.tar(k, pass == 1 && class < 4) } } } } }
        let high = (24. / m) as i32; // the Blue Line runs on a viaduct, the Magenta Line under the street
        for i in self.r1..self.m1 { let s = self.shape[i]; let (o, n) = self.outline(s, 0); for j in 0..n - 1 { if s.tag == 0 { self.quad(o[j], o[j + 1], 13. / m); self.mark(high / 2, high / 5, false) } else { self.line(o[j], o[j + 1], 5, 0, |g, x, y| { g.dot(x, y, c(0xc4157a)); if big { g.dot(x, y + 1, c(0x8f0f5c)) } }) } } }
        for t in 0..self.nt { if self.state[t][3] > 0 && tile > 40. { self.pad(t) } }
        // shadows, all at once so they never double up
        for i in (0..self.b1).chain(self.m1..self.ns) { let s = self.shape[i]; let t = s.tile as usize; if self.hidden(t, s.near as i32) { continue } let (o, n) = self.outline(s, self.lift(t)); self.cover(&o[..n]); if self.spans == 0 { continue } let up = self.size(s); for k in 1..=(up * 3 / 5).max(1) { self.mark(k, k / 3, false) } }
        for i in 0..self.trees { let g = self.tree[i]; if g.kind > 4 { continue } if let Some((x, y, r)) = self.spot(g) { self.blobshade(x + r / 2 + 1, y, r) } }
        for i in 0..n { if self.deep[i] <= ROAD { if self.shade[i] > 0 { self.base[i] = dark(self.base[i], 5) } } }
        if wet { for y in 0..h { for x in 0..w { let i = (y * w + x) as usize; let (px, py) = self.pin(x, y); let v = self.cloud(px * 2, py * 3); if self.deep[i] == ROAD && v > 142 { self.base[i] = toward(self.base[i], if v > 160 { c(0xb5dcea) } else { c(0x6fa3bd) }, 9) } } } }
        // and everything that stands up
        for i in (0..self.b1).chain(self.m1..self.ns) { let s = self.shape[i]; let t = s.tile as usize; if self.hidden(t, s.near as i32) { continue } let shop = s.hue & 15 == 3 || (self.state[t][6] & 2 > 0 && s.hue & 1 == 0); self.house(s, i >= self.m1, shop) }
        for i in 0..self.trees { let g = self.tree[i]; let t = g.tile as usize; let Some((x, y, r)) = self.spot(g) else { continue }; let sick = self.sick(t); let (tint, much) = if let Some(k) = self.lens(t) { (k, 10) } else { (c(0x7d6a55), sick) };
            match g.kind { 6 => if big { self.blit(LAMP, x, y, y, INK) }, 5 => if big && self.lens(t).is_none() { self.blit(BUSH, x, y, y, INK) }, k => self.plant(k as usize, r, g.seed as usize, x, y, y, tint, much) } }
        for i in self.r1..self.m1 { let s = self.shape[i]; if s.tag > 0 { continue } let (o, n) = self.outline(s, 0); let wide = 13. / m;
            for j in 0..n - 1 { let (a, b) = (o[j], o[j + 1]); let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32); let l = sqrt(dx * dx + dy * dy); let mut d = 6.; while big && d < l { let (x, y) = ((a.0 as f32 + dx * d / l) as i32, (a.1 as f32 + dy * d / l) as i32); for e in 0..high { self.slab(x - 1, y - e, 1, 1, y, c(0xd8d0c4)); self.slab(x, y - e, 2, 1, y, c(0x9d94a0)) } d += 60. / m }
                self.quad(a, b, wide); for e in 0..4 { for q in 0..self.spans { let (y, x0, x1) = self.span[q]; for x in x0 as i32..x1 as i32 { let k = if e < 3 { c(0x8c8494) } else { c(0xd5cdc2) }; self.put(x, y as i32 - high - e + 3, y as i32 + high, k) } } }
                self.line(a, b, 0, 0, |g, x, y| g.put(x, y - high, y + high + 4, c(0x6f6880))) } }
        for t in 0..self.nt { let q = self.mid(t); if self.state[t][3] > 0 { self.piece(t, q.0, q.1, tile) } if self.state[t][5] > 0 { self.pipe(q.0, q.1 + (tile * 0.27) as i32, (tile * 0.24) as i32) }
            let f = self.state[t][6]; let mut x = q.0 - (((f & 1) + (f >> 1 & 1) + (f >> 2 & 1)) as i32 - 1) * 7; let y = q.1 - (tile * if self.state[t][3] > 0 { 0.38 } else { 0.2 }) as i32;
            if f & 2 > 0 && tile > 90. { self.blit(STALL, q.0 + (tile * 0.3) as i32, q.1 + (tile * 0.2) as i32, q.1 + (tile * 0.2) as i32 + 2, PAINT[t % 6]) }
            for k in 0..3 { if f >> k & 1 > 0 && !(k == 2 && self.state[t][3] > 0) { if tile > 44. { self.blit(SIGN[k], x, y, 3000, 0) } else { self.slab(x - 2, y - 4, 4, 4, 3000, INK); self.slab(x - 1, y - 3, 2, 2, 3000, [c(0x7fb0ff), YELLOW, c(0xff7ac0)][k]) } x += 13 } } }
    }
    fn tar(&mut self, k: u32, road: bool) { self.paint(0, |g, x, y| { let (px, py) = g.pin(x, y); match mixup(px, py) & 63 { 0 => lite(k, 2), 1 | 2 => dark(k, 2), _ => k } }); if road { self.mark(0, 0, true) } }
    fn spot(&self, g: Tree) -> Option<(i32, i32, i32)> { let t = g.tile as usize; let q = self.to(g.x as f32, g.y as f32); if q.0 < -30 || q.0 > self.w + 30 || q.1 < -10 || q.1 > self.h + 50 { return None }
        if self.state[t][3] > 0 { let (dx, dy) = ((g.x - self.tile[t].0) as i32, (g.y - self.tile[t].1) as i32); if dx * dx + dy * dy < 92 * 92 { return None } } if self.mpp > 4.2 && g.seed & 6 == 0 { return None } Some((q.0, q.1 + self.lift(t), near(g.size as f32 / self.mpp) as i32)) }
    // ---- the four things you can build ----
    fn pad(&mut self, t: usize) {
        let kind = self.state[t][3]; let l = self.lift(t); let mut p = self.hex(t, 0.53); for q in p.iter_mut() { q.1 += l } self.cover(&p);
        self.paint(0, |g, x, y| { let (px, py) = g.pin(x, y); if kind == 2 { let v = g.cloud(px, py) + g.grain(x, y) * 2; return if v > 150 { c(0x86bd55) } else if v < 112 { c(0x8f6b4a) } else { c(0x6aa84c) } } let k = if (px + py * 2).rem_euclid(8) == 0 || (px - py * 2).rem_euclid(8) == 0 { c(0xc9b693) } else { c(0xe2d2b0) }; if mixup(px >> 2, py >> 1) & 15 == 0 { lite(k, 5) } else { k } });
        for s in 0..self.spans { let (y, a, b) = self.span[s]; for x in a as i32..b as i32 { let y = y as i32; if x >= 0 && y >= 0 && x < self.w && y < self.h { let i = (y * self.w + x) as usize; self.deep[i] = GROUND; self.shade[i] = 0 } } }
        for e in 0..6 { let k = if e == 2 || e == 3 { c(0x8d7a78) } else { c(0xfff2d2) }; self.line(p[e], p[(e + 1) % 6], 0, 0, |g, x, y| g.dot(x, y, k)) }
    }
    fn man(&mut self, x: i32, y: i32, hue: usize, s: f32) { self.stack(5, hue as u8, x, y, (0.6, -0.8), 0, y + 1, s) }
    fn piece(&mut self, t: usize, x: i32, y: i32, tile: f32) {
        let st = self.state[t]; let u = tile / 160.; let p = |a: f32, b: f32| (x + (a * u) as i32, y + (b * u) as i32); let s = (u * 1.1).clamp(0.5, 1.7);
        if tile < 40. { return match st[3] { 1 => self.blit(BUSF, x, y + 5, y + 90, c(0x1c9a5a)), 2 => self.plant(0, 5, t, x, y + 5, y + 90, 0, 0), 3 => self.pipe(x, y + 3, 11), _ => self.blit(SIGN[2], x, y + 7, y + 90, 0) } }
        match st[3] {
            1 => { let q = p(-6., -8.); let w = (58. * u) as i32; let up = (15. * u) as i32; // shelter, then two buses at the bay
                self.slab(q.0 - w / 2 + 1, q.1 - up, w - 2, up * 3 / 4, q.1 - 2, c(0x9fc6d6)); self.slab(q.0 - w / 2 + 1, q.1 - up, w - 2, 1, q.1 - 1, c(0x5d87a5)); let mut i = 0; while i < 4 { self.slab(q.0 - w / 2 + i * (w - 2) / 3, q.1 - up, 2, up + 1, q.1, c(0x3b4560)); i += 1 }
                self.slab(q.0 - w / 2 + 4, q.1 - 3, w - 8, 2, q.1, c(0xa5673f)); self.slab(q.0 - w / 2 - 2, q.1 - up - 4, w + 4, 3, q.1 + 3, c(0x4f8fe0)); self.slab(q.0 - w / 2 - 2, q.1 - up - 5, w + 4, 1, q.1 + 3, c(0xa8d0ff)); self.slab(q.0 - w / 2 - 2, q.1 - up - 1, w + 4, 2, q.1 + 3, c(0x274c94));
                for i in 0..3 { let q = p(-22. + i as f32 * 13., -3.); self.man(q.0, q.1, t + i * 2, s) }
                let q = p(20., 26.); self.stack(2, 0, q.0, q.1, (0.95, 0.3), 0, q.1 + 5, s * 1.15); let q = p(-26., 16.); self.stack(2, 2, q.0, q.1, (0.95, 0.3), 0, q.1 + 5, s * 1.15) }
            2 => { const P: [(f32, f32, usize, f32); 13] = [(-4., -36., 0, 13.), (-34., -25., 1, 12.), (28., -28., 0, 15.), (-14., -18., 4, 14.), (52., -10., 1, 13.), (12., -10., 2, 15.), (-50., -2., 0, 14.), (-26., 4., 3, 13.), (36., 6., 0, 14.), (6., 14., 0, 15.), (-40., 24., 1, 12.), (-12., 32., 2, 13.), (26., 32., 0, 14.)];
                for (i, &(a, b, k, r)) in P.iter().enumerate() { let q = p(a, b); match st[4] { 0 => self.blit(SAPLING, q.0, q.1, q.1, 0), 1 => self.plant(k, near(r * u * 0.42) as i32, i, q.0, q.1, q.1, 0, 0), _ => self.plant(k, near(r * u * 0.62) as i32, i, q.0, q.1, q.1, 0, 0) } }
                if st[4] >= 2 { let q = p(18., 38.); self.man(q.0, q.1, t, s) } }
            3 => { let o = [p(-66., 2.), p(62., -30.), p(68., -6.), p(-60., 28.)]; self.cover(&o); let wall = (7. * u) as i32; // an open storm channel with its pump house
                for i in 0..self.spans { let (y0, a, b) = self.span[i]; for x in a as i32..b as i32 { let y0 = y0 as i32; let edge = y0 - (o[0].1 + (o[1].1 - o[0].1) * (x - o[0].0) / (o[1].0 - o[0].0)); let (px, py) = self.pin(x, y0); let k = if edge < wall { if edge < 1 { c(0xf4e6c8) } else if px.rem_euclid(7) == 0 { c(0x6f6478) } else { c(0x8d8292) } } else { let v = self.cloud(px * 2, py * 5); if v > 158 { c(0x9fd8f0) } else if v > 128 { c(0x3f9ad8) } else { c(0x2a78bd) } }; self.put(x, y0, y0 - 900, k) } }
                self.line(o[3], o[2], 0, 0, |g, x, y| { g.put(x, y, y - 800, c(0xfff2d2)); g.put(x, y + 1, y - 800, c(0x8d7a78)) });
                let b = [p(-24., -34.), p(8., -42.), p(14., -26.), p(-18., -18.)]; let fl = ((8. * u) as i32).max(2); self.block(&b, fl * 2 + 1, fl, c(0xe9dcc4), c(0x4f8fe0), 9, false);
                for a in [-34., 34.] { let q = p(a, if a < 0. { 5. } else { -12. }); let r = (6. * u) as i32; for j in -r..=r { let w = sqrt((r * r - j * j) as f32) as i32; self.slab(q.0 - w, q.1 + j, w * 2 + 1, 1, q.1, if j < -r / 2 { c(0xb8b0bc) } else { c(0x6c647a) }); if w > 2 { self.slab(q.0 - w + 2, q.1 + j, w * 2 - 3, 1, q.1, INK) } } self.slab(q.0 - r / 2, q.1 + 1, r.max(2), r * 2, q.1 + 1, c(0xc8ecfa)) }
                let q = p(-4., 40.); self.man(q.0, q.1, 5, s) }
            _ => { let b = [p(-44., -20.), p(30., -38.), p(44., -4.), p(-30., 14.)]; let fl = ((11. * u) as i32).max(3); self.block(&b, fl * 2 + 1, fl, c(0xfbf3e6), c(0xf3e8d6), 6, false); // mohalla clinic
                let q = p(0., -12.); let up = fl * 2 + 1; let r = (9. * u) as i32; let a = (r / 3).max(1); self.slab(q.0 - r - 1, q.1 - up - a - 1, r * 2 + 3, a * 2 + 3, 2000, WHITE); self.slab(q.0 - a - 1, q.1 - up - r * 3 / 4 - 1, a * 2 + 3, r * 3 / 2 + 3, 2000, WHITE); self.slab(q.0 - r, q.1 - up - a, r * 2 + 1, a * 2 + 1, 2000, HAZ[4]); self.slab(q.0 - a, q.1 - up - r * 3 / 4, a * 2 + 1, r * 3 / 2 + 1, 2000, HAZ[4]);
                let q = p(34., 24.); self.stack(7, 0, q.0, q.1, (0.95, 0.3), 0, q.1 + 4, s * 1.2); for i in 0..4 { let q = p(-42. + i as f32 * 12., 26. - i as f32 * 3.); self.man(q.0, q.1, t + i, s) } }
        }
    }
    fn pipe(&mut self, x: i32, y: i32, w: i32) { let r = (w / 6).clamp(2, 6); let z = y + 40; self.slab(x - w / 2, y - r * 2, w, r * 2, z, HAZ[3]); self.slab(x - w / 2, y - r * 2, w, (r / 2).max(1), z, c(0x7cc4f0)); self.slab(x - w / 2, y - (r / 2).max(1), w, (r / 2).max(1), z, c(0x124c78)); for e in [-w / 2, w / 2 - 1] { self.slab(e + x - 1, y - r * 2 - 1, 3, r * 2 + 2, z, c(0x124c78)); self.slab(e + x - 1, y - r * 2 - 1, 1, r * 2 + 2, z, c(0x4f9fd4)) } }
    // ---- what moves ----
    fn alive(&mut self, ms: i32) {
        self.live = true; let tile = 300. / self.mpp; let s = (1.95 / self.mpp).clamp(0.62, 1.5);
        for want in 1..3u8 { for t in 0..self.nt { if self.state[t][8] != want { continue } let mut p = self.hex(t, 0.97); for q in p.iter_mut() { q.1 += self.lift(t) } let k = if want == 2 { YELLOW } else { WHITE };
            for up in [1, 0] { for e in 0..6 { self.line(p[e], p[(e + 1) % 6], if want == 1 { 5 } else { 0 }, ms / 90 % 10, |g, x, y| { let (y, k) = (y - up, if up == 0 { k } else { dark(k, 12) }); for y in [y, y - 1] { if x >= 0 && y >= 0 && x < g.w && y < g.h { let i = (y * g.w + x) as usize; g.px[i] = if g.deep[i] <= ROAD { k } else { toward(g.px[i], k, 7) } } } }) } } } }
        if tile > 74. {
            for i in 0..NV { let v = self.mover[i]; let q = self.to(v.x, v.y); if q.0 < -20 || q.1 < -20 || q.0 > self.w + 20 || q.1 > self.h + 30 { continue } let t = self.shape[v.road as usize].tile as usize; let (ex, ey) = (v.x - self.tile[t].0 as f32, v.y - self.tile[t].1 as f32); if self.state[t][3] > 0 && ex * ex + ey * ey < 8300. { continue } let y = q.1 + self.lift(t); let hop = if v.kind == 5 { (ms / 160 + i as i32) & 1 } else { 0 }; self.stack(v.kind, v.hue, q.0, y - hop, self.heading(v.dx, v.dy), 0, y + 1, s) }
            let high = (24. / self.mpp) as i32; // the metro: four coaches, end to end
            for i in self.r1..self.m1 { let a = self.shape[i]; if a.tag > 0 { continue } let mut len = 0.; let gap = 31.; for pass in 0..2 { let head = if pass == 0 { 0. } else { (ms % 4000000) as f32 * 0.05 + i as f32 * 517. }; let run = len + 1500.; let head = if pass == 0 { 0. } else { head - floor(head / run) * run }; let mut d = 0.;
                for j in 0..a.n as usize - 1 { let (p, q) = (self.pts[a.at as usize + j], self.pts[a.at as usize + j + 1]); let (dx, dy) = ((q.0 - p.0) as f32, (q.1 - p.1) as f32); let l = sqrt(dx * dx + dy * dy).max(0.5);
                    if pass == 1 { for k in 0..4 { let e = head - k as f32 * gap * 2. - d; if e >= 0. && e < l { let q = self.to(p.0 as f32 + dx * e / l, p.1 as f32 + dy * e / l); self.stack(6, 0, q.0, q.1, self.heading(dx / l, dy / l), high + 1, q.1 + high + 9, s * 1.1) } } }
                    d += l } len = d } }
            for i in 0..9 { let a = ms / 24 + i * 911; let (x, y) = ((a + i * 137).rem_euclid(self.w + 60) - 30, (i * 97 + (a >> 3) % 40).rem_euclid(self.h)); let up = (ms / 130 + i) & 3; let k = c(0x3b3350); self.slab(x, y, 2, 1, 9000, k); self.slab(x - 2, y - (up < 2) as i32, 2, 1, 9000, k); self.slab(x + 2, y - (up < 2) as i32, 2, 1, 9000, k) } // pigeons
        }
        self.live = false
    }
    /// Haze, sun, cloud shadow and rain, laid over the finished picture
    fn air(&mut self, ms: i32, smog: i32, heat: i32, wet: i32) {
        const B: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]; let (w, h) = (self.w, self.h); let (ou, ov) = (self.ou as i32, self.ov as i32);
        if heat > 5 { for y in 0..h { if (ms / 90 + y).rem_euclid(24) < heat / 2 && y % 3 == 0 { let r = (y * w) as usize; self.px.copy_within(r..r + w as usize - 1, r + 1) } } }
        let shadow = smog < 3 && heat < 6; let haze = c(0xb79c85); let warm = c(0xffb04a); let cool = c(0x2f4f78);
        for y in 0..h { for x in 0..w { let i = (y * w + x) as usize; let v = self.noise[(((y - ov + ms / 110) >> 1 & 127) * 128 + ((x + ou + ms / 45) >> 1 & 127)) as usize] as i32 + B[((y & 3) * 4 + (x & 3)) as usize]; let mut p = self.px[i];
            if shadow && v > 158 { p = dark(p, 3) }
            if heat > 0 { p = toward(p, warm, heat / 3) } if wet > 0 { p = toward(p, cool, wet / 2) } if smog > 0 { p = toward(p, haze, (smog * (70 + v) / 190).min(13)) }
            self.px[i] = p } }
        if wet > 0 { let n = w * h / 3600 * wet; for i in 0..n { let a = (i as u32).wrapping_mul(2654435761); let sp = 300 + (a >> 28) as i32 * 9; let y = ((a >> 8) as i32 % (h + 20) + ms * sp / 1000 % (h + 20)) % (h + 20); let x = ((a >> 4) as i32 % (w + 60) - y / 3 + 60).rem_euclid(w + 30);
            for j in 0..7 { let q = (x + j / 3, y - 5 - j); if q.0 >= 0 && q.1 >= 0 && q.0 < w && q.1 < h { let k = (q.1 * w + q.0) as usize; self.px[k] = toward(self.px[k], c(0xe6f6ff), 9 - j) } }
            if wet > 2 && i % 3 == 0 && (ms / 120 + i) % 4 == 0 { let q = (x * 7 % w, (a >> 12) as i32 % h); for (dx, dy) in [(-1, 0), (1, 0), (0, -1)] { let (x, y) = (q.0 + dx, q.1 + dy); if x >= 0 && y >= 0 && x < w && y < h { self.px[(y * w + x) as usize] = c(0xd8f0fb) } } } } }
    }
    fn drive(&mut self, dt: f32) {
        const SPEED: [f32; 6] = [42., 52., 36., 58., 3., 9.];
        for i in 0..NV { let mut v = self.mover[i]; if v.road == 0 { self.spawn(i); continue }
            let s = self.shape[v.road as usize]; let (a, b) = if v.back { (v.seg + 1, v.seg) } else { (v.seg, v.seg + 1) }; let (p, q) = (self.pts[s.at as usize + a as usize], self.pts[s.at as usize + b as usize]);
            let (dx, dy) = ((q.0 - p.0) as f32, (q.1 - p.1) as f32); let l = sqrt(dx * dx + dy * dy).max(0.5); v.along += SPEED[v.kind as usize] * dt * (0.8 + (i % 5) as f32 * 0.1);
            let k = (v.along / l).min(1.); v.dx = dx / l; v.dy = dy / l; let keep = if v.kind == 5 { [18., 15., 11., 7., 3.][s.tag as usize % 5] } else { [8., 6., 4., 2., 1.][s.tag as usize % 5] }; // India drives on the left
            v.x = p.0 as f32 + dx * k - v.dy * keep; v.y = p.1 as f32 + dy * k + v.dx * keep;
            if v.along >= l { v.along = 0.; if v.back && v.seg > 0 { v.seg -= 1 } else if !v.back && v.seg + 2 < s.n { v.seg += 1 } else { let e = q; let from = v.road; let mut n = 0; // end of this stretch: take any road that starts here
                for j in self.p1..self.r1 { if j as u16 == from { continue } let r = self.shape[j]; if r.tag > 3 || (v.kind == 2 && r.tag > 1) || (v.kind != 4 && r.tag > s.tag + 1) { continue } for end in 0..2 { let z = self.pts[r.at as usize + if end == 0 { 0 } else { r.n as usize - 1 }]; let (ax, ay) = ((z.0 - e.0) as i32, (z.1 - e.1) as i32); if ax * ax + ay * ay < 22 * 22 { n += 1; if self.rnd() % n == 0 { v.road = j as u16; v.back = end == 1; v.seg = if end == 1 { r.n - 2 } else { 0 } } } } }
                if n == 0 { v.back = !v.back } } }
            self.mover[i] = v }
    }
    fn spawn(&mut self, i: usize) {
        for _ in 0..60 { let kind = [0, 0, 1, 1, 1, 3, 3, 0, 4, 5, 5, 2, 1, 5][i % 14]; let j = self.p1 + self.rnd() as usize % (self.r1 - self.p1); let s = self.shape[j]; let ok = match kind { 2 => s.tag < 2, 4 | 5 => s.tag == 3 || s.tag == 2, _ => s.tag < 3 || (s.tag == 3 && self.rnd() % 12 == 0) }; if !ok { continue }
            let back = self.rnd() & 1 == 1; let seg = (self.rnd() % (s.n as u32 - 1)) as u16; let hue = self.rnd() as u8; let along = (self.rnd() % 20) as f32; self.mover[i] = Mover { road: j as u16, seg, along, back, kind, hue, x: 0., y: 0., dx: 1., dy: 0. }; return }
    }
    // ---- filling in what the map leaves out ----
    fn away(&self, i: usize, x: f32, y: f32, shut: bool) -> (f32, bool) { // squared distance to a shape's outline, and whether the point is inside it
        let s = self.shape[i]; let n = s.n as usize; let (mut best, mut inside) = (1e9f32, false);
        for k in 0..if shut { n } else { n - 1 } { let (a, b) = (self.pts[s.at as usize + k], self.pts[s.at as usize + (k + 1) % n]); let (ax, ay, bx, by) = (a.0 as f32, a.1 as f32, b.0 as f32, b.1 as f32); let (dx, dy) = (bx - ax, by - ay);
            let f = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy).max(0.1)).clamp(0., 1.); let (ex, ey) = (x - ax - dx * f, y - ay - dy * f); best = best.min(ex * ex + ey * ey); if (ay > y) != (by > y) && x < ax + (y - ay) * dx / dy { inside = !inside } }
        (best, inside && shut)
    }
    fn free(&self, t: usize, x: f32, y: f32, pad: f32, park: bool) -> bool {
        let (dx, dy) = ((x - self.tile[t].0 as f32).abs(), (y - self.tile[t].1 as f32).abs()); if dx > 149. - pad || dx * 0.5 + dy * 0.866 > 149. - pad { return false }
        let (a, z) = (self.from[t], self.from[t + 1]); for i in a[0]..z[0] { let q = self.away(i as usize, x, y, true); if q.1 || q.0 < pad * pad { return false } }
        if !park { for i in a[1]..z[1] { let q = self.away(i as usize, x, y, true); if q.1 || q.0 < pad * pad { return false } } }
        for i in a[2]..z[2] { let r = pad + [15., 12., 8., 4.7, 2.][self.shape[i as usize].tag as usize % 5]; if self.away(i as usize, x, y, false).0 < r * r { return false } } true
    }
    fn sow(&mut self, t: usize, x: f32, y: f32, kind: u8, size: u8) { if self.trees < NG { let seed = self.rnd() as u8; self.tree[self.trees] = Tree { x: x as i16, y: y as i16, tile: t as u8, kind, size, seed }; self.trees += 1 } }
    fn species(&mut self) -> u8 { match self.rnd() >> 5 & 31 { 0..=15 => 0, 16..=20 => 1, 21 | 22 => 2, 23 => 3, _ => 4 } }
    /// OpenStreetMap has streets for all of Janakpuri but houses for only part of it. Plain houses line the bare lanes, and trees go where there is room. Decoration only: the rules never see them
    fn settle(&mut self) {
        self.m1 = self.ns;
        for t in 0..self.nt { self.fill[t] = self.ns as u16; for i in self.from[t][2] as usize..self.from[t + 1][2] as usize { let s = self.shape[i]; if s.tag != 3 && s.tag != 2 { continue }
            for k in 0..s.n as usize - 1 { let (a, b) = (self.pts[s.at as usize + k], self.pts[s.at as usize + k + 1]); let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32); let l = sqrt(dx * dx + dy * dy); if l < 15. { continue } let (ux, uy) = (dx / l, dy / l);
                for side in [1f32, -1.] { let mut d = 8.5; while d < l - 6. { let r = self.rnd(); let (hw, hd) = (6.2 + (r & 3) as f32 * 0.5, 5.6 + (r >> 2 & 3) as f32 * 0.7); let off = if s.tag == 2 { 8. } else { 4.7 } + 2.4 + hd; let (x, y) = (a.0 as f32 + ux * d - uy * off * side, a.1 as f32 + uy * d + ux * off * side); d += 15.2 + (r >> 4 & 7) as f32 * 0.4;
                    if r >> 9 & 15 == 0 || self.ns >= NS || self.np + 4 >= NP || !self.free(t, x, y, hd + 0.6, false) { continue }
                    if (self.fill[t] as usize..self.ns).any(|j| { let q = self.shape[j]; let (ex, ey) = (q.cx as f32 - x, q.cy as f32 - y); ex * ex + ey * ey < 171. }) { continue }
                    let at = self.np as u32; for (p, q) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] { let (p, q) = (p * hw, q * hd); self.pts[self.np] = (near(x + ux * p - uy * q) as i16, near(y + uy * p + ux * q) as i16); self.np += 1 }
                    let c = self.tile[t]; let (ex, ey) = (x - c.0 as f32, y - c.1 as f32); self.shape[self.ns] = Shape { at, n: 4, tile: t as u8, tag: [7, 10, 11, 11, 14, 11, 7, 10][(r >> 14 & 7) as usize], near: sqrt(ex * ex + ey * ey).min(255.) as u8, hue: (r >> 18) as u8, cx: x as i16, cy: y as i16 }; self.ns += 1 } } } } }
        self.fill[self.nt] = self.ns as u16;
        for t in 0..self.nt {
            for i in self.from[t][1] as usize..self.from[t + 1][1] as usize { let s = self.shape[i]; let (mut a, mut b) = ((i16::MAX, i16::MAX), (i16::MIN, i16::MIN)); for k in 0..s.n as usize { let p = self.pts[s.at as usize + k]; a = (a.0.min(p.0), a.1.min(p.1)); b = (b.0.max(p.0), b.1.max(p.1)) } let wide = (b.0 - a.0).min(b.1 - a.1) > 70;
                let mut y = a.1 as f32 + 5.; while y < b.1 as f32 { let mut x = a.0 as f32 + 5.; while x < b.0 as f32 { let r = self.rnd(); let (px, py) = (x + (r & 7) as f32, y + (r >> 3 & 7) as f32); let q = self.away(i, px, py, true); let (ex, ey) = (px - s.cx as f32, py - s.cy as f32);
                    if q.1 && q.0 > 9. && (q.0 < 260. || r >> 7 & 3 == 0) && r >> 9 & 7 > 1 && !(wide && ex * ex + ey * ey < 900.) && self.free(t, px, py, 2., true) { let k = self.species(); self.sow(t, px, py, k, 9 + (r >> 12 & 7) as u8) } x += 15. } y += 15. } }
            for i in self.from[t][2] as usize..self.from[t + 1][2] as usize { let s = self.shape[i]; if s.tag > 3 { continue } let half = [15., 12., 8., 4.7][s.tag as usize];
                for k in 0..s.n as usize - 1 { let (a, b) = (self.pts[s.at as usize + k], self.pts[s.at as usize + k + 1]); let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32); let l = sqrt(dx * dx + dy * dy).max(1.); let mut d = 7.; let mut flip = 1.;
                    while d < l { let r = self.rnd(); let off = (half + 3.4) * flip; let (x, y) = (a.0 as f32 + dx / l * d - dy / l * off, a.1 as f32 + dy / l * d + dx / l * off); flip = -flip; d += if s.tag < 2 { 17. } else { 24. } + (r & 7) as f32;
                        if !self.free(t, x, y, 1.6, true) || self.crowd(t, x, y, 60.) { continue } if s.tag < 2 && r >> 4 & 3 == 0 { self.sow(t, x, y, 6, 0) } else if r >> 6 & 3 > 0 { let k = self.species(); self.sow(t, x, y, k, 7 + (r >> 10 & 3) as u8) } } } }
            for _ in 0..150 { let r = self.rnd(); let (x, y) = (self.tile[t].0 as f32 + (r % 300) as f32 - 150., self.tile[t].1 as f32 + (r >> 12) as f32 % 340. - 170.); if self.free(t, x, y, 6., false) && !self.crowd(t, x, y, 130.) { let k = if r >> 9 & 7 < 2 { 5 } else { self.species() }; self.sow(t, x, y, k, 8 + (r >> 20 & 7) as u8) } }
        }
    }
    fn crowd(&self, t: usize, x: f32, y: f32, d: f32) -> bool { (self.fill[t] as usize..self.fill[t + 1] as usize).any(|j| { let (ex, ey) = (self.shape[j].cx as f32 - x, self.shape[j].cy as f32 - y); ex * ex + ey * ey < d }) }
}
/// Length, width and height of each model in voxels: auto, car, bus, scooter, cow, person, metro coach, ambulance
const SIZE: [(i32, i32, i32); 8] = [(11, 6, 9), (15, 7, 7), (28, 8, 11), (9, 3, 9), (13, 5, 9), (3, 3, 8), (30, 7, 9), (17, 7, 9)];
fn vox(kind: u8, hue: u8, i: i32, j: i32, k: i32) -> u32 {
    let (l, w, _) = SIZE[kind as usize]; let own = PAINT[hue as usize % 6]; let rim = j == 0 || j == w - 1; let glass = c(0x86c3d9); let night = c(0x353b58); let shirt = [c(0xd8432f), c(0xf1ede2), c(0x3466c2), c(0xe0559a), c(0xf0b030), c(0x3fa37c)][(hue >> 3) as usize % 6]; let skin = c(0x9a5f3e);
    let wheel = |a: i32, b: i32| rim && (i - a).abs() <= 1 || rim && (i - b).abs() <= 1;
    match kind {
        0 => match k { 0 => if (rim && (1..=3).contains(&i)) || (i >= 8 && (2..=3).contains(&j)) { INK } else { 0 },
            1..=3 => if i > 8 && rim { 0 } else if i == 0 && k == 2 && rim { c(0xff5a45) } else if i == 10 && k == 2 { c(0xfff3b0) } else if k == 3 && i < 8 { YELLOW } else { GREEN },
            4..=6 => if i < 2 { c(0x25583c) } else if i == 8 && !rim { if k == 4 { GREEN } else { glass } } else if (i == 4 || i == 8) && rim { INK } else if i == 6 && (2..=3).contains(&j) { if k == 6 { skin } else { c(0xb79a62) } } else if i == 3 && (1..=4).contains(&j) && hue & 1 == 0 { if k == 6 { skin } else { shirt } } else { 0 },
            7 => if i < 10 { c(0xe0a814) } else { 0 }, _ => if (1..=8).contains(&i) && !rim { c(0xffdc4a) } else { 0 } },
        1 | 7 => { let van = kind == 7; let (body, roof) = if van { (WHITE, WHITE) } else if hue % 6 == 3 { (own, YELLOW) } else { (own, lite(own, 4)) }; let (a, b) = if van { (0, 13) } else { (3, 11) }; let end = i == 0 || i == l - 1;
            match k { 0 => if wheel(3, l - 4) { INK } else { 0 }, 1..=3 => if end && rim { 0 } else if i == l - 1 && k == 2 && (j == 1 || j == w - 2) { c(0xfff3b0) } else if i == 0 && k == 2 && (j == 1 || j == w - 2) { c(0xff5a45) } else if van && k == 2 { c(0xd8432f) } else if k == 1 { dark(body, 3) } else { body },
                4 | 5 => if i < a || i > b || (!van && rim) { 0 } else if i == a || i == b { glass } else if i == 7 || (van && i < 9) { body } else { night },
                6 => if i <= a || i >= b || (!van && rim) { if van && i <= b { roof } else { 0 } } else { roof }, _ => if van && (9..=10).contains(&i) { if j < 2 || j > 4 { 0 } else if hue as i32 + j & 1 == 0 { c(0x3f7fe0) } else { c(0xd8432f) } } else { 0 } } }
        2 => { let body = [c(0x1f9d5c), c(0xd8432f), c(0x2f86d6)][hue as usize % 3]; match k { 0 => if wheel(5, 21) { INK } else { 0 }, 1..=3 => if k == 3 { WHITE } else if i == 27 && k == 2 && (j == 1 || j == 6) { c(0xfff3b0) } else if i == 0 && k == 2 && (j == 1 || j == 6) { c(0xff5a45) } else if j == 0 && (23..=24).contains(&i) { night } else { body },
            4..=6 => if i == 27 || i == 0 { glass } else if i % 5 == 0 { body } else if rim { if k == 6 { glass } else { night } } else { night }, 7 => if i == 27 && !rim { c(0xffb52e) } else { body }, 8 => body, 9 => if rim || i == 0 || i == 27 { 0 } else { lite(body, 5) }, _ => if ((5..=9).contains(&i) || (16..=20).contains(&i)) && (2..=5).contains(&j) { c(0xe6e2da) } else { 0 } } }
        3 => match k { 0 | 1 => if j == 1 && (i <= 1 || i == 7 || i == 6) { INK } else if k == 1 && j == 1 { own } else { 0 }, 2 => if j == 1 && i < 8 { own } else { 0 }, 3 => if (2..=5).contains(&i) { if j == 1 { INK } else { c(0x32406e) } } else if i == 7 && j == 1 { c(0xfff3b0) } else { 0 },
            4..=6 => if (3..=4).contains(&i) { shirt } else if k == 4 && i == 6 { INK } else { 0 }, _ => if (3..=4).contains(&i) && j == 1 { if hue & 3 == 0 { skin } else { own } } else { 0 } },
        4 => { let hide = if (i * 3 + j * 5 + hue as i32) % 7 < 2 { c(0xa8683f) } else { c(0xfaf3e6) }; match k { 0..=2 => if (i == 1 || i == 7) && rim { if k == 0 { INK } else { c(0xd9ccb8) } } else { 0 }, 3..=5 => if i < 9 { hide } else if k == 5 && (1..=3).contains(&j) { if i == 12 { c(0xe0a0a0) } else { hide } } else { 0 }, 6 => if i < 9 && !rim { hide } else if i > 8 && (1..=3).contains(&j) && i < 12 { hide } else { 0 }, 7 => if (6..=7).contains(&i) && j == 2 { hide } else if (9..=10).contains(&i) && (1..=3).contains(&j) { hide } else { 0 }, _ => if i == 9 && (j == 1 || j == 3) { INK } else { 0 } } }
        5 => match k { 0..=2 => if i == 1 && (hue & 1 == 0 || j != 1) { if hue & 1 == 0 { shirt } else { c(0x32406e) } } else { 0 }, 3..=5 => if i == 1 || (j == 1 && k > 3) { shirt } else { 0 }, 6 => if j == 1 && i > 0 { skin } else if j == 1 { INK } else { 0 }, _ => if j == 1 && i < 2 { INK } else { 0 } },
        _ => match k { 0 => c(0x4c4860), 1 | 2 => c(0xd5d8e2), 3 => c(0x2f6fd0), 4 | 5 => if i % 6 == 0 { c(0xd5d8e2) } else if rim || i == 29 { night } else { c(0xd5d8e2) }, 6 => c(0x2f6fd0), 7 => c(0xe9ebf0), _ => if rim || i == 0 || i == 29 { 0 } else if (8..=12).contains(&i) || (18..=22).contains(&i) { c(0xa9adbd) } else { WHITE } },
    }
}

struct Read { i: usize }
impl Read {
    fn u(&mut self, g: &World) -> u32 { let (mut n, mut k) = (0, 0); loop { let b = g.inbuf[self.i]; self.i += 1; n |= ((b & 127) as u32) << k; if b < 128 { return n } k += 7 } }
    fn s(&mut self, g: &World) -> i16 { let n = self.u(g); ((n >> 1) as i32 ^ -((n & 1) as i32)) as i16 }
    fn list(&mut self, g: &mut World, at: &mut (i16, i16), tagged: bool, tile: usize) {
        for _ in 0..self.u(g) { let tag = if tagged { self.u(g) as u8 } else { 0 }; let n = self.u(g) as usize; let first = g.np; let (mut sx, mut sy) = (0i32, 0i32);
            for _ in 0..n { at.0 += self.s(g); at.1 += self.s(g); g.pts[g.np] = *at; g.np += 1; sx += at.0 as i32; sy += at.1 as i32 }
            let (cx, cy) = (sx / n as i32, sy / n as i32); let c = g.tile[tile]; let (dx, dy) = ((cx - c.0 as i32) as f32, (cy - c.1 as i32) as f32);
            g.shape[g.ns] = Shape { at: first as u32, n: n as u16, tile: tile as u8, tag, near: sqrt(dx * dx + dy * dy).min(255.) as u8, hue: (first as u32).wrapping_mul(2654435761).rotate_left(9) as u8, cx: cx as i16, cy: cy as i16 }; g.ns += 1; if tagged { *at = g.pts[first] } }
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
        for t in 0..g.nt { home.0 += r.s(g); home.1 += r.s(g); g.tile[t] = home; g.from[t][pass] = g.ns as u16;
            for k in 0..3 { let mut at = home; let keep = (g.ns, g.np); r.list(g, &mut at, k != 1, t); if k != pass { g.ns = keep.0; g.np = keep.1 } } }
        let end = g.nt; g.from[end][pass] = g.ns as u16;
        match pass { 0 => g.b1 = g.ns, 1 => g.p1 = g.ns, _ => { g.r1 = g.ns; let mut at = (0, 0); r.list(g, &mut at, true, 0) } } }
    let shapes = g.ns; g.settle(); g.grow();
    // soft cloud noise that tiles every 128 pixels
    for y in 0..128 { for x in 0..128 { let mut v = 0.; for (step, much) in [(32, 0.55), (16, 0.3), (8, 0.15)] { let n = 128 / step; let (i, j) = (x / step, y / step); let e = |q: i32| { let f = q as f32 / step as f32; f * f * (3. - 2. * f) }; let (fx, fy) = (e(x % step), e(y % step)); let p = |a: i32, b: i32| (mixup(a % n + step * 9, b % n) & 255) as f32; v += much * ((p(i, j) * (1. - fx) + p(i + 1, j) * fx) * (1. - fy) + (p(i, j + 1) * (1. - fx) + p(i + 1, j + 1) * fx) * fy) } g.noise[(y * 128 + x) as usize] = v as u8 } }
    for _ in 0..40 { g.drive(0.25) } // let the traffic spread out before anyone sees it
    shapes
}
#[no_mangle] pub unsafe extern "C" fn view(w: i32, h: i32, cx: f32, cy: f32, mpp: f32, ca: f32, sa: f32) {
    let g = &mut G; g.w = w; g.h = h.min(MAXPX as i32 / w); g.mpp = mpp; g.ca = ca; g.sa = sa; g.ou = floor((cx * ca + cy * sa) / mpp); g.ov = floor((-cx * sa + cy * ca) * SQUASH / mpp);
    for i in 0..g.nt { let key = |t: u8| -(g.tile[t as usize].0 as f32) * sa + g.tile[t as usize].1 as f32 * ca; let mut j = i; while j > 0 && key(g.order[j - 1]) < key(i as u8) { g.order[j] = g.order[j - 1]; j -= 1 } g.order[j] = i as u8 }
}
#[no_mangle] pub unsafe extern "C" fn render(ms: i32, dt: f32, back: u32, smog: i32, heat: i32, wet: i32) {
    let g = &mut G; if dt > 0. { g.drive(dt) }
    let mut key = 2166136261u32; let mut eat = |v: u32| key = (key ^ v).wrapping_mul(16777619); for v in [g.w as u32, g.h as u32, g.mpp.to_bits(), g.ca.to_bits(), g.ou.to_bits(), g.ov.to_bits(), back, (wet > 2) as u32] { eat(v) } for t in 0..g.nt { for k in 0..8 { eat(g.state[t][k] as u32) } }
    if key != g.key { g.key = key; g.still(c(back), wet > 2) }
    let n = (g.w * g.h) as usize; g.px[..n].copy_from_slice(&g.base[..n]); g.alive(ms); g.air(ms, smog, heat, wet)
}
/// A 44 by 36 picture of something you can build, for its button
#[no_mangle] pub unsafe extern "C" fn icon(kind: u32) -> *const u32 {
    let g = &mut G; g.w = 44; g.h = 36; g.key = 0; g.base[..44 * 36].fill(0); g.deep[..44 * 36].fill(GROUND); let s = 1.45;
    match kind { 0 => g.stack(2, 0, 22, 25, (0.94, -0.34), 1, 30, s), 1 => { g.plant(1, 6, 0, 9, 29, 20, 0, 0); g.plant(2, 6, 1, 34, 28, 21, 0, 0); g.plant(0, 8, 0, 21, 34, 34, 0, 0) }
        2 => { for j in -13..=13i32 { let w = sqrt((13 * 13 - j * j) as f32 + 0.5) as i32; g.slab(22 - w, 15 + j, w * 2, 1, 1, if j < -7 { c(0xd9d3da) } else { c(0x9c93a3) }) } for j in -9..=9i32 { let w = sqrt((9 * 9 - j * j) as f32 + 0.5) as i32; g.slab(22 - w, 15 + j, w * 2, 1, 2, c(0x2b2440)); if j > 0 { g.slab(22 - w, 15 + j, w * 2, 1, 3, if j == 1 { c(0xc8ecfa) } else { c(0x2f8fd6) }) } } g.slab(15, 20, 14, 14, 4, c(0x2f8fd6)); g.slab(17, 20, 2, 12, 5, c(0xa9dcf5)); g.slab(24, 22, 2, 12, 5, c(0xa9dcf5)); g.slab(11, 32, 22, 4, 6, c(0xc8ecfa)); g.slab(8, 34, 28, 2, 6, c(0x2f8fd6)) }
        _ => { g.block(&[(4, 20), (28, 13), (40, 24), (16, 32)], 17, 8, c(0xfbf3e6), c(0xf0e4d0), 6, false); for (x, y, w, h, k) in [(14, 2, 16, 8, WHITE), (17, 0, 10, 13, WHITE), (15, 4, 14, 4, HAZ[4]), (20, 1, 4, 10, HAZ[4])] { g.slab(x, y, w, h, 99, k) } } }
    g.base.as_ptr()
}
/// Small round map of the whole board, with a box for what the main view shows
#[no_mangle] pub unsafe extern "C" fn radar(cx: f32, cy: f32, mpp: f32) {
    let g = &mut G; let keep = (g.mpp, g.ou, g.ov); let (u, v) = (keep.1 * keep.0, keep.2 * keep.0); g.to_radar = true; g.radar.fill(0); g.mpp = mpp; g.ou = floor((cx * g.ca + cy * g.sa) / mpp); g.ov = floor((-cx * g.sa + cy * g.ca) * SQUASH / mpp);
    for t in 0..g.nt { let p = g.hex(t, 1.06); g.cover(&p); g.paint(0, |g, x, y| g.lens(t).unwrap_or_else(|| g.ground(t, x, y))) }
    for i in g.r1..g.m1 { let s = g.shape[i]; let (o, n) = g.outline(s, 0); for j in 0..n - 1 { g.line(o[j], o[j + 1], 0, 0, |g, x, y| g.dot(x, y, if s.tag == 0 { c(0x4f8ff0) } else { c(0xd0207f) })) } }
    for t in 0..g.nt { let k = g.state[t][3]; if k > 0 { let q = g.to(g.tile[t].0 as f32, g.tile[t].1 as f32); for y in -1..2 { for x in -1..2 { g.dot(q.0 + x, q.1 + y, INK) } } g.dot(q.0, q.1, [WHITE, c(0x5fe39a), c(0x86c04e), c(0x7cc4f0), c(0xff7ac0)][k as usize % 5]) } }
    let (x, y) = (near(u / mpp - g.ou) as i32 + RW as i32 / 2, near(g.ov - v / mpp) as i32 + RH as i32 / 2); let (w, h) = ((g.w as f32 * keep.0 / mpp) as i32, (g.h as f32 * keep.0 / mpp) as i32);
    let (x0, y0, x1, y1) = ((x - w / 2).max(0), (y - h / 2).max(0), (x + w / 2).min(RW as i32 - 1), (y + h / 2).min(RH as i32 - 1)); for (a, b) in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))] { g.line(a, b, 0, 0, |g, x, y| g.dot(x, y, WHITE)) }
    g.to_radar = false; g.mpp = keep.0; g.ou = keep.1; g.ov = keep.2
}

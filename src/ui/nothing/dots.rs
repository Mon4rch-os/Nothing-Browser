//! Dot matrix: the lettering, the small signs and the pictures that are made of dots.
use super::*;
use std::sync::OnceLock;

/// A round display. `n` dots across, every dot has a brightness from 0 to 1.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Buf { pub n: usize, pub v: Vec<f32> }
impl Buf {
    pub fn new(n: usize) -> Buf { Buf { n, v: vec![0.0; n * n] } }
    /// Is there a dot here? The display is a disc, not a square.
    pub fn on(n: usize, x: i32, y: i32) -> bool { let c = (n as f32 - 1.0) / 2.0; let (dx, dy) = (x as f32 - c, y as f32 - c); x >= 0 && y >= 0 && (x as usize) < n && (y as usize) < n && dx * dx + dy * dy <= (c + 0.5) * (c + 0.5) }
    pub fn set(&mut self, x: i32, y: i32, b: f32) { if Buf::on(self.n, x, y) { let i = y as usize * self.n + x as usize; self.v[i] = self.v[i].max(b.clamp(0.0, 1.0)); } }
    pub fn cut(&mut self, x: i32, y: i32) { if Buf::on(self.n, x, y) { let i = y as usize * self.n + x as usize; self.v[i] = 0.0; } }
    /// Ask every dot for its brightness. `f` gets the place measured from the middle, where 1 is the edge.
    pub fn fill(&mut self, f: impl Fn(f32, f32) -> f32) { let c = (self.n as f32 - 1.0) / 2.0; for y in 0..self.n { for x in 0..self.n { self.set(x as i32, y as i32, f((x as f32 - c) / (c + 0.5), (y as f32 - c) / (c + 0.5))); } } }
    /// A picture made of rows, in the middle. `#` is bright, `+` half, `-` dim.
    pub fn art(&mut self, a: &[&str], dx: i32, dy: i32, b: f32) { let w = a.iter().map(|r| r.len()).max().unwrap_or(0) as i32; let (x0, y0) = ((self.n as i32 - w) / 2 + dx, (self.n as i32 - a.len() as i32) / 2 + dy); for (y, r) in a.iter().enumerate() { for (x, c) in r.bytes().enumerate() { let k = match c { b'#' => 1.0, b'+' => 0.5, b'-' => 0.22, _ => continue }; self.set(x0 + x as i32, y0 + y as i32, k * b); } } }
    /// The same with every dot as a block of `k` by `k`.
    pub fn art_x(&mut self, a: &[&str], k: i32, dy: i32, b: f32) { let w = a.iter().map(|r| r.len()).max().unwrap_or(0) as i32 * k; let (x0, y0) = ((self.n as i32 - w) / 2, (self.n as i32 - a.len() as i32 * k) / 2 + dy); for (y, r) in a.iter().enumerate() { for (x, c) in r.bytes().enumerate() { if c == b'#' { for j in 0..k { for i in 0..k { self.set(x0 + x as i32 * k + i, y0 + y as i32 * k + j, b); } } } } } }
    /// A straight line from the middle outwards.
    pub fn hand(&mut self, turn: f32, len: f32, b: f32) { let c = (self.n as f32 - 1.0) / 2.0; let a = turn * std::f32::consts::TAU; let l = len * (c + 0.4); let m = (l * 2.0) as i32; for i in 0..=m { let d = l * i as f32 / m.max(1) as f32; self.set((c + a.sin() * d).round() as i32, (c - a.cos() * d).round() as i32, b); } }
    /// Letters of the large face, centred on a line.
    pub fn text(&mut self, s: &str, y: i32, b: f32) { let w = width(s) as i32; let mut x = (self.n as i32 - w + 1) / 2; for c in s.chars() { let Some((g, a, e)) = glyph(c) else { continue }; for (j, row) in g.iter().enumerate() { for i in a..e { if row >> (4 - i) & 1 == 1 { self.set(x + (i - a) as i32, y + j as i32, b); } } } x += (e - a) as i32 + 1; } }
    /// Small letters and numbers, 3 by 5, for where there is no room.
    pub fn tiny(&mut self, s: &str, x: i32, y: i32, b: f32) { let mut x = x; for c in s.chars() { let g = tiny(c); for (j, row) in g.iter().enumerate() { for i in 0..3 { if row >> (2 - i) & 1 == 1 { self.set(x + i, y + j as i32, b); } } } x += 4; } }
    /// Light running round the edge, clockwise from the top.
    pub fn ring(&mut self, p: f32, b: f32, back: f32) { let n = self.n; let c = (n as f32 - 1.0) / 2.0; for y in 0..n as i32 { for x in 0..n as i32 { let (dx, dy) = (x as f32 - c, y as f32 - c); let d = dx.hypot(dy); if d < c - 0.45 || !Buf::on(n, x, y) { continue; } let a = (dx.atan2(-dy) / std::f32::consts::TAU).rem_euclid(1.0); self.set(x, y, if a <= p && p > 0.0 { b } else { back }); } } }
    /// Copy a picture of another size into this one.
    pub fn fit(&mut self, o: &Buf) { let k = o.n as f32 / self.n as f32; for y in 0..self.n { for x in 0..self.n { let (a, b) = (((x as f32 + 0.5) * k) as usize, ((y as f32 + 0.5) * k) as usize); self.set(x as i32, y as i32, o.v[b.min(o.n - 1) * o.n + a.min(o.n - 1)]); } } }
    /// A picture turned into light: how bright it is where it isn't see-through.
    pub fn picture(&mut self, p: &Pixels, dark: bool) {
        let n = self.n; let (w, h) = (p.w as usize, p.h as usize); if w == 0 || h == 0 { return; } let mut l = vec![0f32; n * n]; let mut al = vec![0f32; n * n]; let side = n as f32 * 0.74; let o = (n as f32 - side) / 2.0;
        for y in 0..n { for x in 0..n { let (u, v) = ((x as f32 - o) / side, (y as f32 - o) / side); if !(-0.02..1.0).contains(&u) || !(-0.02..1.0).contains(&v) { continue; } let (x0, x1) = ((u.max(0.0) * w as f32) as usize, (((u + 1.0 / side) * w as f32).ceil() as usize).min(w)); let (y0, y1) = ((v.max(0.0) * h as f32) as usize, (((v + 1.0 / side) * h as f32).ceil() as usize).min(h)); let (mut s, mut a, mut c) = (0f32, 0f32, 0f32); for yy in y0..y1 { for xx in x0..x1 { let i = (yy * w + xx) * 4; let q = &p.d[i..i + 4]; s += 0.0722 * q[0] as f32 + 0.7152 * q[1] as f32 + 0.2126 * q[2] as f32; a += q[3] as f32; c += 255.0; } } if c > 0.0 { l[y * n + x] = s / c; al[y * n + x] = a / c; } } }
        // stretch what is there over the whole range, so a dark logo doesn't vanish
        let seen: Vec<f32> = l.iter().zip(&al).filter(|x| *x.1 > 0.5).map(|x| x.0 / x.1).collect(); let (lo, hi) = (seen.iter().cloned().fold(1.0, f32::min), seen.iter().cloned().fold(0.0, f32::max)); let flat = hi - lo < 0.12;
        for i in 0..n * n { if al[i] < 0.08 { continue; } let k = if flat { 1.0 } else { let k = (l[i] / al[i] - lo) / (hi - lo); if dark { k } else { 1.0 - k } }; self.set((i % n) as i32, (i / n) as i32, (0.12 + 0.88 * k) * al[i]); }
    }
}

/// The large face: five dots wide, nine rows with room for tails. My own drawing.
const FONT: &[(char, [u8; 9])] = &[
    (' ', [0, 0, 0, 0, 0, 0, 0, 0, 0]), ('!', [4, 4, 4, 4, 4, 0, 4, 0, 0]), ('"', [10, 10, 0, 0, 0, 0, 0, 0, 0]), ('#', [10, 10, 31, 10, 31, 10, 10, 0, 0]),
    ('$', [4, 15, 20, 14, 5, 30, 4, 0, 0]), ('%', [25, 25, 2, 4, 8, 19, 19, 0, 0]), ('&', [12, 18, 20, 8, 21, 18, 13, 0, 0]), ('\'', [4, 4, 0, 0, 0, 0, 0, 0, 0]),
    ('(', [2, 4, 8, 8, 8, 4, 2, 0, 0]), (')', [8, 4, 2, 2, 2, 4, 8, 0, 0]), ('*', [0, 4, 21, 14, 21, 4, 0, 0, 0]), ('+', [0, 4, 4, 31, 4, 4, 0, 0, 0]),
    (',', [0, 0, 0, 0, 0, 4, 8, 0, 0]), ('-', [0, 0, 0, 14, 0, 0, 0, 0, 0]), ('.', [0, 0, 0, 0, 0, 4, 14, 4, 0]), ('/', [1, 2, 2, 4, 8, 8, 16, 0, 0]),
    ('0', [14, 17, 19, 21, 25, 17, 14, 0, 0]), ('1', [4, 12, 4, 4, 4, 4, 14, 0, 0]), ('2', [14, 17, 1, 2, 4, 8, 31, 0, 0]), ('3', [31, 2, 4, 2, 1, 17, 14, 0, 0]),
    ('4', [2, 6, 10, 18, 31, 2, 2, 0, 0]), ('5', [31, 16, 30, 1, 1, 17, 14, 0, 0]), ('6', [6, 8, 16, 30, 17, 17, 14, 0, 0]), ('7', [31, 1, 2, 4, 8, 8, 8, 0, 0]),
    ('8', [14, 17, 17, 14, 17, 17, 14, 0, 0]), ('9', [14, 17, 17, 15, 1, 2, 12, 0, 0]), (':', [0, 0, 4, 0, 4, 0, 0, 0, 0]), (';', [0, 4, 0, 0, 0, 4, 8, 0, 0]),
    ('<', [2, 4, 8, 16, 8, 4, 2, 0, 0]), ('=', [0, 0, 31, 0, 31, 0, 0, 0, 0]), ('>', [8, 4, 2, 1, 2, 4, 8, 0, 0]), ('?', [14, 17, 1, 2, 4, 0, 4, 0, 0]),
    ('@', [14, 17, 23, 21, 23, 16, 15, 0, 0]), ('A', [14, 17, 17, 31, 17, 17, 17, 0, 0]), ('B', [30, 17, 17, 30, 17, 17, 30, 0, 0]), ('C', [14, 17, 16, 16, 16, 17, 14, 0, 0]),
    ('D', [30, 17, 17, 17, 17, 17, 30, 0, 0]), ('E', [31, 16, 16, 30, 16, 16, 31, 0, 0]), ('F', [31, 16, 16, 30, 16, 16, 16, 0, 0]), ('G', [14, 17, 16, 23, 17, 17, 15, 0, 0]),
    ('H', [17, 17, 17, 31, 17, 17, 17, 0, 0]), ('I', [14, 4, 4, 4, 4, 4, 14, 0, 0]), ('J', [7, 2, 2, 2, 2, 18, 12, 0, 0]), ('K', [17, 18, 20, 24, 20, 18, 17, 0, 0]),
    ('L', [16, 16, 16, 16, 16, 16, 31, 0, 0]), ('M', [17, 27, 21, 21, 17, 17, 17, 0, 0]), ('N', [17, 17, 25, 21, 19, 17, 17, 0, 0]), ('O', [14, 17, 17, 17, 17, 17, 14, 0, 0]),
    ('P', [30, 17, 17, 30, 16, 16, 16, 0, 0]), ('Q', [14, 17, 17, 17, 21, 18, 13, 0, 0]), ('R', [30, 17, 17, 30, 20, 18, 17, 0, 0]), ('S', [15, 16, 16, 14, 1, 1, 30, 0, 0]),
    ('T', [31, 4, 4, 4, 4, 4, 4, 0, 0]), ('U', [17, 17, 17, 17, 17, 17, 14, 0, 0]), ('V', [17, 17, 17, 17, 17, 10, 4, 0, 0]), ('W', [17, 17, 17, 21, 21, 21, 10, 0, 0]),
    ('X', [17, 17, 10, 4, 10, 17, 17, 0, 0]), ('Y', [17, 17, 10, 4, 4, 4, 4, 0, 0]), ('Z', [31, 1, 2, 4, 8, 16, 31, 0, 0]), ('[', [14, 8, 8, 8, 8, 8, 14, 0, 0]),
    ('\\', [16, 8, 8, 4, 2, 2, 1, 0, 0]), (']', [14, 2, 2, 2, 2, 2, 14, 0, 0]), ('^', [4, 10, 17, 0, 0, 0, 0, 0, 0]), ('_', [0, 0, 0, 0, 0, 0, 31, 0, 0]),
    ('`', [8, 4, 0, 0, 0, 0, 0, 0, 0]), ('a', [0, 0, 14, 1, 15, 17, 15, 0, 0]), ('b', [16, 16, 22, 25, 17, 17, 30, 0, 0]), ('c', [0, 0, 14, 16, 16, 17, 14, 0, 0]),
    ('d', [1, 1, 13, 19, 17, 17, 15, 0, 0]), ('e', [0, 0, 14, 17, 31, 16, 14, 0, 0]), ('f', [6, 9, 8, 28, 8, 8, 8, 0, 0]), ('g', [0, 0, 15, 17, 17, 15, 1, 17, 14]),
    ('h', [16, 16, 22, 25, 17, 17, 17, 0, 0]), ('i', [4, 0, 12, 4, 4, 4, 14, 0, 0]), ('j', [2, 0, 6, 2, 2, 2, 2, 18, 12]), ('k', [16, 16, 18, 20, 24, 20, 18, 0, 0]),
    ('l', [12, 4, 4, 4, 4, 4, 14, 0, 0]), ('m', [0, 0, 26, 21, 21, 17, 17, 0, 0]), ('n', [0, 0, 22, 25, 17, 17, 17, 0, 0]), ('o', [0, 0, 14, 17, 17, 17, 14, 0, 0]),
    ('p', [0, 0, 30, 17, 17, 30, 16, 16, 16]), ('q', [0, 0, 13, 19, 17, 15, 1, 1, 1]), ('r', [0, 0, 22, 25, 16, 16, 16, 0, 0]), ('s', [0, 0, 14, 16, 14, 1, 30, 0, 0]),
    ('t', [8, 8, 28, 8, 8, 9, 6, 0, 0]), ('u', [0, 0, 17, 17, 17, 19, 13, 0, 0]), ('v', [0, 0, 17, 17, 17, 10, 4, 0, 0]), ('w', [0, 0, 17, 17, 21, 21, 10, 0, 0]),
    ('x', [0, 0, 17, 10, 4, 10, 17, 0, 0]), ('y', [0, 0, 17, 17, 17, 15, 1, 17, 14]), ('z', [0, 0, 31, 2, 4, 8, 31, 0, 0]), ('{', [6, 4, 4, 8, 4, 4, 6, 0, 0]),
    ('|', [4, 4, 4, 4, 4, 4, 4, 0, 0]), ('}', [12, 4, 4, 2, 4, 4, 12, 0, 0]), ('~', [0, 0, 8, 21, 2, 0, 0, 0, 0]), ('£', [6, 9, 8, 28, 8, 8, 31, 0, 0]),
    ('°', [4, 10, 4, 0, 0, 0, 0, 0, 0]), ('·', [0, 0, 0, 4, 0, 0, 0, 0, 0]), ('×', [0, 0, 17, 10, 4, 10, 17, 0, 0]), ('–', [0, 0, 0, 31, 0, 0, 0, 0, 0]),
    ('—', [0, 0, 0, 31, 0, 0, 0, 0, 0]), ('‘', [4, 4, 2, 0, 0, 0, 0, 0, 0]), ('’', [4, 4, 8, 0, 0, 0, 0, 0, 0]), ('“', [10, 10, 20, 0, 0, 0, 0, 0, 0]),
    ('”', [10, 10, 20, 0, 0, 0, 0, 0, 0]), ('•', [0, 0, 0, 4, 0, 0, 0, 0, 0]), ('…', [0, 0, 0, 0, 0, 0, 21, 0, 0]), ('€', [6, 9, 28, 8, 28, 9, 6, 0, 0]),
];

fn glyph(c: char) -> Option<(&'static [u8; 9], usize, usize)> {
    static X: OnceLock<HashMap<char, (&'static [u8; 9], usize, usize)>> = OnceLock::new();
    let m = X.get_or_init(|| FONT.iter().map(|(c, g)| { let all = g.iter().fold(0u8, |a, b| a | b); let (a, e) = if c.is_ascii_digit() { (0, 5) } else if all == 0 { (0, 2) } else { (all.leading_zeros() as usize - 3, 5 - all.trailing_zeros() as usize) }; (*c, (g, a, e)) }).collect());
    m.get(&c).or_else(|| m.get(&plain(c)?)).copied()
}
/// The letter under an accent.
fn plain(c: char) -> Option<char> { const L: &[(&str, char)] = &[("àáâãäåāăą", 'a'), ("çćč", 'c'), ("ďđ", 'd'), ("èéêëēęě", 'e'), ("ğ", 'g'), ("ìíîïīı", 'i'), ("ł", 'l'), ("ñńň", 'n'), ("òóôõöøōő", 'o'), ("ŕř", 'r'), ("śšşș", 's'), ("ťțţ", 't'), ("ùúûüūůű", 'u'), ("ýÿ", 'y'), ("źżž", 'z'), ("ÀÁÂÃÄÅĀĂĄ", 'A'), ("ÇĆČ", 'C'), ("ĎĐ", 'D'), ("ÈÉÊËĒĘĚ", 'E'), ("ÌÍÎÏĪİ", 'I'), ("Ł", 'L'), ("ÑŃŇ", 'N'), ("ÒÓÔÕÖØŌŐ", 'O'), ("Ř", 'R'), ("ŚŠŞȘ", 'S'), ("ŤȚŢ", 'T'), ("ÙÚÛÜŪŮŰ", 'U'), ("Ý", 'Y'), ("ŹŻŽ", 'Z')]; L.iter().find(|x| x.0.contains(c)).map(|x| x.1) }
pub fn can(s: &str) -> bool { s.chars().all(|c| glyph(c).is_some()) }
/// How many dots wide a line of text is.
pub fn width(s: &str) -> usize { s.chars().filter_map(glyph).map(|g| g.2 - g.1 + 1).sum::<usize>().saturating_sub(1) }
/// How many dots come before the character with this number.
pub fn before(s: &str, n: usize) -> usize { s.chars().take(n).filter_map(glyph).map(|g| g.2 - g.1 + 1).sum() }
fn tiny(c: char) -> [u8; 5] { match c.to_ascii_uppercase() {
    '0' => [7, 5, 5, 5, 7], '1' => [2, 6, 2, 2, 7], '2' => [7, 1, 7, 4, 7], '3' => [7, 1, 7, 1, 7], '4' => [5, 5, 7, 1, 1], '5' => [7, 4, 7, 1, 7], '6' => [7, 4, 7, 5, 7], '7' => [7, 1, 1, 1, 1], '8' => [7, 5, 7, 5, 7], '9' => [7, 5, 7, 1, 7],
    'A' => [2, 5, 7, 5, 5], 'B' => [6, 5, 6, 5, 6], 'C' => [3, 4, 4, 4, 3], 'D' => [6, 5, 5, 5, 6], 'E' => [7, 4, 6, 4, 7], 'F' => [7, 4, 6, 4, 4], 'G' => [3, 4, 5, 5, 3], 'H' => [5, 5, 7, 5, 5], 'I' => [7, 2, 2, 2, 7], 'J' => [1, 1, 1, 5, 2], 'K' => [5, 5, 6, 5, 5], 'L' => [4, 4, 4, 4, 7], 'M' => [5, 7, 7, 5, 5], 'N' => [6, 5, 5, 5, 5], 'O' => [2, 5, 5, 5, 2], 'P' => [6, 5, 6, 4, 4], 'Q' => [2, 5, 5, 6, 3], 'R' => [6, 5, 6, 5, 5], 'S' => [3, 4, 2, 1, 6], 'T' => [7, 2, 2, 2, 2], 'U' => [5, 5, 5, 5, 7], 'V' => [5, 5, 5, 5, 2], 'W' => [5, 5, 7, 7, 5], 'X' => [5, 5, 2, 5, 5], 'Y' => [5, 5, 2, 2, 2], 'Z' => [7, 1, 2, 4, 7],
    '.' => [0, 0, 0, 0, 2], '%' => [5, 1, 2, 4, 5], '-' => [0, 0, 7, 0, 0], '\u{b0}' => [2, 5, 2, 0, 0], ':' => [0, 2, 0, 2, 0], _ => [0; 5],
} }

/// Signs, seven dots high at most. The interface has no other icons.
pub fn sign(k: &str) -> &'static [&'static str] { match k {
    "close" => &["#...#", ".#.#.", "..#..", ".#.#.", "#...#"],
    "minus" => &["#####"],
    "zoom" => &["#####", "#...#", "#...#", "#...#", "#####"],
    "unzoom" => &["..####", "..#..#", "####.#", "#..###", "#..#..", "####.."],
    "plus" => &["..#..", "..#..", "#####", "..#..", "..#.."],
    "back" => &["...#", "..#.", ".#..", "#...", ".#..", "..#.", "...#"],
    "fwd" => &["#...", ".#..", "..#.", "...#", "..#.", ".#..", "#..."],
    "up" => &["...#...", "..#.#..", ".#...#.", "#.....#"],
    "down" => &["#.....#", ".#...#.", "..#.#..", "...#..."],
    "reload" => &["..###.#", ".#...##", "#...###", "#......", "#.....#", ".#...#.", "..###.."],
    "home" => &["...#...", "..#.#..", ".#...#.", "#.....#", "#.....#", "#..#..#", "####.##"],
    "download" => &["...#...", "...#...", ".#.#.#.", "..###..", "...#...", ".......", "#######"],
    "book" => &["#####..", "#...#..", "#...#..", "#...#..", "#.#.#..", "##.##..", "#...#.."],
    "bookmark" => &[".#####.", ".#...#.", ".#...#.", ".#...#.", ".#.#.#.", ".##.##.", ".#...#."],
    "clock" => &["..###..", ".#.#.#.", "#..#..#", "#..##.#", "#.....#", ".#...#.", "..###.."],
    "puzzle" => &["..##...", "..##.##", "#######", "#.....#", "#.....#", "#.....#", "#######"],
    "gear" => &["...#...", ".#####.", ".#...#.", "##...##", ".#...#.", ".#####.", "...#..."],
    "search" => &[".###...", "#...#..", "#...#..", "#...#..", ".####..", ".....#.", "......#"],
    "dots" => &["#.#.#"],
    "check" => &["......#", ".....#.", "....#..", "#..#...", ".##...."],
    "warn" => &["...#...", "...#...", "...#...", "...#...", ".......", "...#..."],
    "info" => &["...#...", ".......", "...#...", "...#...", "...#...", "...#..."],
    "copy" => &["#####..", "#...#..", "#.#####", "#.#...#", "###...#", "..#...#", "..#####"],
    "play" => &["##.....", "####...", "######.", "#######", "######.", "####...", "##....."],
    "pause" => &["##.##", "##.##", "##.##", "##.##", "##.##", "##.##", "##.##"],
    "volume" => &["...#...", "..##..#", "####.#.", "####.#.", "####.#.", "..##..#", "...#..."],
    "mute" => &["...#...", "..##...", "####.#.", "####...", "####.#.", "..##...", "...#..."],
    "timer" => &["..###..", "...#...", ".#####.", "#..#..#", "#..##.#", "#.....#", ".#####."],
    "trash" => &["..###..", "#######", ".#...#.", ".#.#.#.", ".#.#.#.", ".#.#.#.", ".#####."],
    "camera" => &["..###..", "#######", "#.....#", "#..#..#", "#.....#", "#######"],
    "globe" => &["..###..", ".#.#.#.", "#..#..#", "#######", "#..#..#", ".#.#.#.", "..###.."],
    "lock" => &["..###..", ".#...#.", ".#...#.", "#######", "#######", "###.###", "#######"],
    "mask" => &[".......", "#######", "#######", "#..#..#", "#..#..#", ".##.##.", "......."],
    "leaf" => &["....###", "..##..#", ".#..#.#", ".#.#..#", ".##..#.", ".####..", "#......"],
    "star" => &["...#...", "...#...", "#######", ".#####.", "..###..", ".##.##.", ".#...#."],
    "pin" => &["..###..", ".#...#.", "#..#..#", "#..#..#", ".#...#.", "..#.#..", "...#..."],
    "prompt" => &["#......", ".#.....", "..#....", ".#.....", "#..####"],
    "bar" => &["#######", "#.....#", "#.#.#.#", "#.....#", "#######"],
    "folder" => &["###....", "#..####", "#.....#", "#.....#", "#.....#", "#######"],
    "sparkle" => &["...#...", "...#...", "..###..", "#######", "..###..", "...#...", "...#..."],
    "bell" => &["...#...", "..###..", ".#...#.", ".#...#.", ".#...#.", "#######", "...#..."],
    "mic" => &["..###..", "..#.#..", "..#.#..", "#.###.#", ".#...#.", "..###..", "...#..."],
    "video" => &["#####..", "#...#.#", "#...###", "#...###", "#...#.#", "#####.."],
    "text" => &["#######", "...#...", "...#...", "...#...", "...#...", "...#...", "...#..."],
    "sun" => &["...#...", ".#...#.", "..###..", "#.###.#", "..###..", ".#...#.", "...#..."],
    "moon" => &["..###..", ".##....", "##.....", "##.....", "##....#", ".##..##", "..####."],
    "apps" => &["#.#.#.#", ".......", "#.#.#.#", ".......", "#.#.#.#", ".......", "#.#.#.#"],
    "window" => &["#######", "#######", "#.....#", "#.....#", "#.....#", "#######"],
    "split" => &["###.###", "#.#.#.#", "#.#.#.#", "#.#.#.#", "#.#.#.#", "###.###"],
    "eye" => &["..###..", ".#...#.", "#..#..#", ".#...#.", "..###.."],
    "print" => &["..###..", "..#.#..", "#######", "#.....#", "#.###.#", "..#.#..", "..###.."],
    "scissors" => &["#.....#", ".#...#.", "..#.#..", "...#...", "..#.#..", "##...##", "##...##"],
    "share" => &["....###", ".....##", "....#.#", "#..#...", "#.#..#.", "#....#.", "######."],
    "screenshot" => &["##...##", "#.....#", ".......", "...#...", ".......", "#.....#", "##...##"],
    "heart" => &[".##.##.", "#######", "#######", "#######", ".#####.", "..###..", "...#..."],
    "list" => &["#.#####", ".......", "#.#####", ".......", "#.#####"],
    "corner" => &["####...", "....#..", ".....#.", "......#", "......#", "......#"],
    "spine" => &["#####.#", "#...#.#", "#...#..", "#...#.#", "#...#.#", "#####.."],
    "round" => &["..###..", ".#...#.", "#..#..#", "#.###.#", "#..#..#", ".#...#.", "..###.."],
    "keys" => &["#######", "#.#.#.#", "#######", "#.....#", "#.###.#", "#######"],
    "note" => &["..#####", "..#...#", "..#...#", "..#...#", "###.###", "###.###"],
    "power" => &["...#...", ".#.#.#.", "#..#..#", "#..#..#", "#.....#", ".#...#.", "..###.."],
    _ => &["..###..", ".#...#.", "#.....#", "#..#..#", "#.....#", ".#...#.", "..###.."],
} }
/// Whether there is a sign of that name.
pub fn is_sign(k: &str) -> bool { !k.is_empty() && sign(alias(k)) != sign("?") }
/// Names the shared part of the browser uses for the same signs.
pub fn alias(k: &str) -> &str { match k { "chevronleft" => "back", "chevronright" => "fwd", "refresh" => "reload", "clockback" => "clock", "edit" => "text", "paint" => "sparkle", "pushpin" => "pin", "eyeoff" | "minus" if k == "eyeoff" => "eye", "external" => "window", "shield" => "lock", "image" => "camera", "terminal" => "prompt", "reader" => "text", "drop" => "moon", "code" => "text", "up_" | "chevronup" => "up", "forward" => "fwd", "max" => "zoom", "files" => "folder", "pulse" => "bar", "spaces" => "dots", "chevrondown" => "down", x => x } }

/// Weather for the round display.
pub fn sky(kind: u8, day: bool) -> &'static [&'static str] { match (kind, day) {
    (0, true) => &[".....#.....", ".#...#...#.", "..#.....#..", "....###....", "...#####...", "##.#####.##", "...#####...", "....###....", "..#.....#..", ".#...#...#.", ".....#....."],
    (0, false) => &["....###..", "..####...", ".####....", ".###.....", "####.....", "####.....", "####....#", ".####..##", ".########", "..######.", "....###.."],
(1, _) => &["......#....", "..#...#...#", "...#.....#.", ".....###...", "....#####.#", "..##.####..", ".####.###..", "########...", "#########..", ".########.."],
    (3, _) => &["..#######..", "...........", "###########", "...........", ".#########.", "...........", "###########", "...........", "..#######.."],
    (4, _) => &["....###....", "..######...", ".#########.", "###########", "###########", ".#########."], (5, _) => &["....###....", "..######...", ".#########.", "###########", "###########", ".#########."],
    (6, _) => &["....###....", "..######...", ".#########.", "###########", "###########", ".####.####.", "....##.....", "...####....", ".....##....", "....##.....", "....#......"],
    _ => &["....###....", "..#####....", ".########..", ".##########", "###########", "###########", ".#########."],
} }

impl G {
    /// One dot of the matrix, round or square.
    #[inline] pub fn px_dot(&self, x: f32, y: f32, d: f32, c: C) { if self.square { self.rect(r(x - d / 2.0, y - d / 2.0, d, d), c) } else { self.dot(x, y, d / 2.0, c) } }
    /// A sign, centred. `p` is how far apart its dots are.
    pub fn sign(&self, k: &str, cx: f32, cy: f32, p: f32, c: C) { let a = sign(alias(k)); let kk = self.k; let p = (p * kk).round().max(1.0) / kk; let (w, h) = (a.iter().map(|x| x.len()).max().unwrap_or(1) as f32 * p, a.len() as f32 * p); let (x0, y0) = (self.snap(cx - w / 2.0), self.snap(cy - h / 2.0)); let d = if p * kk < 2.5 { p } else { p * self.fill.max(0.6) }; for (j, row) in a.iter().enumerate() { for (i, ch) in row.bytes().enumerate() { if ch == b'#' { self.px_dot(x0 + i as f32 * p + p / 2.0, y0 + j as f32 * p + p / 2.0, d, c); } } } }
    pub fn icon(&self, name: &str, cx: f32, cy: f32, size: f32, _w: f32, c: C) { self.sign(name, cx, cy, size / 7.4, c) }
    pub fn icon_fill(&self, name: &str, cx: f32, cy: f32, size: f32, c: C) { self.sign(name, cx, cy, size / 7.4, c) }
}
impl Ui {
    /// Words in dots. `y` is the top. Gives back how wide they came out.
    pub fn dots(&mut self, s: &str, x: f32, y: f32, p: f32, c: C) -> f32 { self.dots_(s, x, y, p, c, 1.0) }
    /// The same while it is appearing: `t` goes from 0 to 1 and the dots light up one by one.
    pub fn dots_(&mut self, s: &str, x: f32, y: f32, p: f32, c: C, t: f32) -> f32 {
        let (x, y) = (self.g.snap(x), self.g.snap(y)); let d = p * self.g.fill; let mut cx = 0usize;
        for ch in s.chars() { let Some((g, a, e)) = glyph(ch) else { continue }; for (j, row) in g.iter().enumerate() { for i in a..e { if row >> (4 - i) & 1 == 1 { let k = if t >= 1.0 { 1.0 } else { let h = ((cx + i) * 7 + j * 13) % 17; ((t * 1.7 - h as f32 / 17.0 * 0.7) * 1.4).clamp(0.0, 1.0) }; if k > 0.0 { self.g.px_dot(x + (cx + i - a) as f32 * p + p / 2.0, y + j as f32 * p + p / 2.0, d, if k < 1.0 { c.mul(k) } else { c }); } } } } cx += e - a + 1; }
        cx.saturating_sub(1) as f32 * p
    }
    /// Dot words centred in a width, with a pitch that makes them fit.
    pub fn dots_fit(&mut self, s: &str, q: R, max: f32, align: f32, c: C) -> R { let w = width(s).max(1) as f32; let k = self.g.k; let p = ((q.w / w).min(q.h / 7.0).min(max) * k).floor().max(1.0) / k; let o = r(q.x + (q.w - w * p) * align, q.y + (q.h - 7.0 * p) / 2.0, w * p, 7.0 * p); self.dots(s, o.x, o.y, p, c); o }
    /// The round display. `back` is how much the dots that are off can be seen.
    pub fn matrix(&mut self, b: &Buf, cx: f32, cy: f32, size: f32, c: C, back: f32) {
        let n = b.n as f32; let k = self.g.k; let p = ((size / n) * k * 2.0).floor().max(2.0) / 2.0 / k; let o = (self.g.snap(cx - n * p / 2.0), self.g.snap(cy - n * p / 2.0)); let d = p * self.g.fill; let back = if back == 0.0 { 0.0 } else { (self.s.n("dotOff") / 100.0 * back / 0.10).min(1.0) };
        for y in 0..b.n { for x in 0..b.n { if !Buf::on(b.n, x as i32, y as i32) { continue; } let v = b.v[y * b.n + x]; let a = back + (1.0 - back) * v; if a > 0.01 { self.g.px_dot(o.0 + x as f32 * p + p / 2.0, o.1 + y as f32 * p + p / 2.0, d * (0.78 + 0.22 * v), c.mul(a)); } } }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn letters_are_there_and_measure_right() { assert!(can("The quick brown fox, 0123456789 (100%) é Ü ñ €")); assert!(!can("日本")); assert_eq!(width("1"), 5); assert_eq!(width("ii"), before("ii", 1) + width("i")); assert_eq!(before("abc", 3), width("abc") + 1); }
    #[test] fn signs_have_even_rows() { for k in ["close", "home", "download", "clock", "puzzle", "gear", "search", "check", "play", "mic", "video", "lock", "moon", "folder", "bell"] { let a = sign(k); assert!(a.iter().all(|r| r.len() == a[0].len()), "{k}"); assert!(a.len() <= 7 && a[0].len() <= 7, "{k}"); } for i in 0..8 { for d in [true, false] { let a = sky(i, d); assert!(a.iter().all(|r| r.len() == a[0].len()), "{i}"); } } }
    #[test] fn the_display_is_a_disc() { assert_eq!((0..25).flat_map(|y| (0..25).map(move |x| (x, y))).filter(|p| Buf::on(25, p.0, p.1)).count(), 489); assert_eq!((0..13).flat_map(|y| (0..13).map(move |x| (x, y))).filter(|p| Buf::on(13, p.0, p.1)).count(), 137); let mut b = Buf::new(25); b.ring(0.5, 1.0, 0.0); assert!(b.v[12 * 25 + 24] > 0.9 && b.v[12 * 25] < 0.1); }
}

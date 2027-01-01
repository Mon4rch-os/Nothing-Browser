//! Movement: every moving value is a spring with a name. Nothing runs while all of them are at rest.
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
pub fn id(h: impl Hash) -> u64 { let mut s = DefaultHasher::new(); h.hash(&mut s); s.finish() }

#[derive(Clone, Copy)]
struct Sp { x: f32, v: f32, to: f32, seen: u64, w: f32, z: f32 }
/// How springs behave: speed (radians a second) and damping (1 = no bounce).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Feel { pub w: f32, pub z: f32, pub on: bool }
pub struct Springs { m: HashMap<u64, Sp>, pub feel: Feel, frame: u64, pub moving: bool }
impl Default for Springs { fn default() -> Self { Springs { m: HashMap::new(), feel: Feel { w: 22.0, z: 1.0, on: true }, frame: 0, moving: false } } }
impl Springs {
    /// Where this value is on its way to `to`. A new one starts at `from`.
    pub fn go(&mut self, id: u64, to: f32, from: f32, quick: f32) -> f32 {
        let f = self.feel; let fr = self.frame;
        if !f.on || quick <= 0.0 { self.m.insert(id, Sp { x: to, v: 0.0, to, seen: fr, w: f.w, z: f.z }); return to; }
        let s = self.m.entry(id).or_insert(Sp { x: from, v: 0.0, to, seen: fr, w: f.w, z: f.z });
        s.seen = fr; s.to = to; s.w = f.w * quick; s.z = f.z;
        if (s.x - to).abs() > 1e-4 || s.v.abs() > 1e-3 { self.moving = true; }
        s.x
    }
    pub fn now(&self, id: u64) -> Option<f32> { self.m.get(&id).map(|s| s.x) }
    pub fn set(&mut self, id: u64, x: f32) { let f = self.feel; let fr = self.frame; self.m.insert(id, Sp { x, v: 0.0, to: x, seen: fr, w: f.w, z: f.z }); }
    pub fn forget(&mut self, id: u64) { self.m.remove(&id); }
    /// Move everything on by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        self.moving = false; let dt = dt.clamp(0.0, 0.05); let n = (dt / 0.004).ceil().max(1.0) as usize; let h = dt / n as f32;
        for s in self.m.values_mut() {
            if s.x == s.to && s.v == 0.0 { continue; }
            for _ in 0..n { let a = -s.w * s.w * (s.x - s.to) - 2.0 * s.z * s.w * s.v; s.v += a * h; s.x += s.v * h; }
            let far = (s.to.abs() * 1e-4).max(0.002);
            if (s.x - s.to).abs() < far && s.v.abs() < far * 20.0 { s.x = s.to; s.v = 0.0; } else { self.moving = true; }
        }
    }
    /// Values that weren't asked for in a while belong to things that are gone.
    pub fn painted(&mut self) { self.frame += 1; let f = self.frame; if self.m.len() > 600 || f % 600 == 0 { self.m.retain(|_, s| s.seen + 240 > f); } }
}

//! Port exacto de `js/lib/rng.js` (xmur3 + mulberry32).
//! Todas las operaciones son de 32 bits con envoltura, idénticas a
//! `Math.imul`, `<<`, `>>>` y `|0` de JavaScript.

/// xmur3: deriva un estado de 32 bits de la cadena. Equivalente al JS:
/// usa unidades UTF-16 (como `charCodeAt`) y la longitud UTF-16 (como `String.length`).
pub fn xmur3(s: &str) -> impl FnMut() -> u32 {
    let mut h: u32 = 177_903_3703u32 ^ (s.encode_utf16().count() as u32);
    for unit in s.encode_utf16() {
        h = (h ^ (unit as u32)).wrapping_mul(3_432_918_353);
        h = (h << 13) | (h >> 19);
    }
    move || {
        h = (h ^ (h >> 16)).wrapping_mul(2_246_822_507);
        h = (h ^ (h >> 13)).wrapping_mul(3_266_489_909);
        h ^= h >> 16;
        h
    }
}

/// mulberry32: PRNG uniforme en [0,1). Idéntico al JS bit a bit.
pub fn mulberry32(mut a: u32) -> impl FnMut() -> f64 {
    move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
}

/// Generador reproducible por semilla.
pub struct Rng {
    inner: Box<dyn FnMut() -> f64>,
}

impl Rng {
    pub fn from_seed(seed: &str) -> Self {
        let mut seeder = xmur3(seed);
        let s = seeder();
        Rng { inner: Box::new(mulberry32(s)) }
    }
    pub fn next(&mut self) -> f64 {
        (self.inner)()
    }
    /// `pick(arr, rng)` del JS local de template: una sola tirada.
    pub fn pick<'a, T>(&mut self, arr: &'a [T]) -> &'a T {
        let i = (self.next() * arr.len() as f64) as usize;
        &arr[i.min(arr.len() - 1)]
    }
}

pub fn rng_from(seed: &str) -> Rng {
    Rng::from_seed(seed)
}

/// d100 determinista: `1 + floor(rng(seed) * 100)`.
pub fn d100(seed: &str) -> u32 {
    1 + (rng_from(seed).next() * 100.0).floor() as u32
}

/// `pick(arr, seedStr)` del JS de biblioteca: generador nuevo por llamada.
pub fn pick<'a, T>(arr: &'a [T], seed: &str) -> &'a T {
    let mut r = rng_from(seed);
    let i = (r.next() * arr.len() as f64) as usize;
    &arr[i.min(arr.len() - 1)]
}

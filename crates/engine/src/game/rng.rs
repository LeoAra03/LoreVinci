#[derive(Clone, Debug)]
pub struct Rng {
    s: u32,
}

pub fn hash(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in s.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

pub fn xmur3(s: &str) -> u32 {
    let mut h: u32 = 1_779_033_703;
    for b in s.bytes() {
        h = h.wrapping_mul(0x85eb_ca6b) ^ b as u32;
        h ^= h >> 13;
    }
    h
}

pub fn token(seed: u32) -> String {
    format!("{seed:08x}")
}

impl Rng {
    pub fn from_str(s: &str) -> Self {
        Self { s: xmur3(s) }
    }

    pub fn next_u32(&mut self) -> u32 {
        self.s = self.s.wrapping_add(0x6D2B_79F5);
        let mut t = self.s;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        t ^ (t >> 14)
    }

    pub fn f64(&mut self) -> f64 {
        self.next_u32() as f64 / 4_294_967_296.0
    }

    pub fn range(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            (self.f64() * n as f64) as u32
        }
    }

    pub fn chance(&mut self, p: f64) -> bool {
        self.f64() < p
    }

    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.range(xs.len() as u32) as usize]
    }

    pub fn d100(&mut self) -> u8 {
        (self.range(100) + 1) as u8
    }

    pub fn shuffle<T>(&mut self, xs: &mut [T]) {
        for i in (1..xs.len()).rev() {
            let j = self.range(i as u32 + 1) as usize;
            xs.swap(i, j);
        }
    }

    pub fn fork(&mut self, salt: &str) -> Rng {
        Rng::from_str(&format!("{}:{salt}", self.next_u32()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn determinista() {
        let a: Vec<u8> = {
            let mut r = Rng::from_str("carpa");
            (0..40).map(|_| r.d100()).collect()
        };
        let b: Vec<u8> = {
            let mut r = Rng::from_str("carpa");
            (0..40).map(|_| r.d100()).collect()
        };
        assert_eq!(a, b);
        assert!(a.iter().all(|v| (1..=100).contains(v)));
    }

    #[test]
    fn semillas_distintas_difieren() {
        let mut a = Rng::from_str("uno");
        let mut b = Rng::from_str("dos");
        assert_ne!(a.next_u32(), b.next_u32());
    }
}

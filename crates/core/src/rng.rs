use serde::Serialize;

/// SplitMix64: mały, szybki i identyczny na każdej platformie.
#[derive(Clone, Debug, Serialize)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(u64::from(seed) ^ 0x9e37_79b9_7f4a_7c15)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Rzut kością `1..=sides`.
    pub fn die(&mut self, sides: i32) -> i32 {
        (((self.next() >> 32) * sides as u64) >> 32) as i32 + 1
    }

    pub fn dice(&mut self, count: i32, sides: i32) -> i32 {
        (0..count).map(|_| self.die(sides)).sum()
    }
}

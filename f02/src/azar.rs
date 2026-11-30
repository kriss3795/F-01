//! Azar propio (SplitMix64). Solo enteros: el mismo resultado en cualquier máquina.
#[derive(Clone)]
pub struct Azar(pub u64);

impl Azar {
    pub fn nuevo(semilla: u64) -> Self {
        Azar(semilla ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// entero en [0, n)
    pub fn hasta(&mut self, n: u32) -> u32 {
        ((self.u64() >> 32) * n as u64 >> 32) as u32
    }
    /// entero en [a, b]
    pub fn entre(&mut self, a: i32, b: i32) -> i32 {
        a + self.hasta((b - a + 1) as u32) as i32
    }
    /// campana aproximada en [-amp, amp]
    pub fn campana(&mut self, amp: i32) -> i32 {
        (self.entre(-amp, amp) + self.entre(-amp, amp) + self.entre(-amp, amp)) / 3
    }
    /// verdadero con probabilidad num/den
    pub fn prob(&mut self, num: u32, den: u32) -> bool {
        self.hasta(den) < num
    }
}

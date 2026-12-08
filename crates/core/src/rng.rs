//! Portable, version-stable randomness.
//!
//! Boards must come out the same for a given seed on every platform and after
//! every dependency upgrade, or replays and shared seeds break. So this module
//! pins the generator algorithm (`ChaCha8`), expands the `u64` seed itself, and
//! implements bounded sampling and shuffling on the raw `u64` output instead
//! of relying on `rand`'s helpers, whose output may change between versions.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};

/// The game's seeded random number generator.
#[derive(Debug, Clone)]
pub struct GameRng(ChaCha8Rng);

impl GameRng {
    /// Creates a generator from a seed. Equal seeds give equal sequences.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut state = seed;
        let mut key = [0_u8; 32];
        for chunk in key.as_chunks_mut::<8>().0 {
            *chunk = splitmix64(&mut state).to_le_bytes();
        }
        Self(ChaCha8Rng::from_seed(key))
    }

    /// The next raw 64-bit value.
    pub fn next_u64(&mut self) -> u64 {
        self.0.next_u64()
    }

    /// A uniformly distributed value in `0..bound`, without modulo bias.
    ///
    /// # Panics
    ///
    /// Panics if `bound` is zero.
    pub fn below(&mut self, bound: u64) -> u64 {
        assert!(bound > 0, "bound must be positive");
        // Lemire's multiply-and-reject method.
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let product = u128::from(self.next_u64()) * u128::from(bound);
            #[allow(clippy::cast_possible_truncation)] // keeping the low 64 bits is intended
            let low = product as u64;
            if low >= threshold {
                #[allow(clippy::cast_possible_truncation)] // the high half fits in 64 bits
                return (product >> 64) as u64;
            }
        }
    }

    /// Moves `amount` uniformly chosen items to the front of `items`, in
    /// random order (a partial Fisher-Yates shuffle). The rest keep no
    /// particular order.
    #[expect(
        clippy::missing_panics_doc,
        reason = "the conversions cannot fail: offsets are below the slice length"
    )]
    pub fn partial_shuffle<T>(&mut self, items: &mut [T], amount: usize) {
        let len = items.len();
        for i in 0..amount.min(len) {
            let remaining = u64::try_from(len - i).expect("slice length fits in u64");
            let offset = usize::try_from(self.below(remaining)).expect("offset is below len");
            items.swap(i, i + offset);
        }
    }
}

/// `SplitMix64`, used only to spread a `u64` seed over the 32-byte key.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = GameRng::new(42);
        let mut b = GameRng::new(42);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seed_different_sequence() {
        let a: Vec<u64> = {
            let mut rng = GameRng::new(1);
            (0..8).map(|_| rng.next_u64()).collect()
        };
        let b: Vec<u64> = {
            let mut rng = GameRng::new(2);
            (0..8).map(|_| rng.next_u64()).collect()
        };
        assert_ne!(a, b);
    }

    #[test]
    fn below_stays_in_range() {
        let mut rng = GameRng::new(7);
        for bound in [1, 2, 3, 7, 81, 1000, u64::MAX] {
            for _ in 0..200 {
                assert!(rng.below(bound) < bound);
            }
        }
    }

    #[test]
    fn below_one_is_zero() {
        let mut rng = GameRng::new(7);
        assert_eq!(rng.below(1), 0);
    }

    #[test]
    fn partial_shuffle_keeps_items() {
        let mut rng = GameRng::new(3);
        let mut items: Vec<u32> = (0..50).collect();
        rng.partial_shuffle(&mut items, 10);
        let mut sorted = items.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..50).collect::<Vec<_>>());
    }

    // Golden values: if these change, every seed produces different boards,
    // which breaks replays. Change them only deliberately.
    #[test]
    fn golden_sequence() {
        let mut rng = GameRng::new(0x00C0_FFEE);
        let values: Vec<u64> = (0..4).map(|_| rng.next_u64()).collect();
        assert_eq!(values, GOLDEN_SEQUENCE);
    }

    const GOLDEN_SEQUENCE: [u64; 4] = [
        5_756_693_567_567_973_595,
        3_677_597_641_061_072_054,
        13_268_735_688_050_550_919,
        17_961_007_968_587_573_021,
    ];
}

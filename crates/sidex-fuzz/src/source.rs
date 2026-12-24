//! Deterministic source of random choices.

use rand::RngCore;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// A deterministic source of random choices.
pub struct Source {
    rng: ChaCha8Rng,
}

impl Source {
    /// Creates a source whose choices depend only on `seed`.
    pub fn from_seed(seed: u64) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    /// Draws a boolean.
    pub(crate) fn draw_bool(&mut self) -> bool {
        self.rng.next_u64() & 1 == 1
    }

    /// Draws an index below `len`, which must be positive.
    pub(crate) fn draw_index(&mut self, len: usize) -> usize {
        (self.rng.next_u64() % len as u64) as usize
    }

    /// Draws an element of `values`, which must not be empty.
    pub(crate) fn draw_from<'v, T>(&mut self, values: &'v [T]) -> &'v T {
        &values[self.draw_index(values.len())]
    }

    /// Draws a length of at most `max`, where every length is half as likely as
    /// the previous one.
    pub(crate) fn draw_len(&mut self, max: usize) -> usize {
        let mut len = 0;
        while len < max && self.draw_bool() {
            len += 1;
        }
        len
    }

    /// Draws a string of `len` printable ASCII characters.
    pub(crate) fn draw_ascii_string(&mut self, len: usize) -> String {
        const PRINTABLE: std::ops::RangeInclusive<u8> = b' '..=b'~';

        (0..len)
            .map(|_| {
                let offset = self.draw_index(PRINTABLE.len());
                char::from(PRINTABLE.start() + offset as u8)
            })
            .collect()
    }
}

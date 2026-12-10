//! Larva/Beetle (`Sexy::Beetle`, type `0x1d`, board list `+0xc8`).
//! Dropped by the Guppycruncher, eaten by the Beetlemuncher.
//!
//! TODO(spec): rising, the x clamp, removal at the top, and the caught state
//! (larva.md#per-tick-update) are not implemented yet.

/// A minimal Larva: enough for the Beetlemuncher's prey chase and bite
/// check, plus its animation counter. Rising and catching are not yet
/// implemented.
#[derive(Debug, Clone, PartialEq)]
pub struct Larva {
    pub x: f64,
    pub y: f64,
    /// `+0x30`, `+0x34`: truncated position.
    pub widget_x: i32,
    pub widget_y: i32,
    /// `+0x170`: animation counter, 0..9. Draw uses it as the column of
    /// IMAGE_MONEY row 5, the beetle row (larva.md#drawing).
    pub anim_counter: i32,
    /// `+0x174`: 0 while alive.
    pub dead: bool,
}

impl Larva {
    pub fn new(x: i32, y: i32) -> Self {
        Larva {
            x: f64::from(x),
            y: f64::from(y),
            widget_x: x,
            widget_y: y,
            anim_counter: 0,
            dead: false,
        }
    }

    /// The per-tick update's post-update step (larva.md#post-update-both-states):
    /// `+0x170 = (+0x170 + 1) % 10`. No RNG.
    pub fn update(&mut self) {
        self.anim_counter = (self.anim_counter + 1) % 10;
    }

    /// IMAGE_MONEY column and row for Draw: the counter's column of row 5
    /// (larva.md#drawing).
    pub fn cel(&self) -> (i32, i32) {
        (self.anim_counter, 5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anim_counter_cycles_through_ten_cels() {
        let mut l = Larva::new(100, 400);
        assert_eq!(l.cel(), (0, 5));
        let mut seen = Vec::new();
        for _ in 0..10 {
            l.update();
            seen.push(l.cel());
        }
        assert_eq!(seen[0], (1, 5));
        assert_eq!(seen[4], (5, 5));
        assert_eq!(seen[8], (9, 5));
        assert_eq!(seen[9], (0, 5));
        assert_eq!(l.anim_counter, 0);
    }
}

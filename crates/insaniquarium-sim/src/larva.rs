//! Larva/Beetle (`Sexy::Larva`, type `0x1d`, board list `+0xc8`).
//! Dropped by the Guppycruncher, eaten by the Beetlemuncher, caught by a
//! click for money. See larva.md.

/// What the board does with a Larva after its update (larva.md#per-tick-update).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LarvaStep {
    Keep,
    /// Rose past the top (y < 64): removed, no reward.
    Escaped,
    /// Caught and reached the counter (widget y < 40): removed, the board
    /// counts it and banks [`Larva::catch_value`].
    Banked,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Larva {
    /// `+0x158`, `+0x160`.
    pub x: f64,
    pub y: f64,
    /// `+0x30`, `+0x34`: truncated position, set at the end of each update.
    pub widget_x: i32,
    pub widget_y: i32,
    /// `+0x168`: px risen per tick.
    pub rise_speed: f64,
    /// `+0x170`: animation counter, 0..9. Draw uses it as the column of
    /// IMAGE_MONEY row 5, the beetle row (larva.md#drawing).
    pub anim_counter: i32,
    /// `+0x174`: clicked; flying to the money counter. Beetlemunchers skip
    /// caught Larvae.
    pub caught: bool,
    /// `+0x55`: mouse-visible (clickable). Set once the Larva is above
    /// y 320.
    pub clickable: bool,
    /// `+0x175`: never becomes clickable. 0 in the ctor; nothing found sets it.
    pub no_reveal: bool,
}

/// Above this y the Larva becomes clickable (`0x00598f88`).
const REVEAL_Y: f64 = 320.0;
/// A rising Larva above this y leaves the tank (`0x005c3d50`).
const ESCAPE_Y: f64 = 64.0;
/// Rising x clamp (`0x00598f80`).
const MAX_X: f64 = 530.0;
/// Caught-flight target, the money counter (`0x00598f78`, `0x005966b0`).
const TARGET_X: f64 = 550.0;
const TARGET_Y: f64 = 30.0;
/// Caught-flight divisor (`0x00596750`).
const EASE: f64 = 7.0;

impl Larva {
    pub fn new(x: i32, y: i32) -> Self {
        Larva {
            x: f64::from(x),
            y: f64::from(y),
            widget_x: x,
            widget_y: y,
            rise_speed: 1.0,
            anim_counter: 0,
            caught: false,
            clickable: false,
            no_reveal: false,
        }
    }

    /// Update (slot 22 @ `0x004f2930`, larva.md#per-tick-update). No RNG.
    pub fn update(&mut self) -> LarvaStep {
        // Reveal tests y before this tick's rise.
        if !self.clickable && self.y < REVEAL_Y && !self.no_reveal {
            self.clickable = true;
        }
        if !self.caught {
            self.y -= self.rise_speed;
            if self.y < ESCAPE_Y {
                return LarvaStep::Escaped;
            }
            if self.x > MAX_X {
                self.x = MAX_X;
            }
        } else {
            // Both axes ease 1/7 of the way to (550, 30) per tick.
            self.x += (TARGET_X - self.x) / EASE;
            self.y += (TARGET_Y - self.y) / EASE;
            // Tests last tick's widget y, before the sync below.
            if self.widget_y < 40 {
                return LarvaStep::Banked;
            }
        }
        self.widget_x = self.x as i32;
        self.widget_y = self.y as i32;
        self.anim_counter = (self.anim_counter + 1) % 10;
        LarvaStep::Keep
    }

    /// Mouse-down (slot 54 @ `0x004d7ed0`), left button: start the flight
    /// to the counter. The board plays the coin sound.
    pub fn catch(&mut self) {
        self.caught = true;
    }

    /// Whether a click at `(x, y)` lands on this Larva's 72×72 widget.
    pub fn hit(&self, x: i32, y: i32) -> bool {
        self.clickable
            && (self.widget_x..self.widget_x + 72).contains(&x)
            && (self.widget_y..self.widget_y + 72).contains(&y)
    }

    /// Money for a caught Larva (`0x004d7e60`): $150, $7 in the Virtual
    /// Tank (`app+0x87c == 5`).
    pub fn catch_value(virtual_tank: bool) -> i32 {
        if virtual_tank { 7 } else { 150 }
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

    #[test]
    fn rises_reveals_and_escapes() {
        let mut l = Larva::new(560, 330);
        assert_eq!(l.update(), LarvaStep::Keep);
        assert_eq!((l.x, l.y), (530.0, 329.0));
        assert_eq!((l.widget_x, l.widget_y), (530, 329));
        // Revealed on the tick after y first drops below 320.
        while l.y >= 320.0 {
            assert!(!l.clickable);
            l.update();
        }
        assert_eq!(l.y, 319.0);
        assert!(!l.clickable);
        l.update();
        assert!(l.clickable);
        let mut ticks = 0;
        while l.update() == LarvaStep::Keep {
            ticks += 1;
        }
        // Last kept at y 64; the next rise to 63 escapes.
        assert_eq!(ticks, 318 - 64);
        assert_eq!(l.y, 63.0);
    }

    #[test]
    fn caught_flies_to_the_counter_and_banks() {
        let mut l = Larva::new(100, 300);
        l.update();
        l.catch();
        let mut ticks = 0;
        let mut last = (l.x, l.y);
        while l.update() == LarvaStep::Keep {
            assert!(l.x > last.0 && l.x < 550.0);
            assert!(l.y < last.1 && l.y > 30.0);
            last = (l.x, l.y);
            ticks += 1;
        }
        // Banks on the update after the widget y first syncs below 40.
        assert!(l.widget_y < 40);
        assert!(ticks > 10 && ticks < 40, "{ticks}");
        assert_eq!(Larva::catch_value(false), 150);
        assert_eq!(Larva::catch_value(true), 7);
    }

    #[test]
    fn only_revealed_larvae_take_clicks() {
        let mut l = Larva::new(100, 330);
        l.update();
        assert!(!l.hit(110, 340));
        l.clickable = true;
        assert!(l.hit(110, 340));
        assert!(!l.hit(172, 340));
    }
}

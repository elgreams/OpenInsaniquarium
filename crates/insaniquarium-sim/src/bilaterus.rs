//! `Sexy::Bilaterus` (alien kind 8, type `0x17`, board list `+0xf4`): a worm
//! of two heads and six bones. One list entry is one whole worm; its heads
//! (`BilaterusHead`) and bones (`BilaterusBone`) are plain data inside it and
//! move only from the worm's own update.
//!
//! Spec: `docs/re/objects/alien-kind8.md`. Everything here is `static`: no
//! recording of the original has checked it yet.

use sexy_core::rand::MtRand;

/// Speed divisor of every part (`+0x198` heads, `+0x190` bones).
const DIVISOR: f64 = 0.8;
const X_MIN: f64 = 10.0;
const X_MAX: f64 = 540.0;
const Y_MIN: f64 = 95.0;
const Y_MAX: f64 = 370.0;
/// Heads and bones are 80 × 80.
const SIZE: f64 = 80.0;

/// What the worm needs from the board while it moves: prey, bites and the
/// app RNG, in the original's call order (alien-kind8.md#19).
pub trait Tank {
    /// The nearest prey's widget position, measured from (`cx`, `cy`)
    /// (`0x004e9470`, alien-kind8.md#5).
    fn nearest(&mut self, cx: i32, cy: i32) -> Option<(i32, i32)>;
    /// Eat the first prey in the bite box around (`cx`, `cy`), if any
    /// (`0x004e95f0`, alien-kind8.md#8).
    fn bite(&mut self, cx: i32, cy: i32);
    /// One app `MTRand` draw.
    fn draw(&mut self) -> u32;
    /// `PlaySample(0x131)` (a flip).
    fn rattle(&mut self);
}

/// A follower's resample state (heads `+0x1e0..+0x200`, bones
/// `+0x1c8..+0x1e8`): the leader's position and the target velocity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Follow {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    /// Resample clock; starts at 12 so the first tick resamples.
    pub clock: i32,
}

impl Default for Follow {
    fn default() -> Self {
        Follow {
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            clock: 12,
        }
    }
}

/// A leader as its follower sees it: position and velocity.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Leader {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
}

/// `if t < v { v -= step } if v < t { v += step }`: the original's
/// two-sided step toward a target (both tests run).
fn approach(v: &mut f64, t: f64, step: f64) {
    if t < *v {
        *v -= step;
    }
    if *v < t {
        *v += step;
    }
}

/// The shared follow step (alien-kind8.md#6, steps 1–3 and 5): resample,
/// copy the leader's position, accelerate by 0.02, then the leash.
fn follow_step(
    f: &mut Follow,
    x: &mut f64,
    y: &mut f64,
    vx: &mut f64,
    vy: &mut f64,
    l: Leader,
    leash_x: f64,
) {
    f.clock += 1;
    if f.clock > 11 {
        f.clock = 0;
        f.vx = l.vx;
        f.vy = l.vy;
    }
    f.x = l.x;
    f.y = l.y;
    // Followers test `v < t` first (the reverse of `approach`); with
    // rounding the order matters (traced).
    for (v, t) in [(&mut *vx, f.vx), (&mut *vy, f.vy)] {
        if *v < t {
            *v += 0.02;
        }
        if t < *v {
            *v -= 0.02;
        }
    }
    if *x > f.x + leash_x {
        *x = f.x + leash_x;
    }
    if *x < f.x - leash_x {
        *x = f.x - leash_x;
    }
    if *y > f.y + 20.0 {
        *y = f.y + 20.0;
    }
    if *y < f.y - 20.0 {
        *y = f.y - 20.0;
    }
}

/// The facing rule (`0x004d4f90`): facing keeps the last non-zero vx.
fn face(facing: &mut f64, vx: f64) {
    if vx != *facing && vx != 0.0 && *facing != 0.0 {
        *facing = vx;
    }
}

/// The ctor's parity draw: even → vx −0.1 and facing −1, odd → 0 and +1.
fn start_velocity(rng: &mut MtRand) -> (f64, f64) {
    if rng.next_u31() & 1 == 0 {
        (-0.1, -1.0)
    } else {
        (0.0, 1.0)
    }
}

/// `BilaterusHead` (ctor `0x004ee210`): 80 × 80, 100 HP of its own.
#[derive(Debug, Clone, PartialEq)]
pub struct Head {
    /// `+0x168`, `+0x170`: top-left.
    pub x: f64,
    pub y: f64,
    /// `+0x178`, `+0x180`
    pub vx: f64,
    pub vy: f64,
    /// `+0x188`, `+0x190`: wander target velocity.
    pub tvx: f64,
    pub tvy: f64,
    /// `+0x1a0`: the last non-zero vx.
    pub facing: f64,
    /// `+0x15c`: left of bone 5 at the last flip.
    pub left_of_tail: bool,
    /// `+0x15d`: flipped this tick (no turn starts).
    pub just_flipped: bool,
    /// `+0x15e`
    pub lead: bool,
    /// `+0x160`: 0 = head A, 1 = head B (picks the debris kind).
    pub which: i32,
    /// `+0x1b8`: wander mode 0..9 (only 0..3 steer).
    pub mode: i32,
    /// `+0x1bc`: wander tick count (no reader found).
    pub wander_ticks: i32,
    /// `+0x1c0`: wander re-roll clock.
    pub reroll: i32,
    /// `+0x1c4`, `+0x1c8`: animation counter and cel.
    pub anim: i32,
    pub cel: i32,
    /// `+0x1cc`: turn timer, ±20 → 0.
    pub turn: i32,
    /// `+0x1d0`: hit flash, also the click cooldown.
    pub flash: i32,
    /// `+0x1d4`
    pub bite_delay: i32,
    /// `+0x1d8`
    pub health: f64,
    pub follow: Follow,
    pub widget_x: i32,
    pub widget_y: i32,
}

impl Head {
    /// Two app draws: parity, then `% 10` for the wander mode.
    fn new(x: i32, y: i32, which: i32, rng: &mut MtRand) -> Self {
        let (vx, facing) = start_velocity(rng);
        let mode = rng.next_range(10) as i32;
        Head {
            x: f64::from(x),
            y: f64::from(y),
            vx,
            vy: -0.5,
            tvx: 0.0,
            tvy: 0.0,
            facing,
            left_of_tail: false,
            just_flipped: false,
            lead: which == 0,
            which,
            mode,
            wander_ticks: 40,
            reroll: 0,
            anim: 0,
            cel: 0,
            turn: 0,
            flash: 0,
            bite_delay: 100,
            health: 100.0,
            follow: Follow::default(),
            widget_x: x,
            widget_y: y,
        }
    }

    fn as_leader(&self) -> Leader {
        Leader {
            x: self.x,
            y: self.y,
            vx: self.vx,
            vy: self.vy,
        }
    }

    /// Is (`cx`, `cy`) on the head's widget (80 × 80)?
    pub fn contains(&self, cx: i32, cy: i32) -> bool {
        (self.widget_x..self.widget_x + 80).contains(&cx)
            && (self.widget_y..self.widget_y + 80).contains(&cy)
    }

    /// Lead branch of `0x004f0ea0`: chase the nearest prey, else wander
    /// (alien-kind8.md#5).
    fn update_lead(&mut self, tank: &mut impl Tank) {
        let (cx, cy) = (self.widget_x + 40, self.widget_y + 40);
        if let Some((tx, ty)) = tank.nearest(cx, cy) {
            // Steering (`0x004ee3d0`) re-runs the same search.
            let (tx, ty) = (f64::from(tx + 40), f64::from(ty + 40));
            let (hx, hy) = (self.x + 40.0, self.y + 40.0);
            if hx > tx {
                if self.vx > -1.8 {
                    self.vx -= 0.1;
                }
            } else if hx < tx && self.vx < 1.8 {
                self.vx += 0.1;
            }
            if hy > ty {
                if self.vy > -1.8 {
                    self.vy -= 0.1;
                }
            } else if hy < ty && self.vy < 1.8 {
                self.vy += 0.1;
            }
            if self.bite_delay < 1 {
                tank.bite(cx, cy);
            }
        } else {
            self.wander(tank);
        }
        self.finish();
    }

    fn wander(&mut self, tank: &mut impl Tank) {
        match self.mode {
            0 => self.tvx = -1.5,
            1 => self.tvx = 1.5,
            2 => self.tvy = -1.5,
            3 => self.tvy = 1.5,
            _ => {}
        }
        approach(&mut self.vx, self.tvx, 0.1);
        approach(&mut self.vy, self.tvy, 0.1);
        self.wander_ticks += 1;
        self.reroll += 1;
        if self.reroll > 20 {
            self.reroll = 0;
            if tank.draw().is_multiple_of(5) {
                self.mode = (tank.draw() & 3) as i32;
            }
        }
    }

    /// Tail branch of `0x004f0ea0`: follow bone 5 (alien-kind8.md#6).
    fn update_tail(&mut self, l: Leader) {
        follow_step(
            &mut self.follow,
            &mut self.x,
            &mut self.y,
            &mut self.vx,
            &mut self.vy,
            l,
            40.0,
        );
        self.finish();
    }

    /// Both heads, after chase / wander / follow (alien-kind8.md#5):
    /// turn, walls, move, timers, widget.
    fn finish(&mut self) {
        self.turn_and_animate();
        if self.x < X_MIN {
            self.x = X_MIN;
            self.tvx = 1.5;
            self.vx = 0.0;
        }
        if self.x > X_MAX {
            self.x = X_MAX;
            self.tvx = -1.5;
            self.vx = 0.0;
        }
        if self.y > Y_MAX {
            self.y = Y_MAX;
            self.vy = 0.0;
        }
        if self.y < Y_MIN {
            self.y = Y_MIN;
            self.vy = 0.0;
        }
        self.x += self.vx / DIVISOR;
        self.y += self.vy / DIVISOR;
        if self.flash > 0 {
            self.flash -= 1;
        }
        if self.bite_delay > 0 {
            self.bite_delay -= 1;
        }
        self.widget_x = self.x as i32;
        self.widget_y = self.y as i32;
        self.just_flipped = false;
    }

    /// `0x004d4fd0` (alien-kind8.md#7). Only the facing rule matters to
    /// the game; the rest picks the cel.
    fn turn_and_animate(&mut self) {
        if self.turn == 0 && !self.just_flipped {
            if self.facing > 0.0 && self.vx < 0.0 {
                self.turn = 20;
            } else if self.facing < 0.0 && self.vx > 0.0 {
                self.turn = -20;
            }
        }
        self.turn -= self.turn.signum();
        if self.turn == 0 {
            self.anim = (self.anim + 1) % 20;
            self.cel = if self.which == 0 {
                self.anim / 2
            } else if self.anim < 10 {
                (self.anim - 9).abs()
            } else {
                self.anim - 10
            };
        } else if self.turn > 0 {
            self.cel = 9 - self.turn / 2;
        } else {
            self.cel = 9 + self.turn / 2;
        }
        face(&mut self.facing, self.vx);
    }

    /// `0x004dca80`: aim a head after a flip, from bone 5.
    fn re_aim(&mut self, bone5: Leader) {
        self.vx = if self.left_of_tail { -1.5 } else { 1.5 };
        self.follow.x = bone5.x;
        self.follow.y = bone5.y;
        self.follow.vx = bone5.vx;
        self.follow.vy = bone5.vy;
        self.left_of_tail = self.x < bone5.x;
        self.just_flipped = true;
    }
}

/// `BilaterusBone` (ctor `0x004edd30`), 80 × 80.
#[derive(Debug, Clone, PartialEq)]
pub struct Bone {
    /// `+0x15c`: 0 sits next to the lead head.
    pub index: i32,
    /// `+0x160`, `+0x168`
    pub x: f64,
    pub y: f64,
    /// `+0x170`, `+0x178`
    pub vx: f64,
    pub vy: f64,
    /// `+0x198`
    pub facing: f64,
    /// `+0x1b8`: negated by a flip (no reader found).
    pub phase: i32,
    /// `+0x1bc`: counts down (no writer of a start value found).
    pub timer: i32,
    /// `+0x1c0`
    pub bite_delay: i32,
    pub follow: Follow,
    pub widget_x: i32,
    pub widget_y: i32,
}

impl Bone {
    /// One app draw: parity.
    fn new(x: i32, y: i32, index: i32, rng: &mut MtRand) -> Self {
        let (vx, facing) = start_velocity(rng);
        Bone {
            index,
            x: f64::from(x),
            y: f64::from(y),
            vx,
            vy: -0.5,
            facing,
            phase: 0,
            timer: 0,
            bite_delay: 100,
            follow: Follow::default(),
            widget_x: x,
            widget_y: y,
        }
    }

    fn as_leader(&self) -> Leader {
        Leader {
            x: self.x,
            y: self.y,
            vx: self.vx,
            vy: self.vy,
        }
    }

    /// `0x004edea0` (alien-kind8.md#6): follow, clamp, move, then bite
    /// every tick once the delay is out.
    fn update(&mut self, l: Leader, tank: &mut impl Tank) {
        let leash_x = if self.index == 0 { 40.0 } else { 30.0 };
        follow_step(
            &mut self.follow,
            &mut self.x,
            &mut self.y,
            &mut self.vx,
            &mut self.vy,
            l,
            leash_x,
        );
        face(&mut self.facing, self.vx);
        // Clamped without zeroing the velocity.
        self.x = self.x.clamp(X_MIN, X_MAX);
        self.y = self.y.clamp(Y_MIN, Y_MAX);
        self.x += self.vx / DIVISOR;
        self.y += self.vy / DIVISOR;
        if self.timer > 0 {
            self.timer -= 1;
        }
        if self.bite_delay > 0 {
            self.bite_delay -= 1;
        }
        self.widget_x = self.x as i32;
        self.widget_y = self.y as i32;
        if self.bite_delay < 1 {
            tank.bite(self.widget_x + 40, self.widget_y + 40);
        }
    }
}

/// What a tick of the worm asks the board to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WormStep {
    /// The lead head's health is out (`0x004fe250` step 9): head death.
    pub died: bool,
}

/// `Sexy::Bilaterus` (ctor `0x004fe000`).
#[derive(Debug, Clone, PartialEq)]
pub struct Bilaterus {
    /// `+0x158`
    pub lead: Head,
    /// `+0x15c`: `None` once a head is lost.
    pub tail: Option<Head>,
    /// `+0x160`: six bones, index 0 next to the lead head.
    pub bones: Vec<Bone>,
    /// `+0x164`
    pub head_lost: bool,
    /// `+0x16c`: warp-in, nothing moves until it is 0.
    pub warp: i32,
    /// `+0x170`: flip clock.
    pub clock: i32,
    /// The worm's widget, moved onto the lead head every tick.
    pub widget_x: i32,
    pub widget_y: i32,
}

impl Bilaterus {
    /// `Bilaterus::Bilaterus(x, y)` (alien-kind8.md#3): 11 app draws. The
    /// caller plays `0x131` (the ctor plays it on both branches).
    pub fn new(x: i32, y: i32, rng: &mut MtRand) -> Self {
        let a = Head::new(x, y, 0, rng);
        let b = Head::new(x, y, 1, rng);
        let bones = (0..6).map(|i| Bone::new(x, y, i, rng)).collect();
        let mut w = Bilaterus {
            lead: a,
            tail: Some(b),
            bones,
            head_lost: false,
            warp: 15,
            clock: 0,
            // The worm's own widget stays at (0, 0) until the first tick
            // after the warp-in moves it onto the lead head (traced).
            widget_x: 0,
            widget_y: 0,
        };
        if rng.next_u31() & 1 == 0 {
            w.flip();
        }
        w
    }

    /// `Bilaterus::Update` (`0x004fe250`, alien-kind8.md#4).
    pub fn update(&mut self, tank: &mut impl Tank) -> WormStep {
        if self.warp != 0 {
            self.warp -= 1;
            return WormStep::default();
        }
        self.clock += 1;
        if !self.head_lost && self.clock >= 1000 {
            self.flip();
            tank.rattle();
            self.clock = 0;
        }
        self.lead.update_lead(tank);
        self.widget_x = self.lead.widget_x;
        self.widget_y = self.lead.widget_y;
        for i in 0..self.bones.len() {
            let l = match i {
                0 => self.lead.as_leader(),
                _ => self.bones[i - 1].as_leader(),
            };
            self.bones[i].update(l, tank);
        }
        if let Some(t) = &mut self.tail {
            t.update_tail(self.bones[5].as_leader());
            // The tail head's draw (`0x004e42c0`) records which side of
            // bone 5 it is on while close to it; the next flip aims by it
            // (alien-kind8.md#9).
            let d = t.x - self.bones[5].x;
            if -30.0 < d && d < 36.0 {
                t.left_of_tail = d < 0.0;
            }
        }
        WormStep {
            died: self.lead.health <= 0.0,
        }
    }

    /// `0x004fb1c0` (alien-kind8.md#9): the heads swap roles and the bone
    /// chain reverses. The caller plays `0x131`.
    pub fn flip(&mut self) {
        let Some(mut tail) = self.tail.take() else {
            return;
        };
        std::mem::swap(&mut self.lead, &mut tail);
        self.lead.lead = true;
        tail.lead = false;
        self.lead.turn = -self.lead.turn;
        tail.turn = -tail.turn;
        self.lead.vx = 0.0;
        tail.vx = 0.0;
        self.bones.reverse();
        for (i, b) in self.bones.iter_mut().enumerate() {
            b.index = i as i32;
        }
        let bone5 = self.bones[5].as_leader();
        self.lead.re_aim(bone5);
        // `0x004dc5d0`, bones 0..4 in order: each sees its leader as already
        // updated by this loop.
        for i in 0..5 {
            let l = match i {
                0 => self.lead.as_leader(),
                _ => self.bones[i - 1].as_leader(),
            };
            let b = &mut self.bones[i];
            (b.follow.x, b.follow.y, b.follow.vx, b.follow.vy) = (l.x, l.y, l.vx, l.vy);
            b.phase = -b.phase;
            b.vx = 0.0;
        }
        tail.re_aim(bone5);
        self.tail = Some(tail);
    }

    /// The first head's death (`0x004fb4c0`, alien-kind8.md#12): flip so
    /// the other head leads, then drop the dead one. The board makes the
    /// debris piece first and plays the samples.
    pub fn lose_lead(&mut self) {
        self.flip();
        self.tail = None;
        self.head_lost = true;
    }

    /// Click hit test on the lead head (`0x004fe480`, alien-kind8.md#10):
    /// knockback by zone, damage `2 · laser + 2`, flash 10. True on a hit;
    /// the board plays `0x126` and checks the death.
    pub fn hit(&mut self, cx: i32, cy: i32, laser: i32) -> bool {
        let h = &mut self.lead;
        let (cx, cy) = (f64::from(cx), f64::from(cy));
        if !(h.x < cx && cx < h.x + SIZE && h.y < cy && cy < h.y + SIZE) || h.flash >= 1 {
            return false;
        }
        let (k35, k4) = (3.5 * DIVISOR, 4.0 * DIVISOR);
        let (x, y) = (h.x, h.y);
        if cx < x + 30.0 {
            if cy < y + 30.0 {
                (h.vx, h.vy) = (k35, k35);
            } else if cy < y + 50.0 {
                h.vx = k4;
            } else {
                (h.vx, h.vy) = (k35, -k35);
            }
        } else if cx < x + 50.0 && cy < y + 30.0 {
            h.vy = k4;
        } else if cx > x + 50.0 && cy > y + 50.0 {
            (h.vx, h.vy) = (-k35, -k35);
        } else if cx > x + 50.0 && cy < y + 30.0 {
            (h.vx, h.vy) = (-k35, k35);
        } else if cx > x + 50.0 {
            h.vx = -k4;
        } else if cy > y + 50.0 {
            h.vy = -k4;
        }
        h.health -= f64::from(2 * laser + 2);
        h.flash = 10;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tank with prey at fixed widget positions (80 × 80) and a log of
    /// bites.
    struct TestTank {
        rng: MtRand,
        prey: Vec<(i32, i32)>,
        bites: Vec<(i32, i32)>,
        rattles: u32,
    }

    impl TestTank {
        fn new(seed: u32) -> Self {
            TestTank {
                rng: MtRand::new(seed),
                prey: Vec::new(),
                bites: Vec::new(),
                rattles: 0,
            }
        }
    }

    impl Tank for TestTank {
        fn nearest(&mut self, cx: i32, cy: i32) -> Option<(i32, i32)> {
            let mut best = 100_000_000;
            let mut found = None;
            for &(x, y) in &self.prey {
                let (dx, dy) = (cx - (x + 40), cy - (y + 40));
                if dx * dx + dy * dy < best {
                    best = dx * dx + dy * dy;
                    found = Some((x, y));
                }
            }
            found
        }
        fn bite(&mut self, cx: i32, cy: i32) {
            if let Some(i) = self
                .prey
                .iter()
                .position(|&(x, y)| (cx - (x + 40)).abs() < 30 && (cy - (y + 40)).abs() < 30)
            {
                self.prey.remove(i);
                self.bites.push((cx, cy));
            }
        }
        fn draw(&mut self) -> u32 {
            self.rng.next_u31()
        }
        fn rattle(&mut self) {
            self.rattles += 1;
        }
    }

    fn worm(seed: u32) -> Bilaterus {
        Bilaterus::new(250, 200, &mut MtRand::new(seed))
    }

    #[test]
    fn bilaterus_ctor_draws_eleven_and_flips_on_an_even_last_draw() {
        let mut flipped = 0;
        for seed in 1..40 {
            let mut rng = MtRand::new(seed);
            let mut copy = rng.clone();
            let w = Bilaterus::new(250, 200, &mut rng);
            for _ in 0..10 {
                copy.next_u31();
            }
            let last = copy.next_u31();
            assert_eq!(rng.state().1, copy.state().1, "11 draws");
            let b_leads = w.lead.which == 1;
            assert_eq!(b_leads, last & 1 == 0, "seed {seed}");
            assert!(w.lead.lead && !w.tail.as_ref().unwrap().lead);
            assert_eq!(w.bones.len(), 6);
            assert_eq!((w.warp, w.lead.health, w.lead.bite_delay), (15, 100.0, 100));
            if b_leads {
                flipped += 1;
                // The flip re-aims both heads at +1.5 (no flag set yet).
                assert_eq!(w.lead.vx, 1.5);
                assert!(w.lead.just_flipped);
            }
        }
        assert!(flipped > 0 && flipped < 39);
    }

    #[test]
    fn bilaterus_waits_out_its_warp() {
        let mut w = worm(5);
        let start = w.clone();
        let mut t = TestTank::new(1);
        for _ in 0..15 {
            w.update(&mut t);
        }
        assert_eq!((w.lead.x, w.lead.y), (start.lead.x, start.lead.y));
        assert_eq!(w.warp, 0);
        w.update(&mut t);
        assert_ne!(w.lead.y, start.lead.y, "moves on tick 16");
        assert_eq!(w.clock, 1);
    }

    #[test]
    fn bilaterus_wanders_with_a_reroll_every_21_ticks() {
        let mut w = worm(7);
        w.warp = 0;
        let mut t = TestTank::new(3);
        // Past the first regenerate, so the index only grows.
        t.rng.next_u31();
        let before = t.rng.state().1;
        for _ in 0..20 {
            w.update(&mut t);
        }
        assert_eq!(t.rng.state().1, before, "no draws for 20 wander ticks");
        w.update(&mut t);
        assert!(t.rng.state().1 > before, "the 21st draws");
        assert_eq!(w.lead.reroll, 0);
    }

    #[test]
    fn bilaterus_chases_and_eats_with_the_lead_head() {
        let mut w = worm(9);
        w.warp = 0;
        let mut t = TestTank::new(3);
        t.prey.push((400, 300));
        let rng_before = t.rng.state().1;
        for _ in 0..400 {
            w.update(&mut t);
            if t.prey.is_empty() {
                break;
            }
        }
        assert!(t.prey.is_empty(), "the fish got eaten");
        assert_eq!(t.rng.state().1, rng_before, "chasing draws nothing");
        assert_eq!(t.bites.len(), 1);
    }

    #[test]
    fn bilaterus_follows_on_a_leash() {
        let mut w = worm(11);
        w.warp = 0;
        let mut t = TestTank::new(3);
        for _ in 0..600 {
            w.update(&mut t);
            let mut prev = (w.lead.x, w.lead.y);
            for b in &w.bones {
                let lim = if b.index == 0 { 40.0 } else { 30.0 };
                // The leash runs before the bone's own move.
                let step = b.vx.abs() / DIVISOR + 1e-9;
                assert!((b.x - prev.0).abs() <= lim + step + 6.0, "bone {}", b.index);
                prev = (b.x, b.y);
            }
            let tail = w.tail.as_ref().unwrap();
            assert!(X_MIN - 3.0 <= tail.x && tail.x <= X_MAX + 3.0);
        }
    }

    #[test]
    fn bilaterus_flips_every_1000_ticks() {
        let mut w = worm(13);
        w.warp = 0;
        let first = w.lead.which;
        let bone0 = w.bones[0].clone();
        let mut t = TestTank::new(3);
        for _ in 0..999 {
            w.update(&mut t);
        }
        assert_eq!((w.lead.which, t.rattles), (first, 0));
        let old_bone5 = w.bones[5].clone();
        w.update(&mut t);
        assert_eq!((w.lead.which, t.rattles, w.clock), (1 - first, 1, 0));
        assert_eq!(w.bones[0].index, 0);
        assert_ne!(w.bones[0], bone0);
        // The old bone 5 is the new bone 0 (it moved one more tick since).
        assert!((w.bones[0].x - old_bone5.x).abs() < 10.0);
    }

    #[test]
    fn bilaterus_click_knocks_back_and_damages() {
        let mut w = worm(15);
        let (x, y) = (w.lead.x, w.lead.y);
        let (x, y) = (x as i32, y as i32);
        // Outside: no hit.
        assert!(!w.hit(x - 1, y + 40, 2));
        // Left middle: +4 · 0.8.
        assert!(w.hit(x + 10, y + 40, 2));
        assert_eq!(w.lead.vx, 4.0 * DIVISOR);
        assert_eq!((w.lead.health, w.lead.flash), (94.0, 10));
        // Cooldown: the flash blocks the next click.
        assert!(!w.hit(x + 10, y + 40, 2));
        w.lead.flash = 0;
        // Right bottom: −3.5 on both, laser 12 → 26.
        assert!(w.hit(x + 70, y + 70, 12));
        assert_eq!((w.lead.vx, w.lead.vy), (-3.5 * DIVISOR, -3.5 * DIVISOR));
        assert_eq!(w.lead.health, 68.0);
        // Centre: no knockback.
        w.lead.flash = 0;
        let v = (w.lead.vx, w.lead.vy);
        assert!(w.hit(x + 40, y + 40, 2));
        assert_eq!((w.lead.vx, w.lead.vy), v);
    }

    #[test]
    fn bilaterus_loses_a_head_then_the_other_leads() {
        let mut w = worm(17);
        let dead = w.lead.which;
        w.lose_lead();
        assert!(w.head_lost && w.tail.is_none());
        assert_eq!(w.lead.which, 1 - dead);
        // No more timer flips.
        w.warp = 0;
        w.clock = 999;
        let mut t = TestTank::new(1);
        w.update(&mut t);
        assert_eq!((t.rattles, w.lead.which), (0, 1 - dead));
    }
}

//! The Guppycruncher (`Sexy::Grubber`, type 9, board list `+0xc4`). Spec:
//! `docs/re/objects/guppycruncher.md`.
//!
//! A direct `GameObject` subclass (like `Starcatcher`), **not** a `Fish`.
//! Eats small guppies and drops Larvae (Beetles) on a timer.

use sexy_core::rand::MtRand;

use crate::fish::Fish;

#[derive(Debug, Clone, PartialEq)]
pub struct Guppycruncher {
    /// `+0x158`, `+0x160`, `+0x168`, `+0x170`
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    /// `+0x178`: speed divisor (2.7 / 2.5 / 2.6).
    pub divisor: f64,
    /// `+0x9c`: hunger (900..1099 at spawn).
    pub hunger: i32,
    /// `+0xa0`: colour fade counter.
    pub fade: i32,
    /// Whether fading toward hungry (true) or recovering (false).
    pub fade_to_hungry: bool,
    /// `+0x180`: splash timer (bubbles for the first 45 ticks).
    pub splash: i32,
    /// `+0x188`: the swim mode's target vx.
    pub target_vx: f64,
    /// `+0x190`: swim mode 0..9.
    pub mode: i32,
    /// `+0x194`: chase-steer timer; `+0x198`: reroll timer.
    pub chase_timer: i32,
    pub reroll_timer: i32,
    /// `+0x19c`, `+0x1a0`: animation counter and cel.
    pub anim: i32,
    pub cel: i32,
    /// `+0x1a4`: mouth-open countdown (20 on approach, 12 on a bite);
    /// no mode reroll while it runs.
    pub mouth: i32,
    /// `+0x1a8`: Larva drop counter (ticks since last drop).
    pub drop_counter: i32,
    /// `+0x1ac`: Larva drop interval (300..499 in Adventure).
    pub drop_interval: i32,
    pub widget_x: i32,
    pub widget_y: i32,
    /// The shadow's floor y (cosmetic).
    pub shadow_y: i32,
    /// `+0x98`: the kind-0/1 missile on it (alien-kind5.md#61).
    pub missile: Option<u32>,
    /// `+0x90`: the crosshair counter while a missile is on it.
    pub crosshair: i32,
}

/// What a Guppycruncher's update asks the board to do.
#[derive(Debug, Default)]
pub struct GrubOut {
    /// Ate guppy `i` (removed): gore draws.
    pub ate: Option<usize>,
    /// Drop a Larva at these board coordinates.
    pub drop_larva: Option<(i32, i32)>,
    /// Starved: die (sound, corpse).
    pub died: bool,
    /// Position and vx when it starved: the corpse uses these.
    pub died_at: (f64, f64, f64),
}

impl Guppycruncher {
    /// `Board::BuyGuppycruncher` (`0x00545430`): the x draw, then the
    /// ctor's 5 draws (y, divisor, hunger, mode, interval); y is
    /// overwritten to 65. `static`.
    pub fn bought(rng: &mut MtRand) -> Self {
        let x = rng.next_range(520) as i32 + 20;
        let mut g = Self::new(x, rng);
        g.y = 65.0;
        g.widget_y = 65;
        g
    }

    /// `Grubber::Grubber(x)` (`0x004ea740`): Init's 5 draws (y, divisor,
    /// hunger, mode, interval), then x. guppycruncher.md#construction.
    pub fn new(x: i32, rng: &mut MtRand) -> Self {
        // R1: y = r%5+360.
        let y = rng.next_range(5) as i32 + 360;
        // R2: divisor.
        let divisor = [2.7, 2.5, 2.6][rng.next_range(3) as usize];
        // R3: hunger = r%200+900.
        let hunger = rng.next_range(200) as i32 + 900;
        // R4: mode = r%10.
        let mode = rng.next_range(10) as i32;
        // R5: Larva drop interval = r%200+300 (normal play).
        let drop_interval = rng.next_range(200) as i32 + 300;
        Guppycruncher {
            x: f64::from(x),
            y: f64::from(y),
            vx: 0.0,
            vy: 0.0,
            divisor,
            hunger,
            fade: 0,
            fade_to_hungry: false,
            splash: 45,
            target_vx: 0.0,
            mode,
            chase_timer: 40,
            reroll_timer: 0,
            anim: 0,
            cel: 0,
            mouth: 0,
            drop_counter: 0,
            drop_interval,
            widget_x: x,
            widget_y: y,
            shadow_y: 410,
            missile: None,
            crosshair: 0,
        }
    }

    /// `Grubber::Update` (`0x004f8fe0`) steps 1–2, normal game: fade,
    /// hunger, starving, chase and bite. Returns whether it is busy with
    /// prey. A bite sets `out.ate`; the board then runs the rest of Eat
    /// (chomp, gore) before [`Self::move_step`], since those draws come
    /// before the reroll. `guppycruncher.md#per-tick-update`.
    pub fn behave(&mut self, aliens_in: bool, guppies: &[Fish], out: &mut GrubOut) -> bool {
        if self.fade > 0 {
            if self.fade_to_hungry {
                self.fade += 1;
                if self.fade > 5 {
                    self.fade = 0;
                }
            } else {
                self.fade -= 1;
            }
        }
        if !aliens_in {
            self.hunger -= 1;
            if self.hunger == 304 {
                self.fade_to_hungry = true;
                self.fade = 1;
            } else if self.hunger < -1000 {
                self.hunger = -1000;
            }
        }
        if self.hunger <= 0 {
            out.died = true;
            out.died_at = (self.x, self.y, self.vx);
            false
        } else if self.hunger < 900 {
            self.chase(guppies, out)
        } else {
            false
        }
    }

    /// `Grubber::Update` steps 3–12: swim mode, reroll, Larva drop,
    /// clamps, splash, edge steering, gravity, animation, integrate.
    pub fn move_step(&mut self, busy: bool, aliens_in: bool, rng: &mut MtRand, out: &mut GrubOut) {
        // 3. Swim modes (only when not chasing).
        if !busy {
            match self.mode {
                0 => self.target_vx = -0.5,
                1 => self.target_vx = 0.5,
                2 => self.target_vx = -1.0,
                3 => self.target_vx = 1.0,
                4 | 5 => self.target_vx = 0.0,
                6 => self.target_vx = -2.5,
                7 => self.target_vx = 2.5,
                _ => {}
            }
            if self.target_vx < self.vx {
                self.vx -= 0.1;
            }
            if self.vx < self.target_vx {
                self.vx += 0.1;
            }
        }

        // 4. Timers and reroll; never while the mouth is open.
        self.chase_timer += 1;
        self.reroll_timer += 1;
        if (self.reroll_timer > 20 || self.x <= 10.0 || self.x >= 540.0) && self.mouth == 0 {
            self.reroll_timer = 0;
            if rng.next_range(10) == 0 {
                self.mode = (rng.next_u31() & 7) as i32;
            }
        }

        // 5. Larva drop timer (0x004d7ae0), only while no alien is in.
        if !aliens_in {
            self.drop_counter += 1;
            if self.drop_counter >= self.drop_interval {
                self.drop_counter = 0;
                // Challenge mode also needs hunger > 0 (not modelled).
                out.drop_larva = Some((self.widget_x + 4, self.widget_y - 10));
            }
        }

        // 6. Clamps.
        #[allow(clippy::manual_clamp)]
        {
            if self.x > 560.0 {
                self.x = 560.0;
            }
            if self.x < 10.0 {
                self.x = 10.0;
            }
        }
        if self.y > 355.0 {
            self.y = 355.0;
            self.vy = 0.0;
        }

        // 7. Splash timer (bubbles while splashing in).
        if self.splash >= 1 {
            let n = if self.splash > 35 { 8 } else { 5 };
            if rng.next_range(n) == 0 {
                rng.next_u31();
                rng.next_u31();
            }
            self.splash -= 1;
        } else if self.y < 95.0 {
            self.y = 95.0;
        }

        // 8. Edge steering.
        if self.x > 535.0 && self.vx > 0.1 {
            self.vx -= 0.1;
        }
        if self.x < 15.0 && self.vx < -0.1 {
            self.vx += 0.1;
        }

        // 9. Gravity.
        if self.y < 355.0 {
            self.vy += 0.4;
        }

        // 10. Animation (`0x004d7b40`): the open mouth counts down first.
        if self.mouth > 0 {
            self.mouth -= 1;
            self.cel = 9 - self.mouth / 2;
        } else if self.vx >= 1.0 {
            self.anim = (self.anim + 1) % 20;
            self.cel = self.anim / 2;
        } else if self.vx <= -1.0 {
            self.anim = (self.anim + 19) % 20;
            self.cel = self.anim / 2;
        } else {
            self.anim = if self.vx > 0.0 {
                (self.anim + 1) % 40
            } else {
                (self.anim + 39) % 40
            };
            self.cel = self.anim / 4;
        }
        // The animation ends on the crosshair step (`0x004d7020`).
        if self.missile.is_some() {
            self.crosshair = (self.crosshair + 1) % 20;
        }

        // 11. Integrate.
        self.x += self.vx / self.divisor;
        self.y += self.vy / self.divisor;
        self.widget_x = self.x as i32;
        self.widget_y = self.y as i32;
    }

    /// Small guppies a Guppycruncher may take: stage 0, `+0xac < 0`, and
    /// not in the census respawn grace (`+0x120 <= 0`, not modelled).
    fn is_prey(g: &Fish) -> bool {
        g.stage == 0 && g.state_ac < 0 && !g.dead
    }

    /// Chase (`0x004efad0`): FindPrey, x steering every 5th tick, the jump
    /// off the floor, then the bite. Busy while there is prey.
    /// `guppycruncher.md#guppy-chase`. `static`.
    fn chase(&mut self, guppies: &[Fish], out: &mut GrubOut) -> bool {
        // FindPrey (`0x004ea840`): the first nearest by truncated
        // centre-to-centre offsets.
        let (px, py) = (self.x + 40.0, self.y + 40.0);
        let mut best = 100_000_000;
        let mut prey = None;
        for (i, g) in guppies.iter().enumerate() {
            if !Self::is_prey(g) {
                continue;
            }
            let dx = (f64::from(g.widget_x + 40) - px) as i32;
            let dy = (f64::from(g.widget_y + 40) - py) as i32;
            let d = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if d < best {
                best = d;
                prey = Some(i);
            }
        }
        // (best < 10000 sets `+0xf8` = 100: no effect, `+0xf6` is 0.)

        if self.chase_timer >= 5 {
            let Some(pi) = prey else { return false };
            self.chase_timer = 0;
            self.steer_x(px, guppies[pi].widget_x);
        }
        let Some(pi) = prey else { return false };

        // Jump: on the floor, with the prey above and in the 80 px column.
        let g = &guppies[pi];
        let (gx, gy) = (f64::from(g.widget_x), f64::from(g.widget_y));
        // The reach is 240 for prey taller than 80; guppies are 80 high.
        if py < gy + 160.0 && gy - 20.0 < py && px < gx + 80.0 && gx < px && self.y >= 355.0 {
            self.vy = -14.0;
        }

        self.bite(guppies, out);
        true
    }

    /// X steering toward the prey's widget x (`0x004efad0`): zones at
    /// +24/+36/+48 of the prey against `x + 40`. No y steering.
    fn steer_x(&mut self, fx: f64, prey_wx: i32) {
        let (near, mid, far) = (
            f64::from(prey_wx + 24),
            f64::from(prey_wx + 36),
            f64::from(prey_wx + 48),
        );
        if self.hunger <= 300 {
            // Hungry: only outside the zone, 1.5 up to ±4.
            if fx > far {
                if self.vx > -4.0 {
                    self.vx -= 1.5;
                }
            } else if fx < near {
                if self.vx < 4.0 {
                    self.vx += 1.5;
                }
            } else if fx > mid {
                if self.vx > -2.5 {
                    self.vx -= 0.8;
                }
            } else if fx < mid && self.vx < 2.5 {
                self.vx += 0.8;
            }
        } else if fx > far {
            if self.vx > -2.5 {
                self.vx -= 0.8;
            }
        } else if fx < near {
            if self.vx < 2.5 {
                self.vx += 0.8;
            }
        } else if fx > mid {
            if self.vx > -1.5 {
                self.vx -= 0.6;
            }
        } else if fx < mid && self.vx < 1.5 {
            self.vx += 0.6;
        }
    }

    /// Bite (`0x004ea9f0`): the first prey whose box holds the mouth
    /// (`x + 40`, `y + 40`). Eat box gx..gx+80 × gy+10..gy+70; with the
    /// mouth shut, the approach box gx..gx+80 × gy−20..gy+160 opens it.
    fn bite(&mut self, guppies: &[Fish], out: &mut GrubOut) {
        let (px, py) = (self.x + 40.0, self.y + 40.0);
        for (i, g) in guppies.iter().enumerate() {
            if g.state_ac >= 0 || g.dead {
                continue;
            }
            let (gx, gy) = (f64::from(g.widget_x), f64::from(g.widget_y));
            let in_x = px < gx + 80.0 && gx < px;
            if in_x && py < gy + 70.0 && gy + 10.0 < py && g.stage == 0 {
                self.eat();
                out.ate = Some(i);
                if self.mouth == 0 {
                    self.mouth = 12;
                }
                return;
            }
            if self.mouth == 0 && in_x && py < gy + 160.0 && gy - 20.0 < py && g.stage == 0 {
                self.mouth = 20;
                return;
            }
        }
    }

    /// Eat (slot 77 @ `0x004d7ca0`), the Guppycruncher's own part: fade
    /// recovery, hunger +1000 capped at 1400. The
    /// chomp and gore draws are the board's.
    fn eat(&mut self) {
        let was_hungry = self.hunger < 301 && self.fade == 0;
        self.hunger = (self.hunger + 1000).min(1400);
        if was_hungry && !(self.hunger < 301 && self.fade == 0) {
            self.fade_to_hungry = false;
            self.fade = 5;
        }
    }
}

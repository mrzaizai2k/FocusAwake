//! Decides when the user is away. Pure logic: ticks in, decision out.

/// Our own mouse nudge also resets the Windows idle clock, so remember when we did it.
#[derive(Default)]
pub struct Engine {
    seen: Option<u32>,
    last_real: u32,
    nudged: Option<u32>,
    pub away: bool,
}

pub struct Step {
    pub idle_ms: u32,
    pub nudge: bool,
}

/// Windows turns the display off after 5 minutes on this PC, so never nudge less often.
const MAX_NUDGE_GAP: u32 = 240_000;

impl Engine {
    /// `now` and `last_input` are GetTickCount values, which wrap around.
    pub fn step(&mut self, now: u32, last_input: u32, wait_ms: u32, allowed: bool) -> Step {
        if self.seen != Some(last_input) {
            self.seen = Some(last_input);
            let ours = self
                .nudged
                .is_some_and(|t| (-32..=64).contains(&(last_input.wrapping_sub(t) as i32)));
            if !ours {
                self.last_real = last_input;
            }
        }
        let idle_ms = now.wrapping_sub(self.last_real);
        // An input newer than `now` shows up as a huge value.
        let idle_ms = if idle_ms > u32::MAX / 2 { 0 } else { idle_ms };
        let was_away = self.away;
        self.away = allowed && idle_ms >= wait_ms;
        let due = self
            .nudged
            .is_none_or(|t| now.wrapping_sub(t) >= wait_ms.min(MAX_NUDGE_GAP));
        Step { idle_ms, nudge: self.away && (!was_away || due) }
    }

    pub fn nudged(&mut self, tick: u32) {
        self.nudged = Some(tick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const WAIT: u32 = 240_000;

    #[test]
    fn own_nudge_is_not_the_user() {
        let mut e = Engine::default();
        assert!(!e.step(1_000, 1_000, WAIT, true).nudge);
        assert!(!e.step(240_999, 1_000, WAIT, true).nudge && !e.away);
        assert!(e.step(241_000, 1_000, WAIT, true).nudge && e.away);
        e.nudged(241_000);
        // Windows now reports our nudge as the last input: still away.
        assert!(!e.step(242_000, 241_015, WAIT, true).nudge && e.away);
        assert!(e.step(481_000, 241_015, WAIT, true).nudge);
        e.nudged(481_000);
        // Real input ends it at once.
        e.step(483_000, 482_500, WAIT, true);
        assert!(!e.away);
    }

    #[test]
    fn respects_schedule_and_wraparound() {
        let mut e = Engine::default();
        assert!(!e.step(900_000, 0, WAIT, false).nudge && !e.away);
        let mut e = Engine::default();
        let last = u32::MAX - 100_000;
        e.step(last, last, WAIT, true);
        e.step(100_000, last, WAIT, true);
        assert!(!e.away);
        e.step(139_999, last, WAIT, true);
        assert!(e.away);
    }
}

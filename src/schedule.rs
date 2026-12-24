//! Weekly schedule. Same rules as Focus Awake 2.0: one time range for all days,
//! a shift may cross midnight and belongs to the day it starts on.

#[derive(Clone, Debug, PartialEq)]
pub struct Schedule {
    pub days: [bool; 7], // Monday first
    pub start: u32,      // minutes from midnight
    pub end: u32,
    pub pause: bool,
    pub from: u32,
    pub to: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Off,
    Work,
    Break,
}

const DAY: u32 = 1440;

fn span(a: u32, b: u32) -> u32 {
    (b + DAY - a) % DAY
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            days: [true, true, true, true, true, false, false],
            start: 480,
            end: 1020,
            pause: false,
            from: 720,
            to: 780,
        }
    }
}

impl Schedule {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.days.contains(&true) {
            return Err("Chọn ít nhất một ngày.");
        }
        let len = span(self.start, self.end);
        if len == 0 {
            return Err("Giờ bắt đầu và kết thúc phải khác nhau.");
        }
        let (a, b) = (span(self.start, self.from), span(self.start, self.to));
        if self.pause && (a >= b || b > len || (a == 0 && b == len)) {
            return Err("Giờ nghỉ phải nằm trong giờ làm.");
        }
        Ok(())
    }

    pub fn slot(&self, day: u32, minute: u32) -> Slot {
        let owner = if minute < self.start { (day + 6) % 7 } else { day };
        let age = span(self.start, minute);
        if !self.days[owner as usize] || age >= span(self.start, self.end) {
            return Slot::Off;
        }
        if self.pause && age >= span(self.start, self.from) && age < span(self.start, self.to) {
            return Slot::Break;
        }
        Slot::Work
    }

    /// Next moment work starts or stops, as (days ahead, weekday, minute).
    pub fn next_change(&self, day: u32, minute: u32) -> Option<(u32, u32, u32)> {
        let working = self.slot(day, minute) == Slot::Work;
        (1..=7 * DAY).find_map(|n| {
            let x = minute + n;
            let d = (day + x / DAY) % 7;
            ((self.slot(d, x % DAY) == Slot::Work) != working).then_some((x / DAY, d, x % DAY))
        })
    }
}

pub fn parse_clock(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    if h.is_empty() || h.len() > 2 || m.len() != 2 || !digits(h) || !digits(m) {
        return None;
    }
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

pub fn clock(m: u32) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekdays() {
        let s = Schedule::default();
        for d in 0..7 {
            for m in 0..DAY {
                let work = d < 5 && (480..1020).contains(&m);
                assert_eq!(s.slot(d, m) == Slot::Work, work);
            }
        }
        assert_eq!(s.next_change(4, 1020), Some((3, 0, 480)));
    }

    #[test]
    fn overnight_with_break() {
        let s = Schedule {
            days: [false, false, false, false, true, false, false],
            start: 1320, end: 360, pause: true, from: 1410, to: 30,
        };
        assert!(s.validate().is_ok());
        assert_eq!(s.slot(4, 1320), Slot::Work);
        assert_eq!(s.slot(4, 1410), Slot::Break);
        assert_eq!(s.slot(5, 29), Slot::Break);
        assert_eq!(s.slot(5, 30), Slot::Work);
        assert_eq!(s.slot(5, 360), Slot::Off);
    }

    #[test]
    fn clocks() {
        assert_eq!(parse_clock("8:05"), Some(485));
        for bad in ["24:00", "8:5", "", "8", "+8:00", "08:60"] {
            assert_eq!(parse_clock(bad), None);
        }
    }
}

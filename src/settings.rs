use crate::schedule::{clock, parse_clock, Schedule};
use std::{fs, path::PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub schedule: Schedule,
    pub always: bool,
    pub wait_min: u32,
    pub mouse: bool,
    pub display: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { schedule: Schedule::default(), always: false, wait_min: 4, mouse: true, display: true }
    }
}

fn local() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
}
pub fn dir() -> PathBuf {
    local().join("FocusAwake")
}

impl Settings {
    pub fn load() -> Self {
        if let Ok(t) = fs::read_to_string(dir().join("settings.ini")) {
            return Self::parse(&t, false);
        }
        // First run: take the schedule from version 2.0, leaving its file alone.
        let old = fs::read(local().join("FocusAwake-v2.ini")).unwrap_or_default();
        let text: String = if old.starts_with(&[0xff, 0xfe]) {
            let wide: Vec<u16> = old[2..].chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            String::from_utf16_lossy(&wide)
        } else {
            String::from_utf8_lossy(&old).into_owned()
        };
        Self::parse(&text, true)
    }

    fn parse(text: &str, v2: bool) -> Self {
        let mut s = Self::default();
        for (k, v) in text.lines().filter_map(|l| l.trim().split_once('=')) {
            let set = |dest: &mut u32| {
                if let Some(m) = parse_clock(v) {
                    *dest = m
                }
            };
            let bit = |i: usize| v.as_bytes().get(i) == Some(&b'1');
            match k {
                "Days" if v.len() == 7 => s.schedule.days = std::array::from_fn(bit),
                "Start" => set(&mut s.schedule.start),
                "End" => set(&mut s.schedule.end),
                "BreakStart" => set(&mut s.schedule.from),
                "BreakEnd" => set(&mut s.schedule.to),
                "Options" if v2 => {
                    s.schedule.pause = bit(0);
                    s.mouse = bit(1);
                }
                "Break" => s.schedule.pause = bit(0),
                "Mouse" => s.mouse = bit(0),
                "Display" => s.display = bit(0),
                "Always" => s.always = bit(0),
                "Wait" => s.wait_min = v.parse().unwrap_or(4).clamp(1, 30),
                _ => {}
            }
        }
        if s.schedule.validate().is_err() {
            s.schedule = Schedule::default();
        }
        s
    }

    fn text(&self) -> String {
        let (c, b) = (&self.schedule, |v: bool| v as u8);
        let days: String = c.days.iter().map(|d| if *d { '1' } else { '0' }).collect();
        format!(
            "Days={days}\nStart={}\nEnd={}\nBreak={}\nBreakStart={}\nBreakEnd={}\nAlways={}\nWait={}\nMouse={}\nDisplay={}\n",
            clock(c.start), clock(c.end), b(c.pause), clock(c.from), clock(c.to),
            b(self.always), self.wait_min, b(self.mouse), b(self.display)
        )
    }

    pub fn save(&self) -> std::io::Result<()> {
        fs::create_dir_all(dir())?;
        let tmp = dir().join("settings.tmp");
        fs::write(&tmp, self.text())?;
        fs::rename(tmp, dir().join("settings.ini"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_import() {
        let mut s = Settings { always: true, wait_min: 7, mouse: false, ..Default::default() };
        s.schedule.pause = true;
        assert_eq!(Settings::parse(&s.text(), false), s);
        let old = "[FocusAwake2]\r\nDays=1111110\r\nStart=09:15\r\nEnd=18:00\r\nMinutes=5\r\nOptions=0101\r\n";
        let v2 = Settings::parse(old, true);
        assert_eq!((v2.schedule.start, v2.schedule.days[5], v2.wait_min, v2.mouse, v2.display), (555, true, 4, true, true));
    }
}

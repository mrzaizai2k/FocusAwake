#![windows_subsystem = "windows"]
mod engine;
mod schedule;
mod settings;
mod win;

use engine::Engine;
use schedule::{clock, parse_clock, Slot};
use settings::Settings;
use slint::{CloseRequestResponse, ComponentHandle, Model, ModelRc, Timer, TimerMode, VecModel};
use std::{cell::RefCell, rc::Rc, time::Duration};

slint::include_modules!();

const DAYS: [&str; 7] = ["Thứ 2", "Thứ 3", "Thứ 4", "Thứ 5", "Thứ 6", "Thứ 7", "Chủ nhật"];

const TRAY_ON: &[u8] = include_bytes!("../assets/tray-on.png");
const TRAY_OFF: &[u8] = include_bytes!("../assets/tray-off.png");

struct App {
    ui: MainWindow,
    tray: Tray,
    engine: Engine,
    set: Settings,
    off: bool,
    request: Option<bool>, // current wake request, with its display flag
    snapshot: Option<bool>, // icon state last stored for third-party menu bars
}

impl App {
    fn mode(&self) -> i32 {
        if self.off { 2 } else { self.set.always as i32 }
    }

    fn tick(&mut self) {
        if self.ui.window().is_minimized() {
            self.ui.window().set_minimized(false);
            let _ = self.ui.hide();
        }
        let (day, minute) = win::local_time();
        let slot = self.set.schedule.slot(day, minute);
        let allowed = !self.off && (self.set.always || slot == Slot::Work);
        // Read the input tick first so it is never newer than `now`.
        let last = win::last_input();
        let now = win::tick();
        let step = self.engine.step(now, last.unwrap_or(now), self.set.wait_min * 60_000, allowed);
        let away = self.engine.away;
        let want = away.then_some(self.set.display);
        if want != self.request {
            win::keep_awake(away, self.set.display);
            self.request = want;
        }
        if step.nudge && self.set.mouse {
            win::nudge();
            self.engine.nudged(win::tick());
        }

        let (state, headline) = match (self.off, allowed, away) {
            (true, ..) => (0, "Đang tắt"),
            (_, false, _) if slot == Slot::Break => (1, "Đang giờ nghỉ"),
            (_, false, _) => (1, "Ngoài giờ làm"),
            (_, _, false) => (2, "Sẵn sàng"),
            _ => (3, "Đang giữ máy thức"),
        };
        let on = state >= 2;
        self.tray.set_on(on);
        if self.snapshot != Some(on) && win::set_tray_snapshot(if on { TRAY_ON } else { TRAY_OFF }) {
            self.snapshot = Some(on);
        }
        self.tray.set_status(headline.into());
        self.tray.set_mode(self.mode());
        if !self.ui.window().is_visible() {
            return;
        }
        let next = self.set.schedule.next_change(day, minute).map(|(ahead, d, m)| match ahead {
            0 => clock(m),
            1 => format!("{} ngày mai", clock(m)),
            _ => format!("{} {}", clock(m), DAYS[d as usize]),
        });
        let next = next.unwrap_or_default();
        let until = if self.set.always { String::new() } else { format!("\nHết giờ lúc {next}.") };
        let detail = match state {
            0 => "Tự bật lại theo cài đặt ở lần mở máy sau.".into(),
            1 => format!("Chạy lại lúc {next}."),
            2 => format!("Kích hoạt khi bạn rời máy {} phút.{until}", self.set.wait_min),
            _ => format!("Bạn đã rời máy {} phút.{until}", step.idle_ms / 60_000),
        };
        self.ui.set_state(state);
        self.ui.set_headline(headline.into());
        self.ui.set_detail(detail.into());
        self.ui.set_mode(self.mode());
    }

    fn fill(&self) {
        let (u, c) = (&self.ui, &self.set.schedule);
        u.set_days(ModelRc::new(VecModel::from(c.days.to_vec())));
        u.set_start(clock(c.start).into());
        u.set_end(clock(c.end).into());
        u.set_pause(c.pause);
        u.set_from(clock(c.from).into());
        u.set_to(clock(c.to).into());
        u.set_wait(self.set.wait_min as i32);
        u.set_mouse(self.set.mouse);
        u.set_display(self.set.display);
        u.set_autostart(win::autostart());
        self.warn();
    }

    fn warn(&self) {
        let limit = win::display_timeout();
        let late = limit > 0 && self.set.wait_min * 60 >= limit;
        let text = if late { format!("Windows tắt màn hình sau {} phút, nên chọn ít hơn", limit / 60) } else { String::new() };
        self.ui.set_wait_warning(text.into());
    }

    /// Reads the form. A valid form is applied and saved, otherwise the old schedule stays.
    fn changed(&mut self) {
        let u = &self.ui;
        self.set.wait_min = u.get_wait().clamp(1, 30) as u32;
        self.set.mouse = u.get_mouse();
        self.set.display = u.get_display();

        let mut c = self.set.schedule.clone();
        for (i, d) in u.get_days().iter().take(7).enumerate() {
            c.days[i] = d;
        }
        c.pause = u.get_pause();
        let shift = parse_clock(&u.get_start()).zip(parse_clock(&u.get_end()));
        let rest = parse_clock(&u.get_from()).zip(parse_clock(&u.get_to()));
        if let Some((a, b)) = shift {
            (c.start, c.end) = (a, b);
        }
        if let Some((a, b)) = rest {
            (c.from, c.to) = (a, b);
        }
        let bad_break = c.pause && rest.is_none();
        let mut error = if shift.is_none() || bad_break { "Nhập giờ dạng 08:30." } else { "" };
        if error.is_empty() {
            match c.validate() {
                Ok(()) => self.set.schedule = c.clone(),
                Err(e) => error = e,
            }
        }
        u.set_bad_shift(shift.is_none() || c.start == c.end);
        u.set_bad_break(bad_break || error.starts_with("Giờ nghỉ"));
        u.set_error(error.into());
        self.save();
        self.warn();
        self.tick();
    }

    fn save(&self) {
        if self.set.save().is_err() {
            self.ui.set_error("Không lưu được cài đặt.".into());
        }
    }

    fn set_mode(&mut self, m: i32) {
        self.off = m == 2;
        if !self.off {
            self.set.always = m == 1;
            self.save();
        }
        self.tick();
    }
}

thread_local!(static APP: RefCell<Option<Rc<RefCell<App>>>> = const { RefCell::new(None) });

fn with(f: impl FnOnce(&mut App)) {
    let app = APP.with(|a| a.borrow().clone());
    // Setting a property can call back into us; skipping the nested call is fine.
    if let Some(app) = app
        && let Ok(mut app) = app.try_borrow_mut()
    {
        f(&mut app);
    }
}

fn open() {
    with(|a| {
        a.fill();
        a.ui.set_error("".into());
        a.ui.set_bad_shift(false);
        a.ui.set_bad_break(false);
        let _ = a.ui.show();
        a.tick();
    });
    win::bring_to_front();
}

fn main() -> Result<(), slint::PlatformError> {
    let hidden = std::env::args().any(|a| a == "--hidden");
    let first = win::single_instance(!hidden, || {
        let _ = slint::invoke_from_event_loop(open);
    });
    if !first {
        return Ok(());
    }
    let (ui, tray) = (MainWindow::new()?, Tray::new()?);
    ui.window().on_close_requested(|| CloseRequestResponse::HideWindow);
    ui.on_changed(|| with(App::changed));
    ui.on_set_mode(|m| with(|a| a.set_mode(m)));
    ui.on_set_autostart(|on| {
        with(|a| {
            if win::set_autostart(on).is_err() {
                a.ui.set_error("Không đổi được mục khởi động cùng Windows.".into());
            }
            a.ui.set_autostart(win::autostart());
        })
    });
    tray.on_open(open);
    tray.on_set_mode(|m| with(|a| a.set_mode(m)));
    tray.on_quit(|| {
        let _ = slint::quit_event_loop();
    });
    tray.show()?;

    let app = App { ui, tray, engine: Engine::default(), set: Settings::load(), off: false, request: None, snapshot: None };
    APP.with(|a| *a.borrow_mut() = Some(Rc::new(RefCell::new(app))));
    with(App::tick);
    if !hidden {
        open();
    }
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_secs(1), || with(App::tick));
    slint::run_event_loop_until_quit()?;
    win::keep_awake(false, false);
    Ok(())
}

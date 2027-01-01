//! A wall clock, independent of the world's ticks and offline deadlines.
//! Read local civil time afresh even on a paused frame or after suspend.
use super::*;

#[cfg(windows)]
fn local_time() -> Option<(u8, u8)> {
    use windows_sys::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};
    let mut time = SYSTEMTIME::default();
    // SAFETY: the OS writes the supplied SYSTEMTIME and retains no pointer.
    unsafe { GetLocalTime(&mut time) };
    Some((time.wHour as u8, time.wMinute as u8))
}

#[cfg(unix)]
fn local_time() -> Option<(u8, u8)> {
    let now: libc::time_t = crate::desktop::clock().try_into().ok()?;
    let mut time = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: both pointers live through the call. localtime_r initializes
    // our private struct on success, without using the shared localtime buffer.
    unsafe {
        if libc::localtime_r(&now, time.as_mut_ptr()).is_null() {
            return None;
        }
        let t = time.assume_init();
        Some((t.tm_hour as u8, t.tm_min as u8))
    }
}

#[cfg(not(any(windows, unix)))]
fn local_time() -> Option<(u8, u8)> {
    None
}

fn dial(hour: u8, minute: u8) -> (bool, String) {
    let day = (6..18).contains(&hour);
    let suffix = if hour < 12 { "AM" } else { "PM" };
    (
        day,
        format!("{}:{minute:02} {suffix}", (hour + 11) % 12 + 1),
    )
}

pub(super) fn draw(u: &Pad, s: &Play) {
    let Some((hour, minute)) = s.proof_clock.or_else(local_time) else {
        return;
    };
    let (day, time) = dial(hour, minute);
    let field = s.panel == Panel::World && s.game.expedition.is_some();
    // Keep expedition elapsed time, speed and the real clock apart.
    let (x, y) = if field {
        (u.right_edge() - 151., 607.)
    } else {
        (608., u.viewport.top() + 16.)
    };
    let color = if day {
        GOLD
    } else {
        Ink::from_rgb(178, 202, 255)
    };
    let bg = Ink::from_rgb(11, 18, 33);
    u.grad(rect(x, y - 14., 151., 28.), [bg; 4], 6.);
    u.line(x + 7., y + 14., x + 144., y + 14., alpha(color, 184), 1.);
    let cx = x + 16.;
    if day {
        u.dot(cx, y, 4.6, color);
        for i in 0..8 {
            let (dy, dx) = (std::f32::consts::FRAC_PI_4 * i as f32).sin_cos();
            u.line(
                cx + dx * 6.7,
                y + dy * 6.7,
                cx + dx * 9.,
                y + dy * 9.,
                color,
                1.35,
            );
        }
    } else {
        u.dot(cx - 0.6, y, 7.9, color);
        u.dot(cx + 2.6, y - 3.1, 6.6, bg);
        u.gem(cx + 5., y - 4., 2.25, WHITE);
    }
    u.text(x + 31., y, 73., &time, SANS, 16., WHITE, LEFT);
    u.text(
        x + 144.,
        y,
        41.,
        if day { "DAY" } else { "NIGHT" },
        LABEL,
        13.,
        color,
        RIGHT,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_dial_rolls_over_on_both_edges_and_after_sleep() {
        for (h, m, day, text) in [
            (0, 0, false, "12:00 AM"),
            (5, 59, false, "5:59 AM"),
            (6, 0, true, "6:00 AM"),
            (12, 0, true, "12:00 PM"),
            (17, 59, true, "5:59 PM"),
            (18, 0, false, "6:00 PM"),
            (23, 59, false, "11:59 PM"),
            (9, 14, true, "9:14 AM"),
        ] {
            assert_eq!(dial(h, m), (day, text.into()));
        }
        for h in 0..24 {
            for m in 0..60 {
                let (day, reading) = dial(h, m);
                assert_eq!(day, (360..1080).contains(&(h as i32 * 60 + m as i32)));
                assert!(reading.len() <= 8);
            }
        }
    }
    #[cfg(any(windows, unix))]
    #[test]
    fn reads_the_operating_system_during_the_test() {
        let (h, m) = local_time().expect("local wall clock");
        assert!(h < 24 && m < 60);
        println!("OS {h:02}:{m:02}  {:?}", dial(h, m));
    }
}

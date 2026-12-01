//! Times as Big Picture says them: a session's day ("Hoy", "Ayer", "28
//! nov"), how long it lasted ("1 h 12 min"), and the local time of a
//! moment kept in seconds since 1970.

use crate::gui::i18n::tr;

/// A moment on the PC's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Local {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

/// The months as Big Picture shortens them (through `tr`).
const MONTHS: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

/// Days from 1970-01-01 to a date (H. Hinnant's civil-day count).
fn days(year: i32, month: u32, day: u32) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let of_era = y - era * 400;
    let m = i64::from(month);
    let of_year = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(day) - 1;
    let of_cycle = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_cycle - 719_468
}

/// The date `days` after 1970-01-01, and its time `secs` into the day.
fn civil(days: i64, secs: u64) -> Local {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let of_cycle = z - era * 146_097;
    let of_era = (of_cycle - of_cycle / 1_460 + of_cycle / 36_524 - of_cycle / 146_096) / 365;
    let of_year = of_cycle - (365 * of_era + of_era / 4 - of_era / 100);
    let mp = (5 * of_year + 2) / 153;
    let day = (of_year - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = (of_era + era * 400 + i64::from(month <= 2)) as i32;
    Local {
        year,
        month,
        day,
        hour: (secs / 3600) as u32,
        minute: (secs % 3600 / 60) as u32,
        second: (secs % 60) as u32,
    }
}

/// The day of `when` as seen on `today`: "Hoy", "Ayer", "28 nov", or with
/// its year when it is another.
pub fn day_label(when: Local, today: Local) -> String {
    match days(today.year, today.month, today.day) - days(when.year, when.month, when.day) {
        0 => tr("Hoy").to_owned(),
        1 => tr("Ayer").to_owned(),
        _ => {
            let month = tr(MONTHS[(when.month.clamp(1, 12) - 1) as usize]);
            if when.year == today.year {
                format!("{} {month}", when.day)
            } else {
                format!("{} {month} {}", when.day, when.year)
            }
        }
    }
}

/// How long `secs` is: "40 min", "1 h 12 min", "3 h".
pub fn duration_label(secs: u64) -> String {
    let minutes = secs / 60;
    match (minutes / 60, minutes % 60) {
        (0, 0) => tr("Menos de 1 min").to_owned(),
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// The PC's local time of `secs` since 1970.
#[cfg(windows)]
pub fn local(secs: u64) -> Local {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    // Windows counts 100 ns steps since 1601.
    let ticks = (secs + 11_644_473_600) * 10_000_000;
    let file = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    // SAFETY: plain structures the calls fill in.
    let (mut utc, mut here): (SYSTEMTIME, SYSTEMTIME) =
        unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
    // SAFETY: valid in and out pointers; a null zone is the PC's own.
    let converted = unsafe {
        FileTimeToSystemTime(&file, &mut utc) != 0
            && SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut here) != 0
    };
    if !converted {
        return civil((secs / 86_400) as i64, secs % 86_400);
    }
    Local {
        year: i32::from(here.wYear),
        month: u32::from(here.wMonth),
        day: u32::from(here.wDay),
        hour: u32::from(here.wHour),
        minute: u32::from(here.wMinute),
        second: u32::from(here.wSecond),
    }
}

#[cfg(not(windows))]
pub fn local(secs: u64) -> Local {
    civil((secs / 86_400) as i64, secs % 86_400)
}

/// Now, on the PC's clock.
pub fn now() -> Local {
    local(super::now_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u32, day: u32) -> Local {
        Local {
            year,
            month,
            day,
            hour: 12,
            minute: 0,
            second: 0,
        }
    }

    #[test]
    fn days_are_today_yesterday_or_a_date() {
        let today = day(2026, 12, 1);
        assert_eq!(day_label(day(2026, 12, 1), today), "Hoy");
        assert_eq!(day_label(day(2026, 11, 30), today), "Ayer");
        assert_eq!(day_label(day(2026, 11, 28), today), "28 nov");
        assert_eq!(day_label(day(2025, 11, 30), today), "30 nov 2025");
        // Across a year: 31 Dec is yesterday on 1 Jan.
        assert_eq!(day_label(day(2026, 12, 31), day(2027, 1, 1)), "Ayer");
    }

    #[test]
    fn durations_read_in_hours_and_minutes() {
        assert_eq!(duration_label(30), "Menos de 1 min");
        assert_eq!(duration_label(40 * 60), "40 min");
        assert_eq!(duration_label(72 * 60), "1 h 12 min");
        assert_eq!(duration_label(3 * 3600), "3 h");
    }

    #[test]
    fn a_moment_has_a_local_date() {
        // 2026-12-01 12:00 UTC is the 1st or the 2nd of December anywhere.
        let noon = local(1_796_126_400);
        assert_eq!((noon.year, noon.month), (2026, 12));
        assert!(noon.day == 1 || noon.day == 2, "{noon:?}");
    }
}

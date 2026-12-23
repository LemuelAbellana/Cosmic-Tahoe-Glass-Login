use cosmic::Task;
use icu::datetime::input::DateTime;
use icu::datetime::options::TimePrecision;
use icu::datetime::{DateTimeFormatter, DateTimeFormatterPreferences, fieldsets};
use icu::locale::Locale;
use icu::locale::preferences::extensions::unicode::keywords::HourCycle;
use jiff::tz::TimeZone;
use jiff_icu::ConvertFrom;
use std::time::Duration;
use tokio::time;

use crate::platform::time::*;

#[derive(Debug, Clone)]
pub struct Time {
    locale: Locale,
    timezone: Option<TimeZone>,
    now: jiff::Zoned,
}

impl Time {
    pub fn new() -> Self {
        fn get_local() -> Locale {
            for var in ["LC_TIME", "LC_ALL", "LANG"] {
                if let Ok(locale_str) = std::env::var(var) {
                    let cleaned_locale = locale_str
                        .split('.')
                        .next()
                        .unwrap_or(&locale_str)
                        .replace('_', "-");

                    if let Ok(locale) = Locale::try_from_str(&cleaned_locale) {
                        return locale;
                    }

                    // Try language-only fallback (e.g., "en" from "en-US")
                    if let Some(lang) = cleaned_locale.split('-').next()
                        && let Ok(locale) = Locale::try_from_str(lang)
                    {
                        return locale;
                    }
                }
            }
            tracing::warn!("No valid locale found in environment, using fallback");
            Locale::try_from_str("en-US").expect("Failed to parse fallback locale 'en-US'")
        }

        let locale = get_local();
        let now = jiff::Zoned::now();

        Self {
            locale,
            timezone: None,
            now,
        }
    }

    pub fn set_tz(&mut self, tz: TimeZone) {
        self.timezone = Some(tz);
        self.tick();
    }

    pub fn tick(&mut self) {
        self.now = self
            .timezone
            .as_ref()
            .map(|tz| jiff::Timestamp::now().to_zoned(tz.clone()))
            .unwrap_or_else(jiff::Zoned::now);
    }

    pub fn format_date(&self) -> String {
        let prefs = DateTimeFormatterPreferences::from(&self.locale);
        let dtf = DateTimeFormatter::try_new(prefs, fieldsets::MDE::long()).unwrap();
        dtf.format(&DateTime::convert_from(self.now.datetime()))
            .to_string()
    }

    pub fn format_time(&self, military_time: bool) -> String {
        if !military_time {
            // Without the day period (AM/PM), which is too wide next to the large digits
            return self.now.strftime("%-I:%M").to_string();
        }

        let mut prefs = DateTimeFormatterPreferences::from(&self.locale);
        prefs.hour_cycle = Some(HourCycle::H23);
        let dtf = DateTimeFormatter::try_new(
            prefs,
            fieldsets::T::medium().with_time_precision(TimePrecision::Minute),
        )
        .unwrap();
        dtf.format(&DateTime::convert_from(self.now.datetime()))
            .to_string()
    }
}

pub fn tz_updates() -> Task<TimeZone> {
    Task::stream(async_fn_stream::fn_stream(|emitter| async move {
        loop {
            if let Err(err) = tz_stream(&emitter).await {
                tracing::error!("{err:?}");
            }
            _ = time::sleep(Duration::from_secs(60)).await;
        }
    }))
}

pub fn tick() -> Task<()> {
    Task::stream(async_fn_stream::fn_stream(|emitter| async move {
        let mut timer = time::interval(time::Duration::from_secs(60));
        timer.set_missed_tick_behavior(time::MissedTickBehavior::Skip);

        emitter.emit(()).await;
        loop {
            timer.tick().await;
            emitter.emit(()).await;

            // Calculate a delta if we're ticking per minute to keep ticks stable
            // Based on i3status-rust
            let current = jiff::Zoned::now().second() as u64 % 60;
            if current != 0 {
                timer.reset_after(time::Duration::from_secs(60 - current));
            }
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::Time;

    #[test]
    fn twelve_hour_time_has_no_day_period() {
        let time = |now: &str| Time {
            locale: "en-US".parse().unwrap(),
            timezone: None,
            now: now.parse().unwrap(),
        };

        assert_eq!(time("2026-01-01T00:05[UTC]").format_time(false), "12:05");
        assert_eq!(time("2026-01-01T15:45[UTC]").format_time(false), "3:45");
        assert_eq!(time("2026-01-01T15:45[UTC]").format_time(true), "15:45");
    }
}

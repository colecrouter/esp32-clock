use alloc::vec::Vec;
use esp_println::println;
use jiff::{Timestamp, tz::TimeZone};
use solar_positioning::{
    Horizon, HorizonState, Location, SolarEvents as SolarEventsCalculator, delta_t,
};

#[derive(Debug)]
enum Error {
    TimestampOutOfRange(core::num::TryFromIntError),
    TimestampConversion(jiff::Error),
    DeltaTEstimation(solar_positioning::Error),
    SolarEventsCalculation(solar_positioning::Error),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TimestampOutOfRange(error) => write!(f, "timestamp out of range: {error}"),
            Self::TimestampConversion(error) => write!(f, "invalid timestamp: {error}"),
            Self::DeltaTEstimation(error) => write!(f, "Delta-T estimation failed: {error}"),
            Self::SolarEventsCalculation(error) => {
                write!(f, "solar event calculation failed: {error}")
            }
        }
    }
}

/// Horizon states and crossings for a UTC day, used to determine display brightness.
#[derive(Debug, Default)]
pub struct SolarEvents {
    horizons_at_start: [bool; 4],
    crossings: Vec<(u64, usize, bool)>,
}

impl SolarEvents {
    /// Brightness in sixteenths for a timestamp within this UTC day.
    /// Night / astronomical / nautical / civil twilight / daylight: 1 / 2 / 4 / 8 / 16.
    pub fn brightness_at(&self, timestamp_ms: u64) -> u8 {
        let mut above = self.horizons_at_start;
        for &(time, horizon, rising) in &self.crossings {
            if time > timestamp_ms {
                break;
            }
            above[horizon] = rising;
        }
        above.iter().rposition(|&state| state).map_or(1, |i| 2 << i)
    }
}

fn calculate_solar_events(
    timestamp_ms: u64,
    lat_deg: f64,
    lon_deg: f64,
) -> Result<SolarEvents, Error> {
    let timestamp_ms = i64::try_from(timestamp_ms).map_err(Error::TimestampOutOfRange)?;
    let timestamp =
        Timestamp::from_millisecond(timestamp_ms).map_err(Error::TimestampConversion)?;
    let date = timestamp.to_zoned_datetime(TimeZone::UTC).date();
    let delta_t = delta_t::estimate_from_date(date.year().into(), date.month() as u32)
        .map_err(Error::DeltaTEstimation)?;

    let location = Location {
        latitude: lat_deg,
        longitude: lon_deg,
    };
    let calculator = SolarEventsCalculator::new();
    let mut events = SolarEvents::default();
    let to_millis = |time: &jiff::ZonedDateTime| {
        u64::try_from(time.timestamp().as_millisecond()).map_err(Error::TimestampOutOfRange)
    };

    for (index, horizon) in [
        Horizon::AstronomicalTwilight,
        Horizon::NauticalTwilight,
        Horizon::CivilTwilight,
        Horizon::SunriseSunset,
    ]
    .into_iter()
    .enumerate()
    {
        let horizon_events = calculator
            .for_date(date, &TimeZone::UTC, location, delta_t, horizon)
            .map_err(Error::SolarEventsCalculation)?;

        events.horizons_at_start[index] = horizon_events.state_at_start != HorizonState::Below;
        for (times, rising) in [(&horizon_events.rises, true), (&horizon_events.sets, false)] {
            for time in times {
                events.crossings.push((to_millis(time)?, index, rising));
            }
        }
    }
    events.crossings.sort_unstable_by_key(|&(time, _, _)| time);

    Ok(events)
}

/// Calculates events for the UTC day containing `timestamp_ms` (Unix milliseconds).
/// Delta-T is estimated from the date. Calculation failures are logged and return `None`.
pub fn get_solar_events(lat: f64, lon: f64, timestamp_ms: u64) -> Option<SolarEvents> {
    match calculate_solar_events(timestamp_ms, lat, lon) {
        Ok(events) => Some(events),
        Err(error) => {
            println!("Failed to calculate solar events: {error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn millis(timestamp: &str) -> u64 {
        timestamp.parse::<Timestamp>().unwrap().as_millisecond() as u64
    }

    #[test]
    fn brightness_steps_at_each_twilight_crossing() {
        let events = calculate_solar_events(millis("2026-03-20T12:00:00Z"), 0.0, 0.0).unwrap();
        for (horizon, rising, before, after) in [
            (0, true, 1, 2),
            (1, true, 2, 4),
            (2, true, 4, 8),
            (3, true, 8, 16),
            (3, false, 16, 8),
            (2, false, 8, 4),
            (1, false, 4, 2),
            (0, false, 2, 1),
        ] {
            let &(time, _, _) = events
                .crossings
                .iter()
                .find(|&&(_, index, rise)| index == horizon && rise == rising)
                .unwrap();
            assert_eq!(events.brightness_at(time - 1), before);
            assert_eq!(events.brightness_at(time), after);
        }
    }

    #[test]
    fn utc_midnight_does_not_reset_daylight_to_night() {
        let midnight = millis("2026-06-21T00:00:00Z");
        let previous = calculate_solar_events(midnight - 1, 50.45, -104.62).unwrap();
        let current = calculate_solar_events(midnight, 50.45, -104.62).unwrap();
        assert_eq!(previous.brightness_at(midnight - 1), 16);
        assert_eq!(current.brightness_at(midnight), 16);
        assert_eq!(current.brightness_at(millis("2026-06-21T06:00:00Z")), 2);
        assert_eq!(current.brightness_at(millis("2026-06-21T18:00:00Z")), 16);
    }

    #[test]
    fn polar_day_and_night_work_without_sunrise_or_sunset() {
        for (timestamp, expected) in [("2026-06-21T12:00:00Z", 16), ("2026-12-21T12:00:00Z", 1)] {
            let now = millis(timestamp);
            let events = calculate_solar_events(now, 89.0, 0.0).unwrap();
            assert!(!events.crossings.iter().any(|&(_, horizon, _)| horizon == 3));
            assert_eq!(events.brightness_at(now), expected);
        }
    }
}

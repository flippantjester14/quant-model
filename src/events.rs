//! Scoring alarms against a user-supplied list of market events.

use std::error::Error;
use std::path::Path;

use crate::data::day_number;
use crate::{episodes, Signal, RULES};

/// Calendar days around an event.
const HORIZON: i64 = 90;

pub struct Event {
    name: String,
    date: String,
    day: i64,
}

/// Load `name,date` with `YYYY-MM-DD` dates.
pub fn load(path: &Path) -> Result<Vec<Event>, Box<dyn Error>> {
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_path(path)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    if reader.headers()?.iter().ne(["name", "date"]) {
        return Err("events file must have the header: name,date".into());
    }
    let mut events = Vec::new();
    for record in reader.records() {
        let record = record?;
        let date = record[1].to_owned();
        let day = day_number(&date)
            .ok_or_else(|| format!("event date must be YYYY-MM-DD, got '{date}'"))?;
        events.push(Event {
            name: record[0].to_owned(),
            date,
            day,
        });
    }
    if events.is_empty() {
        return Err("events file has no events".into());
    }
    Ok(events)
}

/// Position of the first alarm day in the [`HORIZON`] days before `event`.
fn first_before(days: &[i64], alarms: &[bool], event: i64) -> Option<usize> {
    (0..days.len()).find(|&i| alarms[i] && (event - HORIZON..event).contains(&days[i]))
}

fn near_an_event(day: i64, events: &[i64]) -> bool {
    events.iter().any(|e| (day - e).abs() <= HORIZON)
}

/// Episodes that start more than [`HORIZON`] days from every event.
fn false_episodes(days: &[i64], alarms: &[bool], events: &[i64]) -> usize {
    episodes(alarms.iter().copied())
        .iter()
        .filter(|run| !near_an_event(days[*run.start()], events))
        .count()
}

/// Print the event report. `signals` must hold only days that have z-scores.
pub fn report(events: &[Event], signals: &[Signal]) -> Result<(), Box<dyn Error>> {
    let days = signals
        .iter()
        .map(|s| {
            day_number(&s.date)
                .ok_or_else(|| format!("--events needs YYYY-MM-DD dates, got '{}'", s.date))
        })
        .collect::<Result<Vec<i64>, _>>()?;
    let (Some(&start), Some(&end)) = (days.first(), days.last()) else {
        return Err("no days with z-scores to compare with the events".into());
    };
    let flags: Vec<Vec<bool>> = RULES
        .iter()
        .map(|&rule| signals.iter().map(|s| s.alarms[rule as usize]).collect())
        .collect();

    println!("\nevents: first alarm in the {HORIZON} calendar days before each");
    for event in events {
        println!("\n{} ({})", event.name, event.date);
        let before = event.day - HORIZON..event.day;
        if !days.iter().any(|d| before.contains(d)) {
            println!("  not evaluated: no z-scored days in the {HORIZON} days before it");
            continue;
        }
        // A few days of slack for weekends and holidays.
        if start > before.start + 5 || end < event.day - 5 {
            println!("  partial: z-scored data does not cover all {HORIZON} days");
        }
        for (rule, alarms) in RULES.iter().zip(&flags) {
            let text = match first_before(&days, alarms, event.day) {
                None => "no alarm".to_owned(),
                Some(i) => {
                    let carried = i > 0 && alarms[i - 1] && days[i - 1] < before.start;
                    format!(
                        "{} ({} days before){}",
                        signals[i].date,
                        event.day - days[i],
                        if carried {
                            ", already on when the period began"
                        } else {
                            ""
                        }
                    )
                }
            };
            println!("  {:<16} {text}", rule.name());
        }
    }

    let event_days: Vec<i64> = events.iter().map(|e| e.day).collect();
    let quiet = days
        .iter()
        .filter(|&&d| !near_an_event(d, &event_days))
        .count();
    println!(
        "\nfalse-alarm episodes (starting more than {HORIZON} days from every event; \
         {quiet} such trading days)"
    );
    for (rule, alarms) in RULES.iter().zip(&flags) {
        println!(
            "  {:<16} {}",
            rule.name(),
            false_episodes(&days, alarms, &event_days)
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizon_boundaries() {
        let days = [9, 10, 99, 100, 190, 191];
        // Event on day 100: days 10..=99 are "before", the event day is not.
        assert_eq!(first_before(&days, &[true; 6], 100), Some(1));
        let only_event_day = [false, false, false, true, false, false];
        assert_eq!(first_before(&days, &only_event_day, 100), None);
        // One-day episodes: only days 9 and 191 are more than 90 from day 100.
        for (i, expected) in [(0, 1), (1, 0), (4, 0), (5, 1)] {
            let mut alarms = [false; 6];
            alarms[i] = true;
            assert_eq!(false_episodes(&days, &alarms, &[100]), expected, "day {i}");
        }
    }
}

//! Bounded, per-world natural animal birth observations. This state does
//! not feed back into simulation decisions or consume random numbers.
use super::{climate, Species};

const DAYS: usize = 28;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct BirthObservation {
    since: u32,
    // Store the day key so sparse sampling never reports stale ring slots.
    rows: [Option<(u32, [u32; 2])>; DAYS],
}

impl BirthObservation {
    pub(super) fn reset(&mut self, ticks: u32) {
        *self = Self { since: ticks, ..Self::default() };
    }

    pub(super) fn record(&mut self, ticks: u32, species: Species) {
        let column = match species {
            Species::Mite => 0,
            Species::Predator => 1,
            _ => return,
        };
        if ticks < self.since {
            self.reset(ticks);
        }
        let day = climate::calendar_day(ticks) as u32;
        let row = &mut self.rows[day as usize % DAYS];
        if row.as_ref().map(|r| r.0) != Some(day) {
            *row = Some((day, [0; 2]));
        }
        if let Some((_, counts)) = row {
            counts[column] = counts[column].saturating_add(1);
        }
    }

    pub(super) fn decode(input: &[u32], ticks: u32) -> Option<Self> {
        let since = *input.first()?;
        if since > ticks { return None; }
        let last = climate::calendar_day(ticks) as u32;
        let first = (climate::calendar_day(since) as u32).max(last.saturating_sub(DAYS as u32 - 1));
        if input.len() != 1 + 3 * (last - first + 1) as usize { return None; }
        let mut next = Self { since, ..Self::default() };
        for (day, row) in (first..=last).zip(input[1..].chunks_exact(3)) {
            if row[0] != day { return None; }
            next.rows[day as usize % DAYS] = Some((day, [row[1], row[2]]));
        }
        Some(next)
    }

    // Checkpoint: [first observed tick, day, mite, predator, ...].
    // The first and current days can be partial. No dates before observation
    // began are emitted, and days with no births are zero only in that window.
    pub(super) fn export(&self, ticks: u32) -> Vec<u32> {
        let since = self.since.min(ticks);
        let last = climate::calendar_day(ticks) as u32;
        let first = (climate::calendar_day(since) as u32).max(last.saturating_sub(DAYS as u32 - 1));
        let mut out = Vec::with_capacity(1 + 3 * (last - first + 1) as usize);
        out.push(since);
        for day in first..=last {
            let counts = self.rows[day as usize % DAYS]
                .filter(|r| r.0 == day)
                .map_or([0; 2], |r| r.1);
            out.extend([day, counts[0], counts[1]]);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_observed_days_and_no_stale_slots() {
        let mut events = BirthObservation::default();
        let d = climate::DAY_TICKS;
        events.reset(d / 2 - 1);
        events.record(d / 2 - 1, Species::Mite);
        events.record(d / 2, Species::Predator);
        events.record(d / 2, Species::Plant);
        assert_eq!(events.export(d / 2), vec![d / 2 - 1, 0, 1, 0, 1, 0, 1]);
        let checkpoint = events.export(d / 2);
        let decoded = BirthObservation::decode(&checkpoint, d / 2).unwrap();
        assert_eq!(decoded.export(d / 2), checkpoint);
        assert!(BirthObservation::decode(&checkpoint, d / 2 - 1).is_none());
        assert!(BirthObservation::decode(&[0, 0, 1, 0, 2, 0, 1], d / 2).is_none());
        assert!(BirthObservation::decode(&[d, 1, 0, 0], d - 1).is_none());
        let result = events.export(d * DAYS as u32);
        assert_eq!(result.len(), 1 + 3 * DAYS);
        assert_eq!(&result[1..4], &[1, 0, 1]);
        assert_eq!(&result[result.len()-3..], &[DAYS as u32, 0, 0]);
        let newest = events.export(d * (DAYS as u32 + 1));
        assert!(newest[1..].chunks_exact(3).all(|r| r[1..] == [0, 0]));
    }
}

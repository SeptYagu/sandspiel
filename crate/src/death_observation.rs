//! Only deaths with an explicit cause in the animal update are tracked.
//! Coverage is separate from births, so v259 does not imply earlier deaths
//! were measured. This readout does not participate in gameplay decisions.
use std::convert::TryInto;
use super::{climate, lifecycle::Outcome, Species};

const DAYS: usize = 28;
const WIDTH: usize = 10;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct DeathObservation {
    since: u32,
    rows: [Option<(u32, [u32; WIDTH])>; DAYS],
}

impl DeathObservation {
    pub(super) fn reset(&mut self, ticks: u32) {
        *self = Self { since: ticks, ..Self::default() };
    }

    pub(super) fn record(&mut self, ticks: u32, species: Species, cause: Outcome) {
        let offset = match species {
            Species::Mite => 0,
            Species::Predator => 5,
            _ => return,
        };
        let column = offset + match cause {
            Outcome::Expired => 0,
            Outcome::Exhausted => 1,
            Outcome::Temperature => 2,
            Outcome::Hazard => 3,
            Outcome::Eaten => 4,
            _ => return,
        };
        if ticks < self.since { self.reset(ticks); }
        let day = climate::calendar_day(ticks) as u32;
        let slot = &mut self.rows[day as usize % DAYS];
        if slot.as_ref().map(|r| r.0) != Some(day) {
            *slot = Some((day, [0; WIDTH]));
        }
        if let Some((_, counts)) = slot {
            counts[column] = counts[column].saturating_add(1);
        }
    }

    fn days(since: u32, ticks: u32) -> std::ops::RangeInclusive<u32> {
        let last = climate::calendar_day(ticks) as u32;
        let first = (climate::calendar_day(since) as u32).max(last.saturating_sub(DAYS as u32 - 1));
        first..=last
    }

    pub(super) fn decode(input: &[u32], ticks: u32) -> Option<Self> {
        let since = *input.first()?;
        if since > ticks { return None; }
        let days = Self::days(since, ticks);
        if input.len() != 1 + (1 + WIDTH) * days.clone().count() { return None; }
        let mut next = Self { since, ..Self::default() };
        for (day, row) in days.zip(input[1..].chunks_exact(1 + WIDTH)) {
            if row[0] != day { return None; }
            next.rows[day as usize % DAYS] = Some((day, row[1..].try_into().ok()?));
        }
        Some(next)
    }

    // [coverage start tick, day, mite causes (5), predator causes (5), ...]
    pub(super) fn export(&self, ticks: u32) -> Vec<u32> {
        let since = self.since.min(ticks);
        let days = Self::days(since, ticks);
        let mut out = Vec::with_capacity(1 + (1 + WIDTH) * days.clone().count());
        out.push(since);
        for day in days {
            let counts = self.rows[day as usize % DAYS]
                .filter(|r| r.0 == day)
                .map_or([0; WIDTH], |r| r.1);
            out.push(day);
            out.extend(counts);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn death_observation_cause_columns_coverage_and_restore() {
        let mut observed = DeathObservation::default();
        let midnight = climate::DAY_TICKS / 2;
        observed.reset(midnight - 1);
        let causes = [Outcome::Expired, Outcome::Exhausted, Outcome::Temperature, Outcome::Hazard, Outcome::Eaten];
        for (i, cause) in causes.iter().copied().enumerate() {
            for _ in 0..=i { observed.record(midnight, Species::Mite, cause); }
            observed.record(midnight, Species::Predator, cause);
        }
        observed.record(midnight-1, Species::Mite, Outcome::Hazard);
        observed.record(midnight, Species::Plant, Outcome::Eaten);
        observed.record(midnight, Species::Mite, Outcome::Detached);
        let rows = observed.export(midnight);
        assert_eq!(rows,vec![midnight-1,0,0,0,0,1,0,0,0,0,0,0,1,1,2,3,4,5,1,1,1,1,1]);
        assert_eq!(DeathObservation::decode(&rows,midnight).unwrap().export(midnight),rows);
        assert!(DeathObservation::decode(&rows,midnight-1).is_none());
        let oldest_gone=observed.export((DAYS as u32+1)*climate::DAY_TICKS);
        assert_eq!(oldest_gone.len(),1+(1+WIDTH)*DAYS);
        assert!(oldest_gone[1..].chunks_exact(1+WIDTH).all(|r|r[1..]==[0;WIDTH]));
    }
}

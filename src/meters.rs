//! Time signature changes.
//!
//! `Score::time_numerator`/`time_denominator` remain the opening meter, so
//! scores without changes keep their file format. A [`MeterChange`] starts a
//! new meter at the downbeat of a later measure and lasts until the next
//! change. Every staff shares the meter, so a measure has one length across
//! the score; [`Score::measure_start`] gives its position on the score
//! timeline and [`performed_starts`] its positions in performance order.

use crate::model::{PPQ, Score};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeterChange {
    pub measure: usize,
    pub numerator: u8,
    pub denominator: u8,
}

pub fn valid(numerator: u8, denominator: u8) -> bool {
    (1..=32).contains(&numerator) && [1, 2, 4, 8, 16, 32, 64, 128].contains(&denominator)
}

pub fn ticks(numerator: u8, denominator: u8) -> u32 {
    u32::from(numerator) * PPQ * 4 / u32::from(denominator.max(1))
}

/// Bar positions and lengths for one score, computed once for timing-heavy
/// work such as playback and export.
#[derive(Clone, Debug)]
pub struct Timing {
    /// Score-timeline start of each measure, plus the end of the score.
    starts: Vec<u64>,
}

impl Timing {
    pub fn new(score: &Score) -> Self {
        let count = score.measure_count().max(1);
        let mut starts = Vec::with_capacity(count + 1);
        let mut at = 0u64;
        for measure in 0..count {
            starts.push(at);
            at += u64::from(score.measure_ticks_at(measure));
        }
        starts.push(at);
        Self { starts }
    }
    /// A uniform timeline, for callers that have no score.
    pub fn uniform(measure_ticks: u32, measures: usize) -> Self {
        Self {
            starts: (0..=measures.max(1))
                .map(|measure| measure as u64 * u64::from(measure_ticks))
                .collect(),
        }
    }
    /// Where `measure` starts. Measures past the end continue the last length.
    pub fn start(&self, measure: usize) -> u64 {
        let last = self.starts.len() - 1;
        if measure <= last {
            self.starts[measure]
        } else {
            self.starts[last] + (measure - last) as u64 * u64::from(self.length(last - 1))
        }
    }
    pub fn length(&self, measure: usize) -> u32 {
        let last = self.starts.len() - 2;
        let measure = measure.min(last);
        (self.starts[measure + 1] - self.starts[measure]) as u32
    }
    /// The measure and offset of score-timeline position `tick`. Positions
    /// past the end continue the last measure length.
    pub fn locate(&self, tick: u64) -> (usize, u32) {
        let last = self.starts.len() - 1;
        if tick >= self.starts[last] {
            let length = u64::from(self.length(last - 1).max(1));
            let beyond = tick - self.starts[last];
            return (last + (beyond / length) as usize, (beyond % length) as u32);
        }
        let measure = self.starts.partition_point(|start| *start <= tick) - 1;
        (measure, (tick - self.starts[measure]) as u32)
    }
    /// Fold a tick that runs past its measure's end into the later measure.
    pub fn normalize(&self, measure: usize, tick: u32) -> (usize, u32) {
        self.locate(self.start(measure) + u64::from(tick))
    }
    pub fn end(&self) -> u64 {
        *self.starts.last().unwrap_or(&0)
    }
    /// Where each performed measure starts, plus the end of the performance.
    pub fn performed_starts(&self, order: &[usize]) -> Vec<u64> {
        let mut starts = Vec::with_capacity(order.len() + 1);
        let mut at = 0u64;
        for &measure in order {
            starts.push(at);
            at += u64::from(self.length(measure));
        }
        starts.push(at);
        starts
    }
}

/// The meter that starts at `measure` when it differs from the previous one.
pub fn change_at(score: &Score, measure: usize) -> Option<(u8, u8)> {
    if measure == 0 {
        return None;
    }
    let meter = score.meter_at(measure);
    (score.meter_at(measure - 1) != meter).then_some(meter)
}

/// Positions where each performed measure starts, plus the end of the
/// performance, for a playback order of source measures.
pub fn performed_starts(score: &Score, order: &[usize]) -> Vec<u64> {
    let mut starts = Vec::with_capacity(order.len() + 1);
    let mut at = 0u64;
    for &measure in order {
        starts.push(at);
        at += u64::from(score.measure_ticks_at(measure));
    }
    starts.push(at);
    starts
}

/// Set the meter from `measure` onward, until the next existing change.
/// Measure zero edits the opening meter. Fails, leaving the score unchanged,
/// when existing notes would no longer fit their bars.
pub fn set(
    score: &mut Score,
    measure: usize,
    numerator: u8,
    denominator: u8,
) -> Result<(), String> {
    if !valid(numerator, denominator) {
        return Err(
            "Time signature requires 1–32 beats and denominator 1, 2, 4, 8, 16, 32, 64, or 128."
                .into(),
        );
    }
    if measure >= score.measure_count() {
        return Err("Choose an existing measure for the time signature.".into());
    }
    let mut candidate = score.clone();
    if measure == 0 {
        candidate.time_numerator = numerator;
        candidate.time_denominator = denominator;
    } else {
        let meters = &mut candidate.notation.meters;
        meters.retain(|change| change.measure != measure);
        meters.push(MeterChange {
            measure,
            numerator,
            denominator,
        });
    }
    normalize(&mut candidate);
    candidate.validate().map_err(|error| {
        format!(
            "Existing notes extend past this time signature. Shorten those measures first. ({error})"
        )
    })?;
    *score = candidate;
    Ok(())
}

/// Remove the change that starts at `measure`, so the previous meter
/// continues. Fails when notes would no longer fit.
pub fn clear(score: &mut Score, measure: usize) -> Result<bool, String> {
    if !score
        .notation
        .meters
        .iter()
        .any(|change| change.measure == measure)
    {
        return Ok(false);
    }
    let mut candidate = score.clone();
    candidate
        .notation
        .meters
        .retain(|change| change.measure != measure);
    normalize(&mut candidate);
    candidate.validate().map_err(|_| {
        "Existing notes extend past the previous time signature. Shorten those measures first."
            .to_owned()
    })?;
    *score = candidate;
    Ok(true)
}

/// Sort changes, keep the last per measure, and drop changes that restate the
/// meter already in force.
pub fn normalize(score: &mut Score) {
    let meters = &mut score.notation.meters;
    meters.sort_by_key(|change| change.measure);
    let mut kept: Vec<MeterChange> = Vec::with_capacity(meters.len());
    for change in meters.drain(..) {
        if change.measure == 0 {
            continue;
        }
        if kept
            .last()
            .is_some_and(|last| last.measure == change.measure)
        {
            kept.pop();
        }
        kept.push(change);
    }
    let mut current = (score.time_numerator, score.time_denominator);
    kept.retain(|change| {
        let meter = (change.numerator, change.denominator);
        let differs = meter != current;
        current = meter;
        differs
    });
    *meters = kept;
}

pub fn validate(score: &Score) -> Result<(), String> {
    let count = score.measure_count();
    let mut previous = 0;
    for change in &score.notation.meters {
        if !valid(change.numerator, change.denominator) {
            return Err("Time signature changes require 1–32 beats and a power-of-two denominator through 128.".into());
        }
        if change.measure == 0 || change.measure >= count {
            return Err("Time signature changes must start on a later existing measure.".into());
        }
        if change.measure <= previous {
            return Err("Time signature changes must be in measure order, one per measure.".into());
        }
        previous = change.measure;
    }
    Ok(())
}

/// Each measure's meter, for [`remap`].
pub fn snapshot(score: &Score, measures: usize) -> Vec<(u8, u8)> {
    (0..measures)
        .map(|measure| score.meter_at(measure))
        .collect()
}

/// Rebuild meter changes after measures are inserted or deleted. Surviving
/// measures keep their meter; inserted measures continue the meter before them.
pub fn remap(score: &mut Score, old: &[(u8, u8)], mapping: &[Option<usize>]) {
    let count = score.measure_count();
    let mut sources = vec![None; count];
    for (from, to) in mapping.iter().enumerate() {
        if let Some(to) = to.filter(|to| *to < count) {
            sources[to] = Some(from);
        }
    }
    let opening = sources[0].map_or((score.time_numerator, score.time_denominator), |from| {
        old[from]
    });
    (score.time_numerator, score.time_denominator) = opening;
    let mut current = opening;
    let mut changes = Vec::new();
    for (measure, source) in sources.iter().enumerate().skip(1) {
        let meter = source.map_or(current, |from| old[from]);
        if meter != current {
            changes.push(MeterChange {
                measure,
                numerator: meter.0,
                denominator: meter.1,
            });
            current = meter;
        }
    }
    score.notation.meters = changes;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Duration, Note, Pitch};

    fn score() -> Score {
        let mut score = Score::blank();
        score.add_measures(4);
        score
    }

    fn note(start: u32, duration: Duration) -> Note {
        Note {
            layer: 0,
            voice: 0,
            voice_launch: None,
            start,
            duration,
            dotted: false,
            tuplet: None,
            pitches: vec![Pitch::from_midi(60)],
            velocity: 80,
            staccato: false,
            articulations: Vec::new(),
            tied: false,
        }
    }

    #[test]
    fn measure_lengths_and_positions_follow_each_change() {
        let mut score = score();
        set(&mut score, 2, 3, 4).unwrap();
        set(&mut score, 4, 6, 8).unwrap();
        let lengths = (0..8)
            .map(|m| score.measure_ticks_at(m))
            .collect::<Vec<_>>();
        assert_eq!(lengths, [1920, 1920, 1440, 1440, 1440, 1440, 1440, 1440]);
        assert_eq!(score.meter_at(5), (6, 8));
        assert_eq!(score.beat_ticks_at(5), 240);
        assert_eq!(score.measure_start(3), 1920 * 2 + 1440);
        assert_eq!(score.total_ticks(), 1920 * 2 + 1440 * 6);
        assert_eq!(score.locate(1920 * 2 + 1500), (3, 60));
        assert_eq!(change_at(&score, 2), Some((3, 4)));
        assert_eq!(change_at(&score, 4), Some((6, 8)), "same length, new meter");
        assert_eq!(change_at(&score, 3), None);
        assert_eq!(
            performed_starts(&score, &[0, 2, 2]),
            [0, 1920, 1920 + 1440, 1920 + 2880]
        );
    }

    #[test]
    fn changes_that_would_strand_notes_are_refused() {
        let mut score = score();
        score.parts[0].measures[3]
            .notes
            .push(note(0, Duration::Whole));
        let before = score.clone();
        assert!(set(&mut score, 2, 3, 4).is_err());
        assert_eq!(score, before);
        set(&mut score, 4, 3, 4).unwrap();
        set(&mut score, 2, 4, 4).unwrap();
        assert!(
            score.notation.meters.len() == 1,
            "restating 4/4 is redundant"
        );
        assert!(set(&mut score, 2, 0, 4).is_err());
        assert!(set(&mut score, 2, 3, 5).is_err());
        assert!(set(&mut score, 20, 3, 4).is_err());
    }

    #[test]
    fn measure_edits_keep_each_bar_in_its_meter() {
        let mut score = score();
        set(&mut score, 2, 3, 4).unwrap();
        crate::editing::insert_measures(&mut score, 2, 1).unwrap();
        let meters = (0..9).map(|m| score.meter_at(m)).collect::<Vec<_>>();
        assert_eq!(meters[..4], [(4, 4), (4, 4), (4, 4), (3, 4)]);
        crate::editing::delete_measures(&mut score, 0, 2).unwrap();
        assert_eq!((score.time_numerator, score.time_denominator), (3, 4));
        assert!(score.notation.meters.is_empty());
        score.validate().unwrap();
    }

    #[test]
    fn invalid_saved_changes_are_rejected() {
        let mut score = score();
        score.notation.meters = vec![MeterChange {
            measure: 0,
            numerator: 3,
            denominator: 4,
        }];
        assert!(validate(&score).is_err());
        score.notation.meters = vec![MeterChange {
            measure: 2,
            numerator: 3,
            denominator: 3,
        }];
        assert!(validate(&score).is_err());
    }

    #[test]
    fn engraving_shows_new_meters_and_sizes_bars_by_their_length() {
        use crate::engraving::{EngravingOptions, engrave};
        let mut score = score();
        set(&mut score, 2, 3, 4).unwrap();
        set(&mut score, 3, 12, 8).unwrap();
        let pages = engrave(&score, &EngravingOptions::default());
        let region = |measure: usize| {
            pages
                .iter()
                .flat_map(|page| &page.staves)
                .find(|region| region.part == 0 && region.measure == measure)
                .unwrap()
                .clone()
        };
        let lead = |measure: usize| region(measure).content_x - region(measure).x;
        assert!(lead(2) > lead(1) + 20.0, "room for 3/4");
        assert!(lead(3) > lead(2) + 10.0, "two-digit 12/8 is wider");
        // The last tick of a 3/4 bar lies within that bar's content.
        let r = region(2);
        assert!(r.x_at_tick(1439.0) <= r.content_x + r.content_width + 0.5);
    }

    #[test]
    fn a_pickup_shortens_only_the_first_bar_of_the_timeline() {
        let mut score = score();
        crate::editing::set_pickup(&mut score, Some(480)).unwrap();
        assert_eq!(score.measure_ticks_at(0), 480);
        assert_eq!(score.full_measure_ticks_at(0), 1920);
        assert_eq!(score.measure_ticks_at(1), 1920);
        assert_eq!(score.measure_start(1), 480);
        assert_eq!(score.measure_start(2), 2400);
        assert_eq!(score.locate(479), (0, 479));
        assert_eq!(score.locate(480), (1, 0));
        assert_eq!(score.locate(2500), (2, 100));
        assert_eq!(score.total_ticks(), 480 + 1920 * 7);
        let timing = Timing::new(&score);
        assert_eq!(timing.start(2), 2400);
        assert_eq!(timing.locate(2500), (2, 100));
        // Playback is one beat plus seven bars.
        let seconds = crate::synth::duration_seconds(&score);
        assert!((seconds - (1.0 + 28.0) * 60.0 / f32::from(score.tempo)).abs() < 0.01);
    }

    #[test]
    fn setting_a_pickup_moves_right_aligned_music_with_the_barline() {
        let mut score = score();
        // Music written as a pickup inside a full bar: one beat before bar 2.
        score.parts[0].measures[0]
            .notes
            .push(note(1440, Duration::Quarter));
        score
            .notation
            .expressions
            .push(crate::expressions::Expression::dynamic(
                crate::document::Anchor {
                    part: 0,
                    measure: 0,
                    tick: 1440,
                    layer: 0,
                    voice: 0,
                },
                "p",
                48,
            ));
        crate::editing::set_pickup(&mut score, Some(480)).unwrap();
        assert_eq!(score.parts[0].measures[0].notes[0].start, 0);
        assert_eq!(score.notation.expressions[0].anchor.tick, 0);
        // Its sounding position relative to bar 2 is unchanged.
        assert_eq!(score.measure_start(1), 480);
        // Removing the pickup restores the right-aligned full bar.
        crate::editing::set_pickup(&mut score, None).unwrap();
        assert_eq!(score.parts[0].measures[0].notes[0].start, 1440);
        assert_eq!(score.notation.expressions[0].anchor.tick, 1440);
    }

    #[test]
    fn pickups_that_cut_off_music_or_fill_the_bar_are_refused() {
        let mut score = score();
        score.parts[0].measures[0]
            .notes
            .push(note(0, Duration::Half));
        let before = score.clone();
        assert!(crate::editing::set_pickup(&mut score, Some(480)).is_err());
        assert_eq!(score, before);
        assert!(crate::editing::set_pickup(&mut score, Some(1920)).is_err());
        assert!(crate::editing::set_pickup(&mut score, Some(0)).is_err());
        crate::editing::set_pickup(&mut score, Some(960)).unwrap();
        assert_eq!(score.parts[0].measures[0].notes[0].start, 0);
        // A meter change that would make the pickup a complete bar is refused.
        assert!(set(&mut score, 0, 2, 4).is_err());
    }

    #[test]
    fn the_pickup_ends_when_its_bar_moves_or_is_deleted() {
        let mut score = score();
        crate::editing::set_pickup(&mut score, Some(480)).unwrap();
        crate::editing::insert_measures(&mut score, 2, 1).unwrap();
        assert_eq!(score.notation.pickup, Some(480), "later inserts keep it");
        crate::editing::insert_measures(&mut score, 0, 1).unwrap();
        assert_eq!(score.notation.pickup, None);
        crate::editing::set_pickup(&mut score, Some(480)).unwrap();
        crate::editing::delete_measures(&mut score, 0, 0).unwrap();
        assert_eq!(score.notation.pickup, None);
        score.validate().unwrap();
    }

    #[test]
    fn engraving_numbers_bars_after_the_pickup_and_draws_it_narrower() {
        use crate::engraving::{EngravingOptions, Primitive, engrave};
        let mut score = score();
        let full = engrave(&score, &EngravingOptions::default());
        crate::editing::set_pickup(&mut score, Some(480)).unwrap();
        let pages = engrave(&score, &EngravingOptions::default());
        let width = |pages: &[crate::engraving::Page], m: usize| {
            pages[0]
                .staves
                .iter()
                .find(|r| r.part == 0 && r.measure == m)
                .unwrap()
                .width
        };
        assert!(width(&pages, 0) < width(&full, 0) * 0.8);
        let numbers = pages[0]
            .items
            .iter()
            .filter_map(|item| match item {
                Primitive::Text { text, size, .. } if *size == 10.0 => text.parse::<usize>().ok(),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(numbers.contains(&1) && !numbers.contains(&0), "{numbers:?}");
        assert!(
            !numbers.contains(&8),
            "eight bars become a pickup and bars 1-7"
        );
    }

    #[test]
    fn an_opening_accidental_gets_room_after_the_barline() {
        use crate::engraving::{EngravingOptions, engrave};
        let lead = |score: &Score| {
            let pages = engrave(score, &EngravingOptions::default());
            let region = pages[0]
                .staves
                .iter()
                .find(|r| r.part == 0 && r.measure == 1)
                .unwrap()
                .clone();
            region.content_x - region.x
        };
        let mut plain = score();
        plain.parts[0].measures[1]
            .notes
            .push(note(0, Duration::Quarter));
        let mut sharp = plain.clone();
        sharp.parts[0].measures[1].notes[0].pitches[0] = Pitch::from_midi(61);
        assert!(
            lead(&sharp) >= lead(&plain) + 5.0,
            "{} {}",
            lead(&sharp),
            lead(&plain)
        );
    }

    #[test]
    fn compound_meter_gaps_rest_by_dotted_beats() {
        use crate::engraving::{EngravingOptions, engrave};
        let mut score = score();
        set(&mut score, 0, 6, 8).unwrap();
        // An eighth on the downbeat leaves a quarter to finish beat 1 and a
        // whole dotted-quarter beat 2.
        score.parts[0].measures[0]
            .notes
            .push(note(0, Duration::Eighth));
        let svg =
            |score: &Score| crate::engraving::svg(&engrave(score, &EngravingOptions::default())[0]);
        let compound = svg(&score);
        set(&mut score, 0, 3, 4).unwrap();
        let simple = svg(&score);
        assert_ne!(compound, simple);
        // One rest is dotted only in compound time.
        let dots = |svg: &str| svg.matches("<ellipse").count();
        assert!(
            dots(&compound) > dots(&simple),
            "{} {}",
            dots(&compound),
            dots(&simple)
        );
    }
}

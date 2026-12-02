//! Clef changes on individual staves.
//!
//! `Part::clef` remains each staff's opening clef, so scores without changes
//! keep their file format. A [`ClefChange`] starts a new clef on one staff at
//! a measure and tick (zero for the downbeat) and lasts until that staff's
//! next change. Clefs only change how written pitches are placed on the
//! staff; sounding pitches never change.

use crate::model::{Clef, Score};
use serde::{Deserialize, Serialize};

fn is_zero(tick: &u32) -> bool {
    *tick == 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClefChange {
    pub part: usize,
    pub measure: usize,
    /// Position within the measure; zero changes at the barline.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub tick: u32,
    pub clef: Clef,
}

impl ClefChange {
    fn at(&self) -> (usize, usize, u32) {
        (self.part, self.measure, self.tick)
    }
}

fn opening(score: &Score, part: usize) -> Clef {
    score
        .parts
        .get(part)
        .map_or(Clef::Treble, |staff| staff.clef)
}

/// The clef in force on `part` at `tick` within `measure`.
pub fn clef_at_tick(score: &Score, part: usize, measure: usize, tick: u32) -> Clef {
    score
        .notation
        .clefs
        .iter()
        .rev()
        .find(|change| change.part == part && (change.measure, change.tick) <= (measure, tick))
        .map_or_else(|| opening(score, part), |change| change.clef)
}

/// The clef in force on `part` at the start of `measure`.
pub fn clef_at(score: &Score, part: usize, measure: usize) -> Clef {
    clef_at_tick(score, part, measure, 0)
}

/// The clef in force on `part` at the end of `measure`.
pub fn clef_at_end(score: &Score, part: usize, measure: usize) -> Clef {
    clef_at_tick(score, part, measure, u32::MAX)
}

/// The clef that starts on `part` at the barline before `measure`, when it
/// differs from the clef at the end of the previous measure.
pub fn change_at(score: &Score, part: usize, measure: usize) -> Option<Clef> {
    if measure == 0 || score.parts.get(part)?.percussion.is_some() {
        return None;
    }
    let new = clef_at(score, part, measure);
    (clef_at_end(score, part, measure - 1) != new).then_some(new)
}

/// Clef changes inside `measure` on `part`, after its downbeat.
pub fn within(score: &Score, part: usize, measure: usize) -> Vec<(u32, Clef)> {
    score
        .notation
        .clefs
        .iter()
        .filter(|change| change.part == part && change.measure == measure && change.tick > 0)
        .map(|change| (change.tick, change.clef))
        .collect()
}

/// Whether any of `parts` changes clef at the barline before `measure`.
pub fn any_change_at(score: &Score, parts: &[usize], measure: usize) -> bool {
    parts
        .iter()
        .any(|&part| change_at(score, part, measure).is_some())
}

/// Set `part`'s clef from the start of `measure` onward, until its next
/// change. Measure zero edits the opening clef.
pub fn set(score: &mut Score, part: usize, measure: usize, clef: Clef) -> Result<(), String> {
    set_at(score, part, measure, 0, clef)
}

/// Set `part`'s clef from `tick` within `measure` onward, until its next
/// change. The downbeat of measure zero edits the opening clef. Redundant
/// changes are removed.
pub fn set_at(
    score: &mut Score,
    part: usize,
    measure: usize,
    tick: u32,
    clef: Clef,
) -> Result<(), String> {
    let Some(staff) = score.parts.get(part) else {
        return Err("Choose an existing staff for the clef change.".into());
    };
    if staff.percussion.is_some() {
        return Err("Percussion staves use their own clef.".into());
    }
    if measure >= score.measure_count() {
        return Err("Choose an existing measure for the clef change.".into());
    }
    if tick >= score.measure_ticks_at(measure) {
        return Err("Choose a position inside the measure for the clef change.".into());
    }
    let mut candidate = score.clone();
    if measure == 0 && tick == 0 {
        candidate.parts[part].clef = clef;
    } else {
        let clefs = &mut candidate.notation.clefs;
        clefs.retain(|change| change.at() != (part, measure, tick));
        clefs.push(ClefChange {
            part,
            measure,
            tick,
            clef,
        });
    }
    normalize(&mut candidate);
    candidate.validate()?;
    *score = candidate;
    Ok(())
}

/// Remove `part`'s change at the start of `measure`.
pub fn clear(score: &mut Score, part: usize, measure: usize) -> bool {
    clear_at(score, part, measure, 0)
}

/// Remove `part`'s change at `tick` in `measure`, so its previous clef
/// continues.
pub fn clear_at(score: &mut Score, part: usize, measure: usize, tick: u32) -> bool {
    let before = score.notation.clefs.len();
    score
        .notation
        .clefs
        .retain(|change| change.at() != (part, measure, tick));
    normalize(score);
    score.notation.clefs.len() != before
}

/// Sort by staff and position, keep the last change per position, and drop
/// changes that restate the clef already in force.
pub fn normalize(score: &mut Score) {
    let parts = &score.parts;
    let clefs = &mut score.notation.clefs;
    clefs.retain(|change| {
        parts
            .get(change.part)
            .is_some_and(|staff| staff.percussion.is_none())
    });
    clefs.sort_by_key(ClefChange::at);
    let mut kept: Vec<ClefChange> = Vec::with_capacity(clefs.len());
    for change in clefs.drain(..) {
        if change.measure == 0 && change.tick == 0 {
            continue;
        }
        if kept.last().is_some_and(|last| last.at() == change.at()) {
            kept.pop();
        }
        kept.push(change);
    }
    let mut current = None;
    kept.retain(|change| {
        let previous = match current {
            Some((part, clef)) if part == change.part => clef,
            _ => score
                .parts
                .get(change.part)
                .map_or(Clef::Treble, |staff| staff.clef),
        };
        current = Some((change.part, change.clef));
        change.clef != previous
    });
    *clefs = kept;
}

pub fn validate(score: &Score) -> Result<(), String> {
    let count = score.measure_count();
    let mut previous = None;
    for change in &score.notation.clefs {
        let Some(staff) = score.parts.get(change.part) else {
            return Err("A clef change refers to a missing staff.".into());
        };
        if staff.percussion.is_some() {
            return Err("Percussion staves cannot have clef changes.".into());
        }
        if (change.measure == 0 && change.tick == 0) || change.measure >= count {
            return Err("Clef changes must start after the opening on an existing measure.".into());
        }
        if change.tick >= score.measure_ticks_at(change.measure) {
            return Err("A clef change lies outside its measure.".into());
        }
        if previous.is_some_and(|previous| previous >= change.at()) {
            return Err(
                "Clef changes must be ordered by staff and position, one per position.".into(),
            );
        }
        previous = Some(change.at());
    }
    Ok(())
}

/// One staff-measure's clefs: the clef at its downbeat and any changes inside.
pub type MeasureClefs = (Clef, Vec<(u32, Clef)>);

/// Each staff's clefs in every measure, for [`remap`].
pub fn snapshot(score: &Score, measures: usize) -> Vec<Vec<MeasureClefs>> {
    (0..score.parts.len())
        .map(|part| {
            (0..measures)
                .map(|measure| (clef_at(score, part, measure), within(score, part, measure)))
                .collect()
        })
        .collect()
}

/// Rebuild clef changes after measures are inserted or deleted. `old[part][m]`
/// holds the clefs of old measure `m`, and `mapping[m]` is that measure's new
/// index, if it survives. Surviving music keeps its clefs; inserted measures
/// continue the clef before them.
pub fn remap(score: &mut Score, old: &[Vec<MeasureClefs>], mapping: &[Option<usize>]) {
    let count = score.measure_count();
    let mut sources = vec![None; count];
    for (from, to) in mapping.iter().enumerate() {
        if let Some(to) = to.filter(|to| *to < count) {
            sources[to] = Some(from);
        }
    }
    let mut changes = Vec::new();
    for (part, measures) in old.iter().enumerate() {
        let Some(staff) = score.parts.get_mut(part) else {
            continue;
        };
        let opening = sources[0].map_or(staff.clef, |from| measures[from].0);
        staff.clef = opening;
        let mut current = opening;
        for (measure, source) in sources.iter().enumerate() {
            let Some(from) = source else { continue };
            let (start, inside) = &measures[*from];
            if measure > 0 && *start != current {
                changes.push(ClefChange {
                    part,
                    measure,
                    tick: 0,
                    clef: *start,
                });
            }
            current = *start;
            for &(tick, clef) in inside {
                changes.push(ClefChange {
                    part,
                    measure,
                    tick,
                    clef,
                });
                current = clef;
            }
        }
    }
    score.notation.clefs = changes;
    normalize(score);
}

/// Remove a deleted staff's changes and shift later staves down.
pub fn remove_part(score: &mut Score, staff: usize) {
    score.notation.clefs.retain(|change| change.part != staff);
    for change in &mut score.notation.clefs {
        if change.part > staff {
            change.part -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score() -> Score {
        let mut score = Score::blank();
        score.add_measures(4);
        score
    }

    #[test]
    fn changes_are_per_staff_and_last_until_the_next_change() {
        let mut score = score();
        set(&mut score, 1, 2, Clef::Treble).unwrap();
        set(&mut score, 1, 5, Clef::Bass).unwrap();
        let left = (0..8).map(|m| clef_at(&score, 1, m)).collect::<Vec<_>>();
        use Clef::{Bass, Treble};
        assert_eq!(left, [Bass, Bass, Treble, Treble, Treble, Bass, Bass, Bass]);
        assert_eq!(
            clef_at(&score, 0, 3),
            Treble,
            "other staves keep their clef"
        );
        assert_eq!(change_at(&score, 1, 2), Some(Treble));
        assert_eq!(change_at(&score, 1, 3), None);
        assert!(any_change_at(&score, &[0, 1], 5));
        assert!(!any_change_at(&score, &[0], 5));
    }

    #[test]
    fn redundant_and_opening_changes_are_normalized() {
        let mut score = score();
        set(&mut score, 0, 3, Clef::Treble).unwrap();
        assert!(score.notation.clefs.is_empty());
        set(&mut score, 0, 3, Clef::Alto).unwrap();
        set(&mut score, 0, 0, Clef::Alto).unwrap();
        assert_eq!(score.parts[0].clef, Clef::Alto);
        assert!(score.notation.clefs.is_empty());
        assert!(set(&mut score, 0, 9, Clef::Bass).is_err());
        assert!(set(&mut score, 7, 1, Clef::Bass).is_err());
        assert!(!clear(&mut score, 0, 0));
    }

    #[test]
    fn measure_edits_and_staff_removal_keep_clefs_with_their_music() {
        let mut score = score();
        set(&mut score, 1, 2, Clef::Treble).unwrap();
        crate::editing::insert_measures(&mut score, 1, 2).unwrap();
        assert_eq!(clef_at(&score, 1, 3), Clef::Bass);
        assert_eq!(clef_at(&score, 1, 4), Clef::Treble);
        crate::editing::delete_measures(&mut score, 0, 3).unwrap();
        assert_eq!(
            score.parts[1].clef,
            Clef::Treble,
            "surviving bars keep treble"
        );
        assert!(score.notation.clefs.is_empty());
        set(&mut score, 1, 2, Clef::Bass).unwrap();
        crate::document::remove_staff(&mut score, 0);
        score.parts.remove(0);
        assert_eq!(
            score.notation.clefs,
            [ClefChange {
                part: 0,
                measure: 2,
                tick: 0,
                clef: Clef::Bass
            }]
        );
    }

    #[test]
    fn invalid_saved_changes_are_rejected() {
        let mut score = score();
        score.notation.clefs = vec![ClefChange {
            part: 4,
            measure: 1,
            tick: 0,
            clef: Clef::Bass,
        }];
        assert!(validate(&score).is_err());
        score.notation.clefs = vec![ClefChange {
            part: 0,
            measure: 0,
            tick: 0,
            clef: Clef::Bass,
        }];
        assert!(validate(&score).is_err());
    }

    #[test]
    fn engraving_places_notes_by_the_clef_in_force_and_reserves_room() {
        use crate::engraving::{EngravingOptions, engrave};
        use crate::model::{Duration, Note, Pitch, Selection};
        let mut score = score();
        for measure in [1, 2] {
            score.parts[0].measures[measure].notes.push(Note {
                layer: 0,
                voice: 0,
                voice_launch: None,
                start: 0,
                duration: Duration::Whole,
                dotted: false,
                tuplet: None,
                pitches: vec![Pitch::from_midi(60)],
                velocity: 80,
                staccato: false,
                articulations: Vec::new(),
                tied: false,
            });
        }
        let before = engrave(&score, &EngravingOptions::default());
        set(&mut score, 0, 2, Clef::Bass).unwrap();
        let after = engrave(&score, &EngravingOptions::default());
        let y = |pages: &[crate::engraving::Page], measure: usize| {
            pages[0]
                .hits
                .iter()
                .find(|hit| {
                    hit.selection
                        == Selection {
                            part: 0,
                            measure,
                            note: 0,
                        }
                })
                .map(|hit| hit.y)
                .unwrap()
        };
        let staff = |pages: &[crate::engraving::Page], measure: usize| {
            pages[0]
                .staves
                .iter()
                .find(|region| region.part == 0 && region.measure == measure)
                .unwrap()
                .clone()
        };
        // Middle C: one ledger line below treble, one above bass (12 steps).
        let shift = (y(&before, 2) - staff(&before, 2).y) - (y(&after, 2) - staff(&after, 2).y);
        assert!((shift - 60.0).abs() < 0.01, "{shift}");
        assert_eq!(
            y(&before, 1) - staff(&before, 1).y,
            y(&after, 1) - staff(&after, 1).y,
            "the bar before the change keeps the treble clef"
        );
        assert!(
            staff(&after, 1).content_width < staff(&before, 1).content_width,
            "the bar before the change makes room for the clef"
        );
    }

    #[test]
    fn every_clef_places_its_named_pitch_on_its_line() {
        // (clef, pitch named by the clef, its line counted from the bottom)
        for (clef, named, line) in [
            (Clef::Treble, 32, 2),
            (Clef::Bass, 24, 4),
            (Clef::Alto, 28, 3),
            (Clef::Tenor, 28, 4),
            (Clef::Soprano, 28, 1),
            (Clef::MezzoSoprano, 28, 2),
            (Clef::Baritone, 24, 3),
            (Clef::Treble8vb, 25, 2),
            (Clef::Treble8va, 39, 2),
            (Clef::Bass8vb, 17, 4),
        ] {
            assert_eq!(clef.bottom_step() + 2 * (line - 1), named, "{clef:?}");
            let (sign, line, octave) = clef.musicxml();
            assert_eq!(Clef::from_musicxml(sign, line, octave), Some(clef));
        }
    }

    #[test]
    fn notes_after_a_mid_bar_change_use_the_new_clef_and_get_room() {
        use crate::engraving::{EngravingOptions, engrave};
        use crate::model::{Duration, Note, Pitch, Selection};
        let mut score = score();
        for start in [0, 960] {
            score.parts[0].measures[1].notes.push(Note {
                layer: 0,
                voice: 0,
                voice_launch: None,
                start,
                duration: Duration::Half,
                dotted: false,
                tuplet: None,
                pitches: vec![Pitch::from_midi(60)],
                velocity: 80,
                staccato: false,
                articulations: Vec::new(),
                tied: false,
            });
        }
        let hits = |score: &Score| {
            let pages = engrave(score, &EngravingOptions::default());
            let at = |note| {
                pages[0]
                    .hits
                    .iter()
                    .find(|hit| {
                        hit.selection
                            == Selection {
                                part: 0,
                                measure: 1,
                                note,
                            }
                    })
                    .map(|hit| (hit.x, hit.y))
                    .unwrap()
            };
            (at(0), at(1))
        };
        let (first, second) = hits(&score);
        set_at(&mut score, 0, 1, 960, Clef::Bass).unwrap();
        let (first_after, second_after) = hits(&score);
        assert_eq!(first.1, first_after.1, "before the change: treble");
        assert!(
            (second.1 - second_after.1 - 60.0).abs() < 0.01,
            "middle C up 12 steps"
        );
        assert!(
            second_after.0 - first_after.0 > second.0 - first.0 + 10.0,
            "the second note moves right to make room"
        );
        // The bar ends in bass clef, so the next bar needs no barline change.
        assert_eq!(clef_at(&score, 0, 2), Clef::Bass);
        assert_eq!(change_at(&score, 0, 2), None);
        // Structural edits keep the change inside its bar.
        crate::editing::insert_measures(&mut score, 0, 1).unwrap();
        assert_eq!(within(&score, 0, 2), [(960, Clef::Bass)]);
        crate::editing::delete_measures(&mut score, 0, 1).unwrap();
        assert_eq!(within(&score, 0, 0), [(960, Clef::Bass)]);
        assert!(
            set_at(&mut score, 0, 0, 1920, Clef::Alto).is_err(),
            "outside the bar"
        );
    }
}

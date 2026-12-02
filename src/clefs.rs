//! Clef changes on individual staves.
//!
//! `Part::clef` remains each staff's opening clef, so scores without changes
//! keep their file format. A [`ClefChange`] starts a new clef on one staff at
//! the downbeat of a later measure and lasts until that staff's next change.
//! Clefs only change how written pitches are placed on the staff; sounding
//! pitches never change.

use crate::model::{Clef, Score};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClefChange {
    pub part: usize,
    pub measure: usize,
    pub clef: Clef,
}

/// The clef in force on `part` throughout `measure`.
pub fn clef_at(score: &Score, part: usize, measure: usize) -> Clef {
    score
        .notation
        .clefs
        .iter()
        .rev()
        .find(|change| change.part == part && change.measure <= measure)
        .map(|change| change.clef)
        .or_else(|| score.parts.get(part).map(|staff| staff.clef))
        .unwrap_or(Clef::Treble)
}

/// The clef that starts on `part` at `measure`, when it differs from the
/// previous measure's clef.
pub fn change_at(score: &Score, part: usize, measure: usize) -> Option<Clef> {
    if measure == 0 || score.parts.get(part)?.percussion.is_some() {
        return None;
    }
    let new = clef_at(score, part, measure);
    (clef_at(score, part, measure - 1) != new).then_some(new)
}

/// Whether any of `parts` changes clef at `measure`.
pub fn any_change_at(score: &Score, parts: &[usize], measure: usize) -> bool {
    parts
        .iter()
        .any(|&part| change_at(score, part, measure).is_some())
}

/// Set `part`'s clef from `measure` onward, until its next change. Measure zero
/// edits the opening clef. Redundant changes are removed.
pub fn set(score: &mut Score, part: usize, measure: usize, clef: Clef) -> Result<(), String> {
    let Some(staff) = score.parts.get(part) else {
        return Err("Choose an existing staff for the clef change.".into());
    };
    if staff.percussion.is_some() {
        return Err("Percussion staves use their own clef.".into());
    }
    if measure >= score.measure_count() {
        return Err("Choose an existing measure for the clef change.".into());
    }
    let mut candidate = score.clone();
    if measure == 0 {
        candidate.parts[part].clef = clef;
    } else {
        let clefs = &mut candidate.notation.clefs;
        clefs.retain(|change| !(change.part == part && change.measure == measure));
        clefs.push(ClefChange {
            part,
            measure,
            clef,
        });
    }
    normalize(&mut candidate);
    candidate.validate()?;
    *score = candidate;
    Ok(())
}

/// Remove `part`'s change at `measure`, so its previous clef continues.
pub fn clear(score: &mut Score, part: usize, measure: usize) -> bool {
    let before = score.notation.clefs.len();
    score
        .notation
        .clefs
        .retain(|change| !(change.part == part && change.measure == measure));
    normalize(score);
    score.notation.clefs.len() != before
}

/// Sort by staff and measure, keep the last change per staff and measure, and
/// drop changes that restate the clef already in force.
pub fn normalize(score: &mut Score) {
    let parts = &score.parts;
    let clefs = &mut score.notation.clefs;
    clefs.retain(|change| {
        parts
            .get(change.part)
            .is_some_and(|staff| staff.percussion.is_none())
    });
    clefs.sort_by_key(|change| (change.part, change.measure));
    let mut kept: Vec<ClefChange> = Vec::with_capacity(clefs.len());
    for change in clefs.drain(..) {
        if change.measure == 0 {
            continue;
        }
        if kept
            .last()
            .is_some_and(|last| (last.part, last.measure) == (change.part, change.measure))
        {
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
        if change.measure == 0 || change.measure >= count {
            return Err("Clef changes must start on a later existing measure.".into());
        }
        if previous.is_some_and(|previous| previous >= (change.part, change.measure)) {
            return Err(
                "Clef changes must be ordered by staff and measure, one per measure.".into(),
            );
        }
        previous = Some((change.part, change.measure));
    }
    Ok(())
}

/// Each staff's clef in every measure, for [`remap`].
pub fn snapshot(score: &Score, measures: usize) -> Vec<Vec<Clef>> {
    (0..score.parts.len())
        .map(|part| {
            (0..measures)
                .map(|measure| clef_at(score, part, measure))
                .collect()
        })
        .collect()
}

/// Rebuild clef changes after measures are inserted or deleted. `old[part][m]`
/// is the clef that was in force in old measure `m`, and `mapping[m]` is that
/// measure's new index, if it survives. Surviving music keeps its clef;
/// inserted measures continue the clef before them.
pub fn remap(score: &mut Score, old: &[Vec<Clef>], mapping: &[Option<usize>]) {
    let count = score.measure_count();
    let mut sources = vec![None; count];
    for (from, to) in mapping.iter().enumerate() {
        if let Some(to) = to.filter(|to| *to < count) {
            sources[to] = Some(from);
        }
    }
    let mut changes = Vec::new();
    for (part, clefs) in old.iter().enumerate() {
        let Some(staff) = score.parts.get_mut(part) else {
            continue;
        };
        let opening = sources[0].map_or(staff.clef, |from| clefs[from]);
        staff.clef = opening;
        let mut current = opening;
        for (measure, source) in sources.iter().enumerate().skip(1) {
            let Some(from) = source else { continue };
            if clefs[*from] != current {
                current = clefs[*from];
                changes.push(ClefChange {
                    part,
                    measure,
                    clef: current,
                });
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
            clef: Clef::Bass,
        }];
        assert!(validate(&score).is_err());
        score.notation.clefs = vec![ClefChange {
            part: 0,
            measure: 0,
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
}

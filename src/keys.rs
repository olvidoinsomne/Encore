//! Regional key signatures.
//!
//! `Score::key_fifths` remains the opening key, so scores without changes keep
//! their existing file format. Each [`KeyChange`] starts a new key at the
//! downbeat of a later measure and lasts until the next change. Changes apply
//! to every pitched staff; a written part transposes them with its interval.

use crate::model::Score;
use serde::{Deserialize, Serialize};

/// A key signature that takes effect at the start of `measure` (zero-based).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyChange {
    pub measure: usize,
    pub fifths: i8,
}

/// The key in force throughout `measure`.
pub fn key_at(score: &Score, measure: usize) -> i8 {
    score
        .notation
        .keys
        .iter()
        .rev()
        .find(|change| change.measure <= measure)
        .map_or(score.key_fifths, |change| change.fifths)
}

/// The key that starts at `measure` when it differs from the previous
/// measure's key. The opening measure never reports a change.
pub fn change_at(score: &Score, measure: usize) -> Option<(i8, i8)> {
    if measure == 0 {
        return None;
    }
    let (old, new) = (key_at(score, measure - 1), key_at(score, measure));
    (old != new).then_some((old, new))
}

/// Set the key from `measure` onward, until the next existing change. Measure
/// zero edits the opening key. Redundant changes are removed.
pub fn set(score: &mut Score, measure: usize, fifths: i8) -> Result<(), String> {
    if !(-7..=7).contains(&fifths) {
        return Err("Key signature must have between seven flats and seven sharps.".into());
    }
    if measure >= score.measure_count() {
        return Err("Choose an existing measure for the key change.".into());
    }
    let mut candidate = score.clone();
    if measure == 0 {
        candidate.key_fifths = fifths;
    } else {
        let keys = &mut candidate.notation.keys;
        keys.retain(|change| change.measure != measure);
        keys.push(KeyChange { measure, fifths });
        keys.sort_by_key(|change| change.measure);
    }
    normalize(&mut candidate);
    candidate.validate()?;
    *score = candidate;
    Ok(())
}

/// Remove the change that starts at `measure`, so the previous key continues.
pub fn clear(score: &mut Score, measure: usize) -> bool {
    let before = score.notation.keys.len();
    score
        .notation
        .keys
        .retain(|change| change.measure != measure);
    normalize(score);
    score.notation.keys.len() != before
}

/// Sort changes, keep the last change per measure, and drop changes that
/// restate the key already in force.
pub fn normalize(score: &mut Score) {
    let keys = &mut score.notation.keys;
    keys.sort_by_key(|change| change.measure);
    let mut kept: Vec<KeyChange> = Vec::with_capacity(keys.len());
    for change in keys.drain(..) {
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
    let mut current = score.key_fifths;
    kept.retain(|change| {
        let differs = change.fifths != current;
        current = change.fifths;
        differs
    });
    *keys = kept;
}

/// Rebuild key changes after measures are inserted, deleted or reordered.
/// `old_keys[m]` is the key that was in force in old measure `m`, and
/// `mapping[m]` is that measure's new index, if it survives. Surviving music
/// keeps its key; inserted measures continue the key before them.
pub fn remap(score: &mut Score, old_keys: &[i8], mapping: &[Option<usize>]) {
    let count = score.measure_count();
    let mut sources = vec![None; count];
    for (old, new) in mapping.iter().enumerate() {
        if let Some(new) = new.filter(|new| *new < count) {
            sources[new] = Some(old);
        }
    }
    let opening = sources[0].map_or(score.key_fifths, |old| old_keys[old]);
    let mut current = opening;
    let mut changes = Vec::new();
    for (measure, source) in sources.iter().enumerate().skip(1) {
        let Some(old) = source else { continue };
        let key = old_keys[*old];
        if key != current {
            changes.push(KeyChange {
                measure,
                fifths: key,
            });
            current = key;
        }
    }
    score.key_fifths = opening;
    score.notation.keys = changes;
}

pub fn validate(score: &Score) -> Result<(), String> {
    let count = score.measure_count();
    let mut previous = 0;
    for change in &score.notation.keys {
        if !(-7..=7).contains(&change.fifths) {
            return Err("Key changes must have between seven flats and seven sharps.".into());
        }
        if change.measure == 0 || change.measure >= count {
            return Err("Key changes must start on a later existing measure.".into());
        }
        if change.measure <= previous {
            return Err("Key changes must be in measure order, one per measure.".into());
        }
        previous = change.measure;
    }
    Ok(())
}

/// Accidentals of the outgoing key that the new key does not keep, in
/// key-signature order. Those positions are cancelled with naturals.
pub fn cancelled(old: i8, new: i8) -> usize {
    if old == 0 || (old > 0) != (new > 0) || new == 0 {
        old.unsigned_abs() as usize
    } else {
        old.unsigned_abs().saturating_sub(new.unsigned_abs()) as usize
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
    fn changes_apply_until_the_next_change() {
        let mut score = score();
        score.key_fifths = 1;
        set(&mut score, 2, -3).unwrap();
        set(&mut score, 5, 0).unwrap();
        let keys = (0..8).map(|m| key_at(&score, m)).collect::<Vec<_>>();
        assert_eq!(keys, [1, 1, -3, -3, -3, 0, 0, 0]);
        assert_eq!(change_at(&score, 2), Some((1, -3)));
        assert_eq!(change_at(&score, 3), None);
        assert_eq!(change_at(&score, 0), None);
    }

    #[test]
    fn redundant_changes_and_the_opening_measure_are_normalized() {
        let mut score = score();
        set(&mut score, 3, 2).unwrap();
        set(&mut score, 3, 0).unwrap();
        assert!(
            score.notation.keys.is_empty(),
            "restating C major is redundant"
        );
        set(&mut score, 3, 2).unwrap();
        set(&mut score, 0, 2).unwrap();
        assert_eq!(score.key_fifths, 2);
        assert!(score.notation.keys.is_empty(), "opening key now matches");
        assert!(set(&mut score, 9, 1).is_err());
        assert!(set(&mut score, 2, 8).is_err());
    }

    #[test]
    fn clearing_restores_the_previous_key() {
        let mut score = score();
        set(&mut score, 2, 3).unwrap();
        set(&mut score, 4, -2).unwrap();
        assert!(clear(&mut score, 2));
        assert_eq!(key_at(&score, 3), 0);
        assert_eq!(key_at(&score, 4), -2);
        assert!(!clear(&mut score, 2));
    }

    #[test]
    fn cancellation_follows_conventional_practice() {
        assert_eq!(cancelled(4, 2), 2, "fewer sharps cancel the dropped ones");
        assert_eq!(cancelled(2, 4), 0, "more sharps cancel nothing");
        assert_eq!(cancelled(3, -2), 3, "switching type cancels all");
        assert_eq!(cancelled(-5, 0), 5, "C major cancels all");
        assert_eq!(cancelled(0, 3), 0);
    }

    #[test]
    fn invalid_saved_changes_are_rejected() {
        let mut score = score();
        score.notation.keys = vec![KeyChange {
            measure: 0,
            fifths: 2,
        }];
        assert!(validate(&score).is_err());
        score.notation.keys = vec![
            KeyChange {
                measure: 3,
                fifths: 2,
            },
            KeyChange {
                measure: 2,
                fifths: 1,
            },
        ];
        assert!(validate(&score).is_err());
        score.notation.keys = vec![KeyChange {
            measure: 2,
            fifths: 9,
        }];
        assert!(validate(&score).is_err());
    }

    #[test]
    fn inserted_and_deleted_measures_keep_each_bar_in_its_key() {
        let mut score = score();
        set(&mut score, 2, 3).unwrap();
        set(&mut score, 5, -1).unwrap();
        crate::editing::insert_measures(&mut score, 2, 2).unwrap();
        let keys = (0..10).map(|m| key_at(&score, m)).collect::<Vec<_>>();
        assert_eq!(keys, [0, 0, 0, 0, 3, 3, 3, -1, -1, -1]);
        // Deleting the bars that held the change keeps later music in A major.
        crate::editing::delete_measures(&mut score, 3, 4).unwrap();
        let keys = (0..8).map(|m| key_at(&score, m)).collect::<Vec<_>>();
        assert_eq!(keys, [0, 0, 0, 3, 3, -1, -1, -1]);
        // Deleting the opening bars moves the surviving key to the start.
        crate::editing::delete_measures(&mut score, 0, 3).unwrap();
        assert_eq!(score.key_fifths, 3);
        assert_eq!(
            score.notation.keys,
            [KeyChange {
                measure: 1,
                fifths: -1
            }]
        );
        score.validate().unwrap();
    }

    #[test]
    fn saved_documents_without_changes_are_unchanged_and_changes_persist() {
        let mut score = score();
        let plain = serde_json::to_string(&score).unwrap();
        assert!(!plain.contains("keys"));
        set(&mut score, 3, -4).unwrap();
        let saved = serde_json::to_string(&score).unwrap();
        let restored: Score = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored.notation.keys, score.notation.keys);
        restored.validate().unwrap();
    }

    #[test]
    fn written_parts_transpose_every_key_change() {
        use crate::model::Instrument;
        use crate::parts::{Transposition, default_definitions, project};
        let mut score = Score::demo();
        score.parts[2].instrument = Instrument::Clarinet;
        score.key_fifths = -3;
        set(&mut score, 4, 0).unwrap();
        let mut part = default_definitions(&score)[1].clone();
        part.transposition = Transposition::for_instrument(Instrument::Clarinet);
        let projection = project(&score, &part).unwrap();
        assert_eq!(projection.score.key_fifths, -1);
        assert_eq!(key_at(&projection.score, 4), 2, "concert C is written D");
    }

    #[test]
    fn a_key_change_inside_a_system_gets_room_and_cancelling_naturals() {
        use crate::engraving::{EngravingOptions, engrave};
        let mut score = Score::blank();
        score.key_fifths = 4;
        let before = engrave(&score, &EngravingOptions::default());
        set(&mut score, 2, 1).unwrap();
        let after = engrave(&score, &EngravingOptions::default());
        let lead = |pages: &[crate::engraving::Page]| {
            let region = pages[0]
                .staves
                .iter()
                .find(|region| region.part == 0 && region.measure == 2)
                .unwrap();
            region.content_x - region.x
        };
        // Three naturals cancel C♯, G♯ and D♯; F♯ remains for G major.
        assert!(lead(&after) >= lead(&before) + 4.0 * 7.0);
        let svg = crate::engraving::svg(&after[0]);
        assert_ne!(svg, crate::engraving::svg(&before[0]));
    }

    #[test]
    fn a_system_ending_before_a_change_carries_courtesy_signatures() {
        use crate::engraving::{EngravingOptions, engrave};
        use crate::layout::SystemBreak;
        let mut score = score();
        score.notation.layout.breaks.push(SystemBreak {
            before: 2,
            page: false,
        });
        let last_bar_end = |score: &Score| {
            let pages = engrave(score, &EngravingOptions::default());
            let region = pages[0]
                .staves
                .iter()
                .find(|region| region.part == 0 && region.measure == 1)
                .unwrap()
                .clone();
            region.x + region.width
        };
        let plain = last_bar_end(&score);
        set(&mut score, 2, -3).unwrap();
        let with_key = last_bar_end(&score);
        crate::meters::set(&mut score, 2, 3, 4).unwrap();
        let with_both = last_bar_end(&score);
        // The final barline moves left to leave room after it.
        assert!(with_key <= plain - 3.0 * 7.0, "{plain} {with_key}");
        assert!(with_both <= with_key - 11.0, "{with_key} {with_both}");
        // A change inside a system needs no courtesy space at the system end.
        let mut inside = self::tests::score();
        set(&mut inside, 1, -3).unwrap();
        inside.notation.layout.breaks.push(SystemBreak {
            before: 2,
            page: false,
        });
        assert_eq!(last_bar_end(&inside), plain);
    }
}

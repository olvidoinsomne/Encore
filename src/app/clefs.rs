//! Clef change dialog: set or remove the clef that starts at a measure on the
//! active staff.
use super::*;

#[derive(Default)]
pub(super) struct Editor {
    pub open: bool,
    part: usize,
    /// One-based measure number shown to the user.
    measure: usize,
    /// One-based beat within the measure; 1 changes at the barline.
    beat: f32,
    clef: Option<Clef>,
}

const CLEFS: [Clef; 10] = Clef::ALL;

fn clef_name(clef: Clef) -> &'static str {
    clef.name()
}

/// A one-based beat in `measure` as a tick, on a quarter-beat grid.
fn beat_tick(score: &encore::model::Score, measure: usize, beat: f32) -> u32 {
    let beat_ticks = score.beat_ticks_at(measure).max(1);
    let grid = (beat_ticks / 4).max(1);
    let tick = ((beat.max(1.0) - 1.0) * beat_ticks as f32 / grid as f32).round() as u32 * grid;
    tick.min(score.measure_ticks_at(measure).saturating_sub(1))
}

impl EncoreApp {
    pub(super) fn open_clefs(&mut self) {
        if !self.allow_source_edit() {
            return;
        }
        let (part, measure) = self
            .selected
            .map_or((self.active_part, self.cursor_measure), |s| {
                (s.part, s.measure)
            });
        // Start at the selected note, or at the entry cursor.
        let tick = self
            .selected_entry()
            .map_or(self.cursor_tick, |note| note.start);
        if self
            .score
            .parts
            .get(part)
            .is_none_or(|staff| staff.percussion.is_some())
        {
            self.status = "Choose a pitched staff for a clef change.".into();
            return;
        }
        self.clefs_editor = Editor {
            open: true,
            part,
            measure: measure + 1,
            beat: 1.0 + tick as f32 / self.score.beat_ticks_at(measure) as f32,
            clef: Some(encore::clefs::clef_at_tick(
                &self.score,
                part,
                measure,
                tick,
            )),
        };
    }

    pub(super) fn clefs_window(&mut self, ctx: &egui::Context) {
        if !self.clefs_editor.open {
            return;
        }
        let part = self.clefs_editor.part;
        let Some(staff) = self.score.parts.get(part) else {
            self.clefs_editor.open = false;
            return;
        };
        let staff_name = if staff.name.trim().is_empty() {
            staff.instrument.name().to_owned()
        } else {
            staff.name.clone()
        };
        let mut open = true;
        let count = self.score.measure_count().max(1);
        let mut apply = false;
        let mut remove = false;
        egui::Window::new("Clef change")
            .open(&mut open)
            .resizable(false)
            .show(ctx, |ui| {
                let editor = &mut self.clefs_editor;
                ui.label(egui::RichText::new(&staff_name).strong());
                egui::Grid::new("clef-change")
                    .spacing([15.0, 12.0])
                    .show(ui, |ui| {
                        ui.label("Starts at measure");
                        ui.add(egui::DragValue::new(&mut editor.measure).range(1..=count));
                        ui.end_row();
                        let bar = editor.measure.clamp(1, count) - 1;
                        let beats = self.score.measure_ticks_at(bar) as f32
                            / self.score.beat_ticks_at(bar) as f32;
                        ui.label("Beat");
                        ui.add(
                            egui::DragValue::new(&mut editor.beat)
                                .range(1.0..=beats + 0.75)
                                .speed(0.25),
                        );
                        ui.end_row();
                        ui.label("Clef");
                        let current = editor.clef.unwrap_or(Clef::Treble);
                        egui::ComboBox::from_id_salt("clef-change-clef")
                            .selected_text(clef_name(current))
                            .show_ui(ui, |ui| {
                                for clef in CLEFS {
                                    ui.selectable_value(&mut editor.clef, Some(clef), clef_name(clef));
                                }
                            });
                        ui.end_row();
                    });
                let measure = editor.measure.clamp(1, count) - 1;
                let tick = beat_tick(&self.score, measure, editor.beat);
                let starts_here = (measure > 0 || tick > 0)
                    && self
                        .score
                        .notation
                        .clefs
                        .iter()
                        .any(|change| {
                            change.part == part && change.measure == measure && change.tick == tick
                        });
                ui.label(
                    egui::RichText::new(format!(
                        "Measure {} uses the {} clef. Notes keep their pitches; the new clef lasts until this staff's next clef change.",
                        measure + 1,
                        clef_name(encore::clefs::clef_at_tick(&self.score, part, measure, tick)).to_lowercase()
                    ))
                    .size(12.0),
                );
                ui.horizontal(|ui| {
                    if ui.button("Apply clef").clicked() {
                        apply = true;
                    }
                    if ui
                        .add_enabled(starts_here, egui::Button::new("Remove clef change"))
                        .clicked()
                    {
                        remove = true;
                    }
                });
            });
        let measure = self.clefs_editor.measure.clamp(1, count) - 1;
        let tick = beat_tick(&self.score, measure, self.clefs_editor.beat);
        if apply && let Some(clef) = self.clefs_editor.clef {
            match encore::clefs::set_at(&mut self.score, part, measure, tick, clef) {
                Ok(()) => {
                    self.status = format!(
                        "{} clef on {staff_name} from measure {}.",
                        clef_name(clef),
                        measure + 1
                    );
                }
                Err(error) => self.status = error,
            }
        }
        if remove && encore::clefs::clear_at(&mut self.score, part, measure, tick) {
            self.clefs_editor.clef = Some(encore::clefs::clef_at_tick(
                &self.score,
                part,
                measure,
                tick,
            ));
            self.status = format!("Removed the clef change at measure {}.", measure + 1);
        }
        if !open {
            self.clefs_editor.open = false;
        }
    }
}

#[cfg(test)]
impl EncoreApp {
    pub(super) fn clefs_editor_set_clef_for_test(&mut self, clef: Clef) {
        self.clefs_editor.clef = Some(clef);
    }
}

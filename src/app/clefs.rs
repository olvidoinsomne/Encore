//! Clef change dialog: set or remove the clef that starts at a measure on the
//! active staff.
use super::*;

#[derive(Default)]
pub(super) struct Editor {
    pub open: bool,
    part: usize,
    /// One-based measure number shown to the user.
    measure: usize,
    clef: Option<Clef>,
}

const CLEFS: [Clef; 3] = [Clef::Treble, Clef::Bass, Clef::Alto];

fn clef_name(clef: Clef) -> &'static str {
    match clef {
        Clef::Treble => "Treble",
        Clef::Bass => "Bass",
        Clef::Alto => "Alto",
    }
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
            clef: Some(encore::clefs::clef_at(&self.score, part, measure)),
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
                let starts_here = measure > 0
                    && self
                        .score
                        .notation
                        .clefs
                        .iter()
                        .any(|change| change.part == part && change.measure == measure);
                ui.label(
                    egui::RichText::new(format!(
                        "Measure {} uses the {} clef. Notes keep their pitches; the new clef lasts until this staff's next clef change.",
                        measure + 1,
                        clef_name(encore::clefs::clef_at(&self.score, part, measure)).to_lowercase()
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
        if apply && let Some(clef) = self.clefs_editor.clef {
            match encore::clefs::set(&mut self.score, part, measure, clef) {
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
        if remove && encore::clefs::clear(&mut self.score, part, measure) {
            self.clefs_editor.clef = Some(encore::clefs::clef_at(&self.score, part, measure));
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

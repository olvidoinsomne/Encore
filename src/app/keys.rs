//! Key change dialog: set or remove the key that starts at a measure.
use super::*;

#[derive(Default)]
pub(super) struct Editor {
    pub open: bool,
    /// One-based measure number shown to the user.
    measure: usize,
    fifths: i8,
}

impl EncoreApp {
    pub(super) fn open_keys(&mut self) {
        if !self.allow_source_edit() {
            return;
        }
        let measure = self
            .selected
            .map_or(self.cursor_measure, |selected| selected.measure);
        self.keys_editor = Editor {
            open: true,
            measure: measure + 1,
            fifths: encore::keys::key_at(&self.score, measure),
        };
    }

    pub(super) fn keys_window(&mut self, ctx: &egui::Context) {
        if !self.keys_editor.open {
            return;
        }
        let mut open = true;
        let count = self.score.measure_count().max(1);
        let mut apply = false;
        let mut remove = false;
        egui::Window::new("Key change")
            .open(&mut open)
            .resizable(false)
            .show(ctx, |ui| {
                let editor = &mut self.keys_editor;
                egui::Grid::new("key-change")
                    .spacing([15.0, 12.0])
                    .show(ui, |ui| {
                        ui.label("Starts at measure");
                        ui.add(egui::DragValue::new(&mut editor.measure).range(1..=count));
                        ui.end_row();
                        ui.label("Key signature");
                        egui::ComboBox::from_id_salt("key-change-fifths")
                            .selected_text(key_name(editor.fifths))
                            .show_ui(ui, |ui| {
                                for fifths in -7..=7 {
                                    ui.selectable_value(
                                        &mut editor.fifths,
                                        fifths,
                                        key_name(fifths),
                                    );
                                }
                            });
                        ui.end_row();
                    });
                let measure = editor.measure.clamp(1, count) - 1;
                let current = encore::keys::key_at(&self.score, measure);
                let starts_here = measure == 0
                    || self
                        .score
                        .notation
                        .keys
                        .iter()
                        .any(|change| change.measure == measure);
                ui.label(
                    egui::RichText::new(format!(
                        "Measure {} is in {}. The new key lasts until the next key change.",
                        measure + 1,
                        key_name(current)
                    ))
                    .size(12.0),
                );
                ui.horizontal(|ui| {
                    if ui.button("Apply").clicked() {
                        apply = true;
                    }
                    if ui
                        .add_enabled(
                            measure > 0 && starts_here,
                            egui::Button::new("Remove change"),
                        )
                        .clicked()
                    {
                        remove = true;
                    }
                });
            });
        let measure = self.keys_editor.measure.clamp(1, count) - 1;
        if apply {
            match encore::keys::set(&mut self.score, measure, self.keys_editor.fifths) {
                Ok(()) => {
                    self.status = if measure == 0 {
                        format!("Opening key set to {}.", key_name(self.keys_editor.fifths))
                    } else {
                        format!(
                            "{} from measure {}.",
                            key_name(self.keys_editor.fifths),
                            measure + 1
                        )
                    };
                }
                Err(error) => self.status = error,
            }
        }
        if remove && encore::keys::clear(&mut self.score, measure) {
            self.keys_editor.fifths = encore::keys::key_at(&self.score, measure);
            self.status = format!("Removed the key change at measure {}.", measure + 1);
        }
        if !open {
            self.keys_editor.open = false;
        }
    }
}

#[cfg(test)]
impl EncoreApp {
    pub(super) fn keys_editor_set_fifths_for_test(&mut self, fifths: i8) {
        self.keys_editor.fifths = fifths;
    }
}

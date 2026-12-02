//! Time signature change dialog: set or remove the meter that starts at a
//! measure.
use super::*;

#[derive(Default)]
pub(super) struct Editor {
    pub open: bool,
    /// One-based measure number shown to the user.
    measure: usize,
    numerator: u8,
    denominator: u8,
}

impl EncoreApp {
    pub(super) fn open_meters(&mut self) {
        if !self.allow_source_edit() {
            return;
        }
        let measure = self
            .selected
            .map_or(self.cursor_measure, |selected| selected.measure);
        let (numerator, denominator) = self.score.meter_at(measure);
        self.meters_editor = Editor {
            open: true,
            measure: measure + 1,
            numerator,
            denominator,
        };
    }

    pub(super) fn meters_window(&mut self, ctx: &egui::Context) {
        if !self.meters_editor.open {
            return;
        }
        let mut open = true;
        let count = self.score.measure_count().max(1);
        let mut apply = false;
        let mut remove = false;
        egui::Window::new("Time signature change")
            .open(&mut open)
            .resizable(false)
            .show(ctx, |ui| {
                let editor = &mut self.meters_editor;
                egui::Grid::new("meter-change")
                    .spacing([15.0, 12.0])
                    .show(ui, |ui| {
                        ui.label("Starts at measure");
                        ui.add(egui::DragValue::new(&mut editor.measure).range(1..=count));
                        ui.end_row();
                        ui.label("Time signature");
                        ui.horizontal(|ui| {
                            ui.add(egui::DragValue::new(&mut editor.numerator).range(1..=32));
                            ui.label("/");
                            egui::ComboBox::from_id_salt("meter-change-denominator")
                                .selected_text(editor.denominator.to_string())
                                .show_ui(ui, |ui| {
                                    for d in [1, 2, 4, 8, 16, 32, 64, 128] {
                                        ui.selectable_value(&mut editor.denominator, d, d.to_string());
                                    }
                                });
                        });
                        ui.end_row();
                    });
                let measure = editor.measure.clamp(1, count) - 1;
                let (numerator, denominator) = self.score.meter_at(measure);
                let starts_here = measure > 0
                    && self
                        .score
                        .notation
                        .meters
                        .iter()
                        .any(|change| change.measure == measure);
                ui.label(
                    egui::RichText::new(format!(
                        "Measure {} is in {numerator}/{denominator}. The new meter lasts until the next time signature; music already in those measures must fit.",
                        measure + 1
                    ))
                    .size(12.0),
                );
                ui.horizontal(|ui| {
                    if ui.button("Apply time signature").clicked() {
                        apply = true;
                    }
                    if ui
                        .add_enabled(starts_here, egui::Button::new("Remove time signature"))
                        .clicked()
                    {
                        remove = true;
                    }
                });
            });
        let measure = self.meters_editor.measure.clamp(1, count) - 1;
        if apply {
            let (numerator, denominator) =
                (self.meters_editor.numerator, self.meters_editor.denominator);
            self.status =
                match encore::meters::set(&mut self.score, measure, numerator, denominator) {
                    Ok(()) => format!("{numerator}/{denominator} from measure {}.", measure + 1),
                    Err(error) => error,
                };
        }
        if remove {
            self.status = match encore::meters::clear(&mut self.score, measure) {
                Ok(true) => {
                    (self.meters_editor.numerator, self.meters_editor.denominator) =
                        self.score.meter_at(measure);
                    format!("Removed the time signature at measure {}.", measure + 1)
                }
                Ok(false) => "No time signature starts at that measure.".into(),
                Err(error) => error,
            };
        }
        if !open {
            self.meters_editor.open = false;
        }
        self.clamp_cursor();
    }
}

#[cfg(test)]
impl EncoreApp {
    pub(super) fn meters_editor_set_for_test(&mut self, numerator: u8, denominator: u8) {
        self.meters_editor.numerator = numerator;
        self.meters_editor.denominator = denominator;
    }
}

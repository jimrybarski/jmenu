//! The egui front end: renders a [`Spec`] against a [`State`] and reports
//! whether the user submitted.
//!
//! Layout: the widgets live in a scroll area; the Submit button sits in a
//! bottom panel outside it, so it stays visible however long the form is.

use std::cell::RefCell;
use std::rc::Rc;

use egui_extras::DatePickerButton;
use jiff::Zoned;
use serde_json::{Map, Value as Json};

use crate::error::AppError;
use crate::schema::{FileMode, Spec, Widget};
use crate::state::{State, Value};

/// Window size used for any dimension the input leaves unspecified.
const DEFAULT_SIZE: [f32; 2] = [480.0, 600.0];

/// Factor applied to egui's default text sizes, which are small for a
/// dialog-style window.
const TEXT_SCALE: f32 = 2.0;

/// Fill color of the Submit button (#D55E00, a vermillion that is
/// distinguishable under common forms of color blindness).
const SUBMIT_COLOR: egui::Color32 = egui::Color32::from_rgb(0xD5, 0x5E, 0x00);

/// What the user submitted: the output object, or `None` if the window was
/// closed (or Esc pressed) without submitting.
pub type Outcome = Option<Map<String, Json>>;

/// Shared slot the app writes the result into. eframe takes ownership of the
/// app and drops it when the window closes, so the result must live outside it.
type OutcomeSlot = Rc<RefCell<Outcome>>;

/// Opens the window and blocks until it closes.
pub fn run(spec: Spec) -> Result<Outcome, AppError> {
    let state = State::new(&spec, Zoned::now().date());
    let outcome_slot: OutcomeSlot = Rc::default();

    let size = [
        spec.width.unwrap_or(DEFAULT_SIZE[0]),
        spec.height.unwrap_or(DEFAULT_SIZE[1]),
    ];
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(size),
        ..Default::default()
    };

    let auto_fit = AutoFit {
        width: spec.width.is_none(),
        height: spec.height.is_none(),
        frames_left: FIT_FRAMES,
    };

    let title = spec.title.clone();
    let app_slot = Rc::clone(&outcome_slot);
    eframe::run_native(
        &title,
        options,
        Box::new(move |creation_context| {
            creation_context.egui_ctx.all_styles_mut(scale_text);
            Ok(Box::new(JmenuApp {
                spec,
                state,
                outcome_slot: app_slot,
                auto_fit,
            }))
        }),
    )?;

    Ok(outcome_slot.take())
}

/// Multiplies egui's default font sizes (and the minimum widget height, so
/// larger text isn't cramped inside buttons and text boxes) by [`TEXT_SCALE`].
fn scale_text(style: &mut egui::Style) {
    for font_id in style.text_styles.values_mut() {
        font_id.size *= TEXT_SCALE;
    }
    style.spacing.interact_size.y *= TEXT_SCALE;
}

/// The running application.
#[derive(Debug)]
struct JmenuApp {
    spec: Spec,
    state: State,
    outcome_slot: OutcomeSlot,
    auto_fit: AutoFit,
}

impl eframe::App for JmenuApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Esc cancels; the slot stays `None`, which the caller reports as a
        // cancellation.
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        egui::Panel::bottom("submit").show(ui, |ui| {
            ui.add_space(4.0);
            let submit_button =
                egui::Button::new(egui::RichText::new("Submit").color(egui::Color32::WHITE))
                    .fill(SUBMIT_COLOR);
            let submit = ui.add_sized([ui.available_width(), 30.0], submit_button);
            ui.add_space(4.0);
            if submit.clicked() {
                *self.outcome_slot.borrow_mut() = Some(self.state.to_json());
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });

        let mut widest_row: f32 = 0.0;
        let scroll_output = egui::CentralPanel::default()
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (index, widget) in self.spec.widgets.iter().enumerate() {
                            // A rule between consecutive widgets (not before the
                            // first) visually separates rows.
                            if index > 0 {
                                ui.separator();
                            }
                            let row = ui.horizontal(|ui| show_widget(ui, widget, &mut self.state));
                            widest_row = widest_row.max(row.response.rect.width());
                        }
                    })
            })
            .inner;

        if self.auto_fit.frames_left > 0 {
            self.auto_fit.frames_left -= 1;
            self.auto_fit.apply(&ctx, &scroll_output, widest_row);
        }
    }
}

/// Number of initial frames during which an unspecified window dimension is
/// re-fitted to its content. egui's layout needs a couple of frames to settle
/// (fonts load, the first frame is measured at the default size), and we stop
/// afterwards so later edits (e.g. a longer file path) don't make the window
/// jump around under the user.
const FIT_FRAMES: u8 = 8;

/// Fraction of the monitor's size beyond which an auto-fitted window stops
/// growing and the content scrolls instead.
const MAX_MONITOR_FRACTION: f32 = 0.9;

/// Shrink-to-fit state for dimensions the input didn't specify.
#[derive(Debug, Clone, Copy)]
struct AutoFit {
    /// Fit the window width to the widest row.
    width: bool,
    /// Fit the window height to the total content height.
    height: bool,
    /// Frames of fitting remaining.
    frames_left: u8,
}

impl AutoFit {
    /// Fits the window to its content. The content's natural size is
    /// measured, then the window's fixed overhead (panel margins and the
    /// Submit bar, i.e. window size minus scroll-area size) is added back.
    ///
    /// Width comes from the widest row rather than the scroll area's content
    /// size, because separators stretch to the full available width and would
    /// stop the window from ever shrinking.
    fn apply(
        &self,
        ctx: &egui::Context,
        scroll_output: &egui::scroll_area::ScrollAreaOutput<()>,
        widest_row: f32,
    ) {
        let current = ctx.content_rect().size();
        let overhead = current - scroll_output.inner_rect.size();

        let mut target = current;
        if self.width {
            target.x = widest_row + overhead.x;
        }
        if self.height {
            target.y = scroll_output.content_size.y + overhead.y;
        }
        if let Some(monitor_size) = ctx.input(|input| input.viewport().monitor_size) {
            target = target.min(monitor_size * MAX_MONITOR_FRACTION);
        }

        // Ignore sub-pixel differences, which would otherwise trigger
        // endless resizes.
        if (target - current).abs().max_elem() > 1.0 {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(target));
        }
        ctx.request_repaint();
    }
}

/// Draws one widget (and, for rows, its children) into a horizontal layout.
fn show_widget(ui: &mut egui::Ui, widget: &Widget, state: &mut State) {
    match widget {
        Widget::Label { text } => {
            ui.label(text);
        }
        Widget::Row { children } => {
            for child in children {
                show_widget(ui, child, state);
            }
        }
        Widget::ButtonGroup {
            id, label, options, ..
        } => {
            show_caption(ui, label.as_deref());
            if let Some(Value::Choice(selected)) = state.value_mut(id) {
                for option in options {
                    let is_selected = selected.as_deref() == Some(option.as_str());
                    if ui.selectable_label(is_selected, option).clicked() {
                        *selected = Some(option.clone());
                    }
                }
            }
        }
        Widget::Radio {
            id, label, options, ..
        } => {
            show_caption(ui, label.as_deref());
            if let Some(Value::Choice(selected)) = state.value_mut(id) {
                for option in options {
                    let is_selected = selected.as_deref() == Some(option.as_str());
                    if ui.radio(is_selected, option).clicked() {
                        *selected = Some(option.clone());
                    }
                }
            }
        }
        Widget::Dropdown {
            id, label, options, ..
        } => {
            show_caption(ui, label.as_deref());
            if let Some(Value::Choice(selected)) = state.value_mut(id) {
                egui::ComboBox::from_id_salt(id)
                    .selected_text(selected.as_deref().unwrap_or(""))
                    .show_ui(ui, |ui| {
                        for option in options {
                            let is_selected = selected.as_deref() == Some(option.as_str());
                            if ui.selectable_label(is_selected, option).clicked() {
                                *selected = Some(option.clone());
                            }
                        }
                    });
            }
        }
        Widget::Checkbox { id, label, .. } => {
            if let Some(Value::Bool(checked)) = state.value_mut(id) {
                ui.checkbox(checked, label);
            }
        }
        Widget::Slider {
            id,
            label,
            min,
            max,
            step,
            ..
        } => {
            show_caption(ui, label.as_deref());
            if let Some(Value::Number { value, integer }) = state.value_mut(id) {
                let mut slider = egui::Slider::new(value, *min..=*max);
                if *integer {
                    slider = slider.integer();
                }
                if let Some(step) = step {
                    slider = slider.step_by(*step);
                }
                ui.add(slider);
            }
        }
        Widget::Text {
            id,
            label,
            multiline,
            ..
        } => {
            show_caption(ui, label.as_deref());
            if let Some(Value::Text(text)) = state.value_mut(id) {
                if *multiline {
                    ui.text_edit_multiline(text);
                } else {
                    ui.text_edit_singleline(text);
                }
            }
        }
        Widget::Date { id, label, .. } => {
            show_caption(ui, label.as_deref());
            if let Some(Value::Date(date)) = state.value_mut(id) {
                ui.add(DatePickerButton::new(date).id_salt(id));
            }
        }
        Widget::File {
            id, label, mode, ..
        } => {
            show_caption(ui, label.as_deref());
            if let Some(Value::Path(path)) = state.value_mut(id) {
                let shown = path
                    .as_ref()
                    .map_or_else(|| "(none)".to_owned(), |path| path.display().to_string());
                ui.label(shown);
                // The native dialog blocks the UI thread until dismissed,
                // which is acceptable here: the window has nothing else to
                // animate while the user is choosing a file.
                if ui.button("Browse…").clicked() {
                    let dialog = rfd::FileDialog::new();
                    let picked = match mode {
                        FileMode::Open => dialog.pick_file(),
                        FileMode::Save => dialog.save_file(),
                        FileMode::Directory => dialog.pick_folder(),
                    };
                    // Cancelling the dialog keeps the previous selection.
                    if picked.is_some() {
                        *path = picked;
                    }
                }
            }
        }
    }
}

/// Draws a widget's optional caption in front of it.
fn show_caption(ui: &mut egui::Ui, label: Option<&str>) {
    if let Some(label) = label {
        ui.label(label);
    }
}

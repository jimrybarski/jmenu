//! The JSON input format: what a calling script sends to jmenu to describe
//! the window, and the validation that guarantees the rest of the program can
//! trust it.
//!
//! Example input:
//!
//! ```json
//! {
//!   "title": "New classes",
//!   "width": 700,
//!   "widgets": [
//!     {"type": "row", "children": [
//!       {"type": "label", "text": "Intro to Welding"},
//!       {"type": "button_group", "id": "welding",
//!        "options": ["Ignore forever", "Dismiss", "Open"], "default": "Dismiss"}
//!     ]}
//!   ]
//! }
//! ```

use std::collections::HashSet;
use std::path::PathBuf;

use jiff::civil::Date;
use serde::{Deserialize, Deserializer};

use crate::error::SpecError;

/// A complete window description.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// Window title. Required so that the user knows which script opened the
    /// window.
    pub title: String,
    /// Initial window width in logical pixels; a default is used if absent.
    #[serde(default)]
    pub width: Option<f32>,
    /// Initial window height in logical pixels; a default is used if absent.
    #[serde(default)]
    pub height: Option<f32>,
    /// Widgets in top-to-bottom display order.
    pub widgets: Vec<Widget>,
}

/// Which kind of file-system selection a [`Widget::File`] makes.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileMode {
    /// Pick an existing file.
    #[default]
    Open,
    /// Pick a (possibly new) file path to save to.
    Save,
    /// Pick an existing directory.
    Directory,
}

/// One element of the window. Input widgets carry a required `id`, which is
/// the key under which their value appears in the output JSON.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Widget {
    /// Static text. Produces no output.
    Label {
        /// The text to display.
        text: String,
    },
    /// Lays its children out on one horizontal line. Produces no output
    /// itself; children's values appear individually.
    Row {
        /// Widgets to place side by side.
        children: Vec<Widget>,
    },
    /// A set of mutually exclusive buttons, behaving like a radio group (they
    /// do not submit). Output: the chosen option, or `null` if none.
    ButtonGroup {
        /// Output key.
        id: String,
        /// Optional caption shown before the buttons.
        #[serde(default)]
        label: Option<String>,
        /// Button captions; also the possible output values.
        options: Vec<String>,
        /// Option selected initially; none if absent.
        #[serde(default)]
        default: Option<String>,
    },
    /// Radio buttons. Output: the chosen option, or `null` if none.
    Radio {
        /// Output key.
        id: String,
        /// Optional caption shown before the radio buttons.
        #[serde(default)]
        label: Option<String>,
        /// Choices; also the possible output values.
        options: Vec<String>,
        /// Option selected initially; none if absent.
        #[serde(default)]
        default: Option<String>,
    },
    /// A tick box. Output: boolean.
    Checkbox {
        /// Output key.
        id: String,
        /// Text next to the box.
        label: String,
        /// Initial state; unchecked if absent.
        #[serde(default)]
        default: bool,
    },
    /// A numeric slider. Output: number (a JSON integer if `integer`).
    Slider {
        /// Output key.
        id: String,
        /// Optional caption shown before the slider.
        #[serde(default)]
        label: Option<String>,
        /// Smallest selectable value.
        min: f64,
        /// Largest selectable value.
        max: f64,
        /// Granularity of selectable values; continuous if absent.
        #[serde(default)]
        step: Option<f64>,
        /// Initial value; `min` if absent.
        #[serde(default)]
        default: Option<f64>,
        /// Round to whole numbers and emit a JSON integer.
        #[serde(default)]
        integer: bool,
    },
    /// A drop-down menu. Output: the chosen option, or `null` if none.
    Dropdown {
        /// Output key.
        id: String,
        /// Optional caption shown before the menu.
        #[serde(default)]
        label: Option<String>,
        /// Menu entries; also the possible output values.
        options: Vec<String>,
        /// Option selected initially; none if absent.
        #[serde(default)]
        default: Option<String>,
    },
    /// A text box. Output: string.
    Text {
        /// Output key.
        id: String,
        /// Optional caption shown before the box.
        #[serde(default)]
        label: Option<String>,
        /// Initial contents; empty if absent.
        #[serde(default)]
        default: String,
        /// Use a multi-line editor instead of a single-line one.
        #[serde(default)]
        multiline: bool,
    },
    /// A date picker. Output: `YYYY-MM-DD` string.
    Date {
        /// Output key.
        id: String,
        /// Optional caption shown before the picker.
        #[serde(default)]
        label: Option<String>,
        /// Initial date as `YYYY-MM-DD`; today if absent. (The picker cannot
        /// represent "no date", so a value is always emitted.)
        #[serde(default, deserialize_with = "deserialize_optional_date")]
        default: Option<Date>,
    },
    /// A file or directory chooser using the native dialog. Output: path
    /// string, or `null` if nothing was chosen.
    File {
        /// Output key.
        id: String,
        /// Optional caption shown before the chooser.
        #[serde(default)]
        label: Option<String>,
        /// What kind of selection to make.
        #[serde(default)]
        mode: FileMode,
        /// Path selected initially; none if absent.
        #[serde(default)]
        default: Option<PathBuf>,
    },
}

/// Parses an optional `YYYY-MM-DD` string into a date, so malformed dates are
/// rejected at load time with a serde error rather than at display time.
fn deserialize_optional_date<'de, D>(deserializer: D) -> Result<Option<Date>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer)?
        .map(|text| text.parse::<Date>().map_err(serde::de::Error::custom))
        .transpose()
}

impl Widget {
    /// The output key, for input widgets; `None` for labels and rows.
    pub fn id(&self) -> Option<&str> {
        match self {
            Widget::Label { .. } | Widget::Row { .. } => None,
            Widget::ButtonGroup { id, .. }
            | Widget::Radio { id, .. }
            | Widget::Checkbox { id, .. }
            | Widget::Slider { id, .. }
            | Widget::Dropdown { id, .. }
            | Widget::Text { id, .. }
            | Widget::Date { id, .. }
            | Widget::File { id, .. } => Some(id),
        }
    }
}

/// Calls `visit` on every widget in display order, descending into rows
/// (the row itself is visited before its children).
pub fn walk<'a>(widgets: &'a [Widget], visit: &mut impl FnMut(&'a Widget)) {
    for widget in widgets {
        visit(widget);
        if let Widget::Row { children } = widget {
            walk(children, visit);
        }
    }
}

impl Spec {
    /// Parses and validates a JSON window description.
    pub fn from_json(text: &str) -> Result<Self, SpecError> {
        let spec: Spec = serde_json::from_str(text)?;
        spec.validate()?;
        Ok(spec)
    }

    /// Checks invariants that the type system cannot express, so later
    /// stages (state creation, rendering) never need to handle bad input.
    fn validate(&self) -> Result<(), SpecError> {
        if self.title.trim().is_empty() {
            return Err(SpecError::EmptyTitle);
        }
        for (field, size) in [("width", self.width), ("height", self.height)] {
            if size.is_some_and(|value| !value.is_finite() || value <= 0.0) {
                return Err(SpecError::InvalidWindowSize { field });
            }
        }

        // Ids must be unique because the output object is keyed by them.
        // `walk` cannot return early, so remember the first error found.
        let mut seen_ids = HashSet::new();
        let mut first_error = None;
        walk(&self.widgets, &mut |widget| {
            if first_error.is_none() {
                first_error = validate_widget(widget, &mut seen_ids).err();
            }
        });
        first_error.map_or(Ok(()), Err)
    }
}

/// Validates a single widget, recording its id in `seen_ids`.
fn validate_widget(widget: &Widget, seen_ids: &mut HashSet<String>) -> Result<(), SpecError> {
    if let Some(id) = widget.id() {
        if id.is_empty() {
            return Err(SpecError::EmptyId);
        }
        if !seen_ids.insert(id.to_owned()) {
            return Err(SpecError::DuplicateId(id.to_owned()));
        }
    }

    match widget {
        Widget::ButtonGroup {
            id,
            options,
            default,
            ..
        }
        | Widget::Radio {
            id,
            options,
            default,
            ..
        }
        | Widget::Dropdown {
            id,
            options,
            default,
            ..
        } => {
            if options.is_empty() {
                return Err(SpecError::NoOptions(id.clone()));
            }
            if let Some(default) = default
                && !options.contains(default)
            {
                return Err(SpecError::DefaultNotInOptions {
                    id: id.clone(),
                    default: default.clone(),
                });
            }
        }
        Widget::Slider {
            id,
            min,
            max,
            step,
            default,
            ..
        } => {
            let bounds_ok = min.is_finite() && max.is_finite() && min <= max;
            let step_ok = step.is_none_or(|value| value.is_finite() && value > 0.0);
            let default_ok = default.is_none_or(|value| value >= *min && value <= *max);
            if !(bounds_ok && step_ok && default_ok) {
                return Err(SpecError::InvalidSlider(id.clone()));
            }
        }
        _ => {}
    }
    Ok(())
}

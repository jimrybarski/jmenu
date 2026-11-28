//! The user's current selections, kept separate from the (immutable) [`Spec`]
//! so that the GUI can mutate values while the schema stays read-only. Also
//! knows how to serialize those selections into jmenu's output JSON.

use std::collections::HashMap;
use std::path::PathBuf;

use jiff::civil::Date;
use serde_json::{Map, Number};

use crate::schema::{Spec, Widget, walk};

/// The current value of one input widget. The variant always matches the
/// widget kind that owns it.
#[derive(Debug, Clone)]
pub enum Value {
    /// Selection among options (button group, radio, dropdown); `None` when
    /// nothing is selected.
    Choice(Option<String>),
    /// Checkbox state.
    Bool(bool),
    /// Slider position.
    Number {
        /// Current position.
        value: f64,
        /// Whether to round and emit as a JSON integer.
        integer: bool,
    },
    /// Text box contents.
    Text(String),
    /// Picked date.
    Date(Date),
    /// Picked file or directory; `None` when nothing is chosen.
    Path(Option<PathBuf>),
}

/// Values of every input widget, keyed by widget id.
#[derive(Debug, Clone)]
pub struct State {
    id_to_value: HashMap<String, Value>,
}

impl State {
    /// Builds the initial state from each widget's defaults. `today` is
    /// supplied by the caller (rather than read from the clock here) so this
    /// stays a pure function; it is the fallback for date widgets without a
    /// default.
    pub fn new(spec: &Spec, today: Date) -> Self {
        let mut id_to_value = HashMap::new();
        walk(&spec.widgets, &mut |widget| {
            let entry = match widget {
                Widget::Label { .. } | Widget::Row { .. } => None,
                Widget::ButtonGroup { id, default, .. }
                | Widget::Radio { id, default, .. }
                | Widget::Dropdown { id, default, .. } => {
                    Some((id, Value::Choice(default.clone())))
                }
                Widget::Checkbox { id, default, .. } => Some((id, Value::Bool(*default))),
                Widget::Slider {
                    id,
                    min,
                    default,
                    integer,
                    ..
                } => Some((
                    id,
                    Value::Number {
                        value: default.unwrap_or(*min),
                        integer: *integer,
                    },
                )),
                Widget::Text { id, default, .. } => Some((id, Value::Text(default.clone()))),
                Widget::Date { id, default, .. } => {
                    Some((id, Value::Date(default.unwrap_or(today))))
                }
                Widget::File { id, default, .. } => Some((id, Value::Path(default.clone()))),
            };
            if let Some((id, value)) = entry {
                id_to_value.insert(id.clone(), value);
            }
        });
        State { id_to_value }
    }

    /// Mutable access to a widget's value, for the GUI to edit in place.
    pub fn value_mut(&mut self, id: &str) -> Option<&mut Value> {
        self.id_to_value.get_mut(id)
    }

    /// Serializes every value into the output object, `{id: value}`.
    pub fn to_json(&self) -> Map<String, serde_json::Value> {
        self.id_to_value
            .iter()
            .map(|(id, value)| (id.clone(), value.to_json()))
            .collect()
    }
}

impl Value {
    /// Converts to the JSON representation documented on each widget in
    /// [`crate::schema::Widget`].
    fn to_json(&self) -> serde_json::Value {
        match self {
            Value::Choice(choice) => choice.clone().into(),
            Value::Bool(checked) => (*checked).into(),
            Value::Number {
                value,
                integer: true,
            } => (value.round() as i64).into(),
            // Validation guarantees finite slider bounds, so this only
            // yields `null` if egui somehow produced NaN.
            Value::Number {
                value,
                integer: false,
            } => Number::from_f64(*value).map_or(serde_json::Value::Null, Into::into),
            Value::Text(text) => text.clone().into(),
            Value::Date(date) => date.to_string().into(),
            Value::Path(path) => path
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned())
                .into(),
        }
    }
}

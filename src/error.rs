//! Error types shared across jmenu.

use thiserror::Error;

/// The input description was malformed or internally inconsistent. Callers
/// (scripts feeding jmenu) get these on stderr, so messages name the
/// offending widget `id` wherever possible.
#[derive(Debug, Error)]
pub enum SpecError {
    /// The input was not valid JSON, or did not match the expected schema
    /// (unknown widget type, missing field, bad date format, ...).
    #[error("invalid input JSON: {0}")]
    Parse(#[from] serde_json::Error),

    /// The window title was empty or whitespace.
    #[error("`title` must not be empty")]
    EmptyTitle,

    /// A width or height was not a positive, finite number.
    #[error("`{field}` must be a positive, finite number")]
    InvalidWindowSize {
        /// Either `width` or `height`.
        field: &'static str,
    },

    /// An input widget had an empty `id`.
    #[error("widget ids must not be empty")]
    EmptyId,

    /// Two input widgets share an `id`. Output is keyed by `id`, so one
    /// value would silently overwrite the other.
    #[error("duplicate widget id `{0}`")]
    DuplicateId(String),

    /// A choice widget (buttons, radio, dropdown) has no options to pick from.
    #[error("widget `{0}` must have at least one option")]
    NoOptions(String),

    /// A choice widget's `default` is not one of its `options`.
    #[error("widget `{id}`: default `{default}` is not one of its options")]
    DefaultNotInOptions {
        /// The widget's id.
        id: String,
        /// The offending default value.
        default: String,
    },

    /// A slider's bounds, step or default are non-finite, inverted, or out
    /// of range.
    #[error(
        "widget `{0}`: slider needs finite min <= max, a positive step, and a default within [min, max]"
    )]
    InvalidSlider(String),
}

/// Failure while running the GUI itself.
#[derive(Debug, Error)]
pub enum AppError {
    /// The windowing backend failed to start or crashed.
    #[error("GUI error: {0}")]
    Gui(#[from] eframe::Error),
}

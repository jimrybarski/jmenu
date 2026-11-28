//! jmenu: a small GUI that turns a JSON description of widgets into a window,
//! then prints the user's selections as JSON on submit.
//!
//! Layers, from pure to impure:
//! - [`schema`]: parse and validate the input JSON.
//! - [`state`]: current widget values, and their serialization to output JSON.
//! - [`app`]: the egui window that edits the state.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(missing_debug_implementations)]
#![deny(missing_copy_implementations)]
#![deny(unused_must_use)]
#![deny(unreachable_pub)]
#![deny(unused_import_braces)]
#![deny(unused_qualifications)]
#![deny(trivial_casts)]
#![deny(trivial_numeric_casts)]
#![deny(rust_2018_idioms)]
#![deny(future_incompatible)]
#![deny(nonstandard_style)]
#![deny(clippy::all)]
#![deny(clippy::print_stdout)]
#![deny(clippy::print_stderr)]

pub mod app;
pub mod error;
pub mod schema;
pub mod state;

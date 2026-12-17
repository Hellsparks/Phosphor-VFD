//! Shared types for Phosphor VFD.
//!
//! * [`output`]   – what a control fires (joystick button, axis, hat, keys, macro)
//! * [`module`]   – the `.schelm` format 2 panel description
//! * [`protocol`] – WebSocket messages between panel clients and the host

pub mod keys;
pub mod module;
pub mod output;
pub mod protocol;

pub use keys::Key;
pub use module::{
    Control, ControlKind, Feedback, Module, ModuleError, ModuleInfo, Page, Rect, ScBind,
};
pub use output::{Axis, HatDir, Output};

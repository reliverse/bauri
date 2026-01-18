#![deny(missing_docs)]
#![doc = include_str!("../README.md")]

pub use bauri_core as core;

#[cfg(feature = "cli")]
pub use bauri_cli as cli;

#[cfg(feature = "desktop")]
pub use bauri_desktop as desktop;

pub use bauri_bundle as bundle;

/// Web3 related plugins
pub mod web3 {
    pub use bauri_device as device;
}

pub use bevy;

#[cfg(feature = "desktop")]
pub use dioxus;

pub use tokio;

///
pub mod prelude {
    pub use bauri_core::prelude::*;
    pub use bauri_macro::{ui_action, ui_state, ConfigPlugin};
    pub use bevy::prelude::*;
    pub use dioxus::prelude::*;

    #[cfg(feature = "cli")]
    pub use bauri_cli::prelude::*;

    #[cfg(feature = "desktop")]
    pub use bauri_desktop::prelude::*;
}

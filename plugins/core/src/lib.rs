//! Shared resources across platforms

pub mod schedule;
pub mod ui_state;

pub use bauri_config as config;
pub use bauri_task as task;

pub mod prelude {
    pub use crate::{
        config::{ConfigPlugin, ConfigStartupStage},
        schedule::{BauriStage, BauriStartupStage, UiSchedulePlugin},
        task::prelude::*,
        ui_state::{NoRootProps, NoUiAction, NoUiState, UiStateHandler},
    };
}

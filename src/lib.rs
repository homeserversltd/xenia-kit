//! Household cartridges compose the crown's markup and load public seats at startup.
extern crate self as xenia_kit;
pub mod explain;
#[cfg(feature = "markup")]
pub use xenia_kit_explain_macros::{explain_card, explain_dot, explain_empty, explain_line, explain_refusal};
#[cfg(feature = "markup")]
pub mod composite;
#[cfg(feature = "builders")]
pub mod events;
#[cfg(feature = "markup")]
pub mod folder_picker;
#[cfg(feature = "markup")]
pub mod fragment;
#[cfg(feature = "markup")]
pub mod keys_modal;
#[cfg(feature = "builders")]
pub mod health;
#[cfg(feature = "markup")]
pub mod layout;
#[cfg(feature = "markup")]
pub mod listing;
#[cfg(feature = "builders")]
pub mod manifest;
#[cfg(feature = "markup")]
pub mod motion;
#[cfg(feature = "markup")]
pub mod pages;
#[cfg(feature = "markup")]
pub mod present;
#[cfg(feature = "markup")]
pub mod review;
#[cfg(feature = "markup")]
pub mod schedule_modal;
#[cfg(feature = "markup")]
pub mod showcase;
#[cfg(feature = "markup")]
pub mod specimen;
#[cfg(feature = "builders")]
pub mod staff;
#[cfg(feature = "markup")]
pub mod status;
pub mod style;
#[cfg(feature = "markup")]
pub mod test_tab;
#[cfg(feature = "markup")]
pub use test_tab::test_tab;
#[cfg(feature = "builders")]
pub mod theme;
#[cfg(feature = "builders")]
pub mod transport;
#[cfg(feature = "markup")]
pub mod upload;
#[cfg(feature = "markup")]
pub mod ux;
#[cfg(feature = "markup")]
pub use folder_picker::FolderPicker;
#[cfg(feature = "markup")]
pub use fragment::Fragment;
#[cfg(feature = "markup")]
pub use keys_modal::{KeyDeleteAction, KeyEntry, KeyEntryState, KeyFormKind, KeyFormTarget, VaultAutoUnlockSection, VaultAutoUnlockState, YourKeysBody, YourKeysModal};
#[cfg(feature = "builders")]
pub use manifest::{Manifest, Schemas, Style, StyleMode};
#[cfg(feature = "markup")]
pub use maud::{html, Markup, Render};
#[cfg(feature = "markup")]
pub use schedule_modal::ScheduleModal;
#[cfg(feature = "builders")]
pub use staff::{StaffClient, DEFAULT_STAFF_ORIGIN, DEFAULT_STAFF_SOCKET};
#[cfg(feature = "markup")]
pub use ux::{Form, SelectOption};
#[cfg(feature = "markup")]
pub use ux::{ReadySlot, Skeleton, SkeletonChild, SkeletonLine, Slot, SlotTimeout};

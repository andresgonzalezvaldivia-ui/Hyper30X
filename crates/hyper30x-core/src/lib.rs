//! Shared plumbing for every Hyper30X crate and tool.
//!
//! * [`config`]: where the user's files live (never inside the repository).
//! * [`policy`]: the runtime half of rule #1, refusing to write
//!   game-derived data into the source tree.
//! * [`logging`]: one tracing setup for all binaries.
//! * [`keys`]: the keyboard and mouse actions and their GTA V keys.
//! * [`gamertag`]: the player's name a title is given.
//! * [`console_ipc`]: what the launcher tells the engine it started.

pub mod config;
pub mod console_ipc;
pub mod gamertag;
pub mod keys;
pub mod logging;
pub mod policy;

pub use config::{Config, Settings, save_close_while_playing, save_settings};
pub use policy::{PolicyError, ensure_outside_repo};

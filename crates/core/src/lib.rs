//! farsight-core: pure logic, no Tauri, no OS calls (except file IO in config/stats).
//! Every function takes time as an argument so it is deterministic and unit-testable.
pub mod config;
pub mod exercises;
pub mod model;
pub mod scheduler;
pub mod score;
pub mod stats;

pub use model::*;

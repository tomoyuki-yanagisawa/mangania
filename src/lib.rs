// Core items that only the GUI uses are unused when the `gui` feature is off.
#![cfg_attr(not(feature = "gui"), allow(dead_code))]

pub mod archive;
pub mod cli;
pub mod config;
pub(crate) mod debug_log;
pub mod export;
#[cfg(feature = "gui")]
pub mod gui;
pub mod navigation;
pub mod render;
pub mod storage;

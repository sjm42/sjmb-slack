// lib.rs

#![forbid(unsafe_code)]

pub use clap::Parser;
pub use jiff::Timestamp;
pub use tracing::{Level, debug, error, info, warn};

pub const MESSAGE_QUEUE_BOUND: usize = 256;

pub mod config;
pub use config::*;

pub mod db_util;
pub use db_util::*;

pub mod slackbot;
pub use slackbot::*;

mod harvest;
mod limits;
mod url_filter;

// EOF

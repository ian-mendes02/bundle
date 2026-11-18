pub mod models;

use crate::config::models::Config;
use std::sync::OnceLock;

static CONFIG: OnceLock<Box<Config>> = OnceLock::new();

pub fn config() -> &'static Box<Config> {
    CONFIG.get_or_init(|| Config::init().expect("Failed to load configuration file."))
}

// Copyright 2026-present Adam Burucs. MIT license.

use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub language: String,
    pub data: String,
}

pub fn load_config(path: &str) -> Result<Config, Box<dyn Error>> {
    let content = fs::read_to_string(path)?;
    let config = serde_json::from_str(&content)?;

    Ok(config)
}

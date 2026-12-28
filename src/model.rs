// Copyright 2026-present Adam Burucs. MIT license.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    pub id: String,
    pub control: String,
    pub scene: String,
    pub description: String,

    #[serde(default)]
    pub options: Vec<SceneOption>,

    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneOption {
    pub option: String,
    pub option_desc: Option<String>,
    pub goto: Option<String>,

    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

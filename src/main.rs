// Copyright 2026-present Adam Burucs. MIT license.

use crate::model::Scene;

mod model;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("texa - text adventure game engine");
    println!();
    print!("Reading data... ");
    let json = std::fs::read_to_string("data.json")?;
    println!("done");

    let scenes: Vec<Scene> = serde_json::from_str(&json)?;

    println!("{:#?}", scenes);

    println!();
    Ok(())
}

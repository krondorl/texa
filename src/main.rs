// Copyright 2026-present Adam Burucs. MIT license.

use crate::model::Scene;
use std::io::{self, Write};

mod model;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("texa - text adventure game engine");
    println!();
    print!("Reading game data... ");
    let json = std::fs::read_to_string("data.json")?;
    println!("done");

    let scenes: Vec<Scene> = serde_json::from_str(&json)?;

    if scenes.len() < 3 {
        return Err("At least 3 scenes are required.".into());
    }

    loop {
        print!("\n> ");
        io::stdout().flush().unwrap();

        let mut command = String::new();

        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");

        match command.trim() {
            "look" => println!("You see an abandoned tower."),
            "north" => println!("You approach the tower."),
            "quit" => break,
            "q" => break,
            "exit" => break,
            "x" => break,
            _ => println!("Unknown command."),
        }
    }

    // println!("{:#?}", scenes);

    println!();
    Ok(())
}

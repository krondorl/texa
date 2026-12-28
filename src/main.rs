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

    let scene = scenes
        .iter()
        .find(|scene| scene.control == "begin")
        .ok_or("Scene not found")?;

    println!();
    println!("***");
    println!();

    loop {
        println!("Scene: {}", scene.scene);
        println!();
        println!("{}", scene.description);

        for (option_index, option) in scene.options.clone().into_iter().enumerate() {
            print!("{} {}, ", option.option, option_index);
        }

        println!();

        let option_count = scene.options.len();

        if option_count >= 1 {
            print!("Choose option: ");
            println!("0-{}", option_count - 1);
        }

        println!();
        print!("\n> ");
        io::stdout().flush().unwrap();

        let mut command = String::new();

        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");

        let command = command.trim();

        match command.parse::<u8>() {
            Ok(number) => match number {
                0 => println!("Zeroeth option selected"),
                1 => println!("First option selected"),
                2 => println!("Second option selected"),
                3 => println!("Third option selected"),
                _ => println!("Unknown option: {number}"),
            },
            Err(_) => match command {
                "quit" => break,
                "q" => break,
                "exit" => break,
                "x" => break,
                "help" => {
                    println!("Available options: 0, 1, 2, ...");
                    println!("Available commands: quit, q, exit, x, help");
                    println!();
                }
                _ => {
                    println!("Unknown command.");
                    println!();
                }
            },
        }
    }

    // println!("{:#?}", scenes);

    println!();
    Ok(())
}

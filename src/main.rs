// Copyright 2026-present Adam Burucs. MIT license.

use crate::{
    config::load_config,
    model::Scene,
    utility::{print_description, print_help, print_intro, print_separator, print_unknown_command},
};
use rust_i18n::t;
use std::io::{self, Write};

mod config;
mod model;
mod utility;

rust_i18n::i18n!("locales", fallback = "en");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_config("config.json")?;

    rust_i18n::set_locale(&config.language);

    print_intro();
    print!("{}... ", t!("reading_game_data"));
    let json = std::fs::read_to_string(format!("data/{}", config.data))?;
    println!("{}", t!("done"));

    let scenes: Vec<Scene> = serde_json::from_str(&json)?;

    if scenes.len() < 3 {
        return Err(t!("error_three_scenes").into());
    }

    let mut scene = scenes
        .iter()
        .find(|scene| scene.control == "begin")
        .ok_or(t!("error_scene_not_found"))?;

    print_separator();

    let mut goto_id: String = "begin".to_string();

    loop {
        println!();
        if !goto_id.is_empty() {
            println!("{}: {}", t!("scene"), scene.scene);
            println!();
            println!("{}", scene.description);
            println!();
        }

        if scene.control == "begin" || scene.control == "middle" {
            print!("{}: ", t!("options"));
            for (option_index, option) in scene.options.clone().into_iter().enumerate() {
                print!("{} {}, ", option.option, option_index + 1);
            }
        }

        println!();

        let option_count = scene.options.len();

        if option_count >= 1 {
            print!("{}: ", t!("choose_an_option"));
            println!("1-{}", option_count);
        }

        print!("\n> ");
        io::stdout().flush().unwrap();

        let mut command = String::new();

        io::stdin()
            .read_line(&mut command)
            .expect(&t!("failed_read_line"));

        let command = command.trim();

        match command.parse::<u8>() {
            Ok(number) => match number {
                1..=8 => {
                    let description = number
                        .checked_sub(1)
                        .and_then(|index| scene.options.get(index as usize))
                        .and_then(|option| option.option_desc.as_deref());

                    let goto_id_raw = number
                        .checked_sub(1)
                        .and_then(|index| scene.options.get(index as usize))
                        .and_then(|option| option.goto.as_deref())
                        .unwrap_or("");

                    if let Some(description) = description {
                        print_description(description);
                    }

                    if !goto_id_raw.is_empty() {
                        goto_id = goto_id_raw.to_string();
                        scene = scenes
                            .iter()
                            .find(|scene| scene.id == goto_id)
                            .ok_or(t!("error_scene_not_found"))?;
                    } else {
                        goto_id = "".to_string();
                    }
                }
                _ => println!("{}: {}", t!("unknown_option"), number),
            },
            Err(_) => match command {
                "quit" | "q" | "exit" | "x" => break,
                "kilep" | "k" => break,
                "help" | "segitseg" => {
                    print_help();
                }
                _ => print_unknown_command(),
            },
        }
    }

    println!();
    Ok(())
}

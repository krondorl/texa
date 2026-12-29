// Copyright 2026-present Adam Burucs. MIT license.

pub fn print_intro() {
    println!("texa - text adventure game engine");
    println!();
}

pub fn print_separator() {
    println!();
    println!("***");
    println!();
}

pub fn print_help() {
    println!();
    println!("Available options: 0, 1, 2, ...");
    println!("Available commands: quit, q, exit, x, help");
    println!();
}

pub fn print_unknown_command() {
    println!("Unknown command.");
    println!();
}

pub fn print_description(description: &str) {
    println!();
    println!(":: {description}");
    println!();
}

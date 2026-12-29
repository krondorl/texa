// Copyright 2026-present Adam Burucs. MIT license.

use rust_i18n::t;

pub fn print_intro() {
    println!("texa - {}", t!("intro_description"));
    println!();
}

pub fn print_separator() {
    println!();
    println!("***");
    println!();
}

pub fn print_help() {
    println!();
    println!("{}: 0, 1, 2, ...", t!("available_options"));
    println!(
        "{}: kilep, k, segitseg, squit, q, exit, x, help",
        t!("available_commands")
    );
    println!();
}

pub fn print_unknown_command() {
    println!("{}.", t!("unknown_command"));
    println!();
}

pub fn print_description(description: &str) {
    println!();
    println!(":: {description}");
    println!();
}

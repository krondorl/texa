<img src="assets/swords.png" width="128" />

# texa

Text adventure game engine.

## Tech Details

- Rust 2024 edition
- JSON data format
- Modular game data architecture
- Game loop
- CLI mode
- Internationalization (translations for English and Hungarian)
- Configuration file

## System Requirements

- Hardware Architecture: x86 or ARM
- macOS 15 (minimum)
- Windows 10 (minimum)
- Linux:
  - Ubuntu 22.04 LTS (minimum)
  - Debian 12 (minimum)
  - Linux Mint 22.x (minimum)
  - Fedora 44 (minimum)
  - Alpine Linux 3.22 (minimum)
  - Arch Linux (current rolling release)

## Installation

[Read the docs about how to install.](docs/installation.md)

## Motivation

For a long time creating a text adventure game was a bucket list idea for me.

I felt great joy that I could do this and implement the game.

## Story

The included story for this engine contains only 3 example scenes.

It is intended for demonstration only.

Based on that structure, you can create your own story.

## Data

Data files are in the `data` folder.

[The data format documentation is inside the docs folder](docs/data-format.md).

## Locales

Translation files are in the `locales` folder.

Note that locales are using YAML file format instead of JSON.

## Configuration

Use the `config.json` file to set up the game engine.

Language values can be `en` (English) or `hu` (Hungarian).

Data files can be `data.en.json` or `data.hu.json`.

## How to Use the Source Code

### Install

[First, you need to install Rust on your system.](https://www.rust-lang.org/tools/install)

### Run

In the project folder, execute: `cargo run`

### Build

Run this command: `cargo build --release`

## History

- December 2026: project start.

## License

Please see [the LICENSE file](LICENSE).

## Credits

[Sword icons created by Good Ware - Flaticon](https://www.flaticon.com/free-icons/sword)

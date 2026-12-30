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

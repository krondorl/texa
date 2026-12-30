# Data Format Documentation

## Character Encoding

The data file encoding is UTF-8.

## JSON Format

The data format is a human readable text file in JSON (JavaScript Object Notation).

Please read [the description to learn more about JSON](https://en.wikipedia.org/wiki/JSON).

## Linter

When you're ready with your JSON data, paste into this linter to check the format.

It will show if it has error and how to fix it.

[JSONLint](https://jsonlint.com/)

## File Naming

The filename has the language code inside itself.

For example `en` is English, `hu` is Hungarian.

```
data.en.json
data.hu.json
```

## Structure

Each scene has the minimum data of these fields:

### Base Fields

- `id`: identifier to jump to as next scene
- `control`: this schould be one of 3 values
  - `begin`: starting scene
  - `middle`: middle scene
  - `end`: this is the end scene
- `scene`: place of the scene
- `description`: long description of the scene

### Option Fields

- `option`: the action describing the activity
- `optionDesc`: long description of the result
- `goto`: optional field, if given, it will take to the next scene

## Scene and Option Rules

- There should be one `begin` scene.
- There should be one `end` scene.
- There can be multiple `middle` scenes.
- There should be a minimum of 3 scenes.
- There can be a maximum of 8 options to choose from.

## Examples

Check the actual files in `data/` folder.

- [Go to `data.en.json`](../data/data.en.json)
- [Go to `data.hu.json`](../data/data.hu.json)

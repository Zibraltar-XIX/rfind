# rfind

A small command-line tool written in Rust to search for text in files, or for files by name.

## Features

- Search for text inside a single file
- Search for text inside every file of a folder (recursive)
- Search for files by name in a folder (recursive)
- Colored output when printing to a terminal
- Binary and unreadable files are skipped
- grep-like exit codes, handy in scripts

## Installation

### From the releases

Download the binary for your system from the [Releases](../../releases) page:

| System | File |
|---|---|
| Linux x86_64 | `rfind-<version>-linux-amd64` |
| Linux ARM64 | `rfind-<version>-linux-arm64` |
| Windows x86_64 | `rfind-<version>-windows-amd64.exe` |
| Windows ARM64 | `rfind-<version>-windows-arm64.exe` |

On Linux, make it executable:

```sh
chmod +x rfind-<version>-linux-amd64
```

### From source

Requires [Rust](https://www.rust-lang.org/tools/install).

```sh
git clone https://github.com/Zibraltar-XIX/rfind.git
cd rfind
cargo install --path .
```

## Usage

```
rfind --search <TEXT> <--file <FILE>|--file-in-directory <FOLDER>|--content-in-directory <FOLDER>>
```

| Option | Description |
|---|---|
| `-s`, `--search <TEXT>` | The text to search for (required) |
| `-f`, `--file <FILE>` | Search the text inside a specific file |
| `-d`, `--file-in-directory <FOLDER>` | Search for files whose name contains the text |
| `-D`, `--content-in-directory <FOLDER>` | Search the text inside all files of a folder |
| `-h`, `--help` | Print help |
| `-V`, `--version` | Print version |

Exactly one of `-f`, `-d` or `-D` must be given.

## Examples

Search for `TODO` in a file:

```sh
rfind -s TODO -f src/main.rs
```

Search for `TODO` in every file of a project:

```sh
rfind -s TODO -D .
```

Find every file with `config` in its name:

```sh
rfind -s config -d ~/projects
```

Output format for text searches:

```
src/main.rs:12 // TODO: handle errors
```

## Exit codes

| Code | Meaning |
|---|---|
| `0` | At least one match was found |
| `1` | No match found |
| `2` | An error occurred |

Example in a script:

```sh
rfind -s TODO -D . > /dev/null && echo "There is still work to do!"
```

## License

Copyright (c) 2026 Johann PAROLA. All rights reserved.
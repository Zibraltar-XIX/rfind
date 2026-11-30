use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::fs;

const RED: &str = "\x1b[1;31m";
const MAGENTA: &str = "\x1b[35m";
const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

pub fn read_file(file: &PathBuf) -> Result<String, String> {
    match fs::read_to_string(file) {
        Ok(text) => Ok(text),
        Err(error) => Err(format!("cannot read {}: {}", file.display(), error)),
    }
}

pub fn search_in_file(color: bool, file: &Path, content: &str, search: &str) -> Result<bool, io::Error> {
    let mut found = false;

    for (index, line) in content.lines().enumerate() {
        if line.contains(search) {
            found = true;
            if color {
                let highlighted = line.replace(search, &format!("{RED}{search}{RESET}"));
                writeln!(io::stdout(), "{MAGENTA}{}{RESET}:{GREEN}{}{RESET} {highlighted}", file.display(), index + 1)?;
            }

            else {
                writeln!(io::stdout(), "{}:{} {}", file.display(), index + 1, line)?;
            }
        }
    }

    Ok(found)
}

pub fn search_files(folder: &Path, search: &str) -> Result<bool, io::Error> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            writeln!(io::stderr(), "Fail to read {} : {}", folder.display(), error)?;
            return Ok(false);
        }
    };

    let mut found = false;
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };

        let path = entry.path();
        let name = entry.file_name();

        if name.to_string_lossy().contains(search) {
            writeln!(io::stdout(),"{}", path.display())?;
            found = true;
        }

        let is_a_folder = match entry.file_type() {
            Ok(file_type) => file_type.is_dir(),
            Err(_) => false,
        };

        if is_a_folder {
            if search_files(&path, search)? {
                found = true;
            }
        }
    }

    Ok(found)
}

pub fn search_in_folder(color: bool, folder: &Path, search: &str) -> Result<bool, io::Error> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            writeln!(io::stderr(), "Fail to read {} : {}", folder.display(), error)?;
            return Ok(false);
        }
    };

    let mut found = false;

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };

        let path = entry.path();

        let is_a_folder = match entry.file_type() {
            Ok(file_type) => file_type.is_dir(),
            Err(_) => false,
        };

        if is_a_folder {
            if search_in_folder(color, &path, search)? {
                found = true;
            }
        }

        else {
            let content = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(_) => continue,
            };

            if search_in_file(color, &path, &content, search)? {
                found = true;
            }
        }
    }

    Ok(found)
}

use std::{fs, process};
use std::path::Path;
use std::io::{self, IsTerminal};

const RED: &str = "\x1b[1;31m";
const MAGENTA: &str = "\x1b[35m";
const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

pub fn read_file(file: &str) -> String {
    match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("Fail to read {} : {}", file, error);
            process::exit(2);
        }
    }
}

pub fn search_in_file(file: &str, content: &str, search: &str) {
    let color = io::stdout().is_terminal();
    let mut number = 1;

    for line in content.lines() {
        if line.contains(search) {
            if color{
                let highlighted = line.replace(search, &format!("{RED}{search}{RESET}"));
                println!("{MAGENTA}{file}{RESET}:{GREEN}{number}{RESET} {highlighted}");
            }
            else{
                println!("{}:{} {}",file, number, line)
            }

        }
        number += 1;
    }
}

pub fn search_files (folder: &Path, search: &str){
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("Fail to read {} : {}", folder.display(), error);
            return;
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };

        let path = entry.path();
        let name = entry.file_name();

        if name.to_string_lossy().contains(search) {
            println!("{}", path.display());
        }

        let is_a_folder = match entry.file_type() {
            Ok(file_type) => file_type.is_dir(),
            Err(_) => false,
        };

        if is_a_folder {
            search_files(&path, search);
        }
    }
}

pub fn search_in_folder(folder: &Path, search: &str) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("Fail to read {} : {}", folder.display(), error);
            return;
        }
    };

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
            search_in_folder(&path, search);
        } else {
            let content = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(_) => continue,
            };

            let print_name = path.display().to_string();
            search_in_file(&print_name, &content, search);
        }
    }
}
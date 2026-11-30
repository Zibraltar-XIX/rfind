pub mod utils;

use clap::Parser;
use clap::builder::NonEmptyStringValueParser;
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::process::exit;
use std::error::Error;

#[derive(Parser)]
#[command(version, about, arg_required_else_help = true, author)]
#[command(group(clap::ArgGroup::new("mode").required(true).multiple(false)))]
struct Args {
    /// The text you want to search
    #[arg(short = 's', long, value_name = "TEXT", value_parser = NonEmptyStringValueParser::new())]
    search: String,

    /// Search the text inside a specific file
    #[arg(short = 'f', long, value_name = "FILE", group = "mode")]
    file: Option<PathBuf>,

    /// Search a file with the text in is name in a specific folder
    #[arg(short = 'd', long, value_name = "FOLDER", group = "mode")]
    file_in_directory: Option<PathBuf>,

    /// Search the text inside all file in a specific folder
    #[arg(short = 'D', long, value_name = "FOLDER", group = "mode")]
    content_in_directory: Option<PathBuf>,
}

fn main() {
    match run() {
        Ok(true) => exit(0),
        Ok(false) => exit(1),
        Err(error) => {
            eprintln!("Error: {error}");
            exit(2);
        }
    }
}

fn run() -> Result<bool, Box<dyn Error>> {
    let color = io::stdout().is_terminal();
    let args = Args::parse();

    if let Some(file) = &args.file {
        let content = utils::read_file(file)?;
        Ok(utils::search_in_file(color, file, &content, &args.search)?)
    } else if let Some(folder) = &args.file_in_directory {
        Ok(utils::search_files(folder, &args.search)?)
    } else if let Some(folder) = &args.content_in_directory {
        Ok(utils::search_in_folder(color, folder, &args.search)?)
    } else {
        unreachable!()
    }
}
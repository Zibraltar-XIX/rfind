pub mod utils;

use std::path::PathBuf;
use clap::Parser;
use std::process;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    #[arg(short = 's', long)]
    search: String,

    #[arg(short = 'f', long)]
    file: Option<String>,

    #[arg(short = 'd', long)]
    file_in_directory: Option<PathBuf>,

    #[arg(short = 'D', long)]
    content_in_directory: Option<PathBuf>,
}

fn main() {
    let args = Args::parse();

    if let Some(file) = &args.file {
        let content = utils::read_file(file);
        utils::search_in_file(file, &content, &args.search);
    }

    else if let Some(folder) = &args.file_in_directory {
        utils::search_files(folder, &args.search);
    }

    else if let Some(folder) = &args.content_in_directory {
        utils::search_in_folder(folder, &args.search);
    }

    else {
        eprintln!("Error : missing argument -f, -d or -D");
        process::exit(2);
    }
}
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
        let contenu = utils::read_file(file);
        utils::search_in_file(file, &contenu, &args.search);
    }

    else if let Some(dossier) = &args.file_in_directory {
        utils::search_files(dossier, &args.search);
    }

    else if let Some(dossier) = &args.content_in_directory {
        utils::search_in_folder(dossier, &args.search);
    }

    else {
        eprintln!("Erreur : il faut donner -f <fichier> ou -d <dossier>");
        process::exit(2);
    }
}
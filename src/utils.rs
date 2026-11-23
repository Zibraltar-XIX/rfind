use std::{fs, process};
use std::path::Path;

pub fn read_file(file: &str) -> String {
    match fs::read_to_string(file) {
        Ok(texte) => texte,
        Err(erreur) => {
            eprintln!("Fail to read {} : {}", file, erreur);
            process::exit(2);
        }
    }
}

pub fn search_in_file(file: &str, contenu: &str, recherche: &str) {
    let mut numero = 1;

    for ligne in contenu.lines() {
        if ligne.contains(recherche) {
            println!("{}:{} {}",file, numero, ligne)
        }
        numero += 1;
    }
}

pub fn search_files (folder: &Path, recherche: &str){
    let entrees = match fs::read_dir(folder) {
        Ok(entrees) => entrees,
        Err(erreur) => {
            eprintln!("Fail to read {} : {}", folder.display(), erreur);
            return;
        }
    };

    for entree in entrees {
        let entree = match entree {
            Ok(entree) => entree,
            Err(_) => continue,
        };

        let chemin = entree.path();
        let nom = entree.file_name();

        if nom.to_string_lossy().contains(recherche) {
            println!("{}", chemin.display());
        }

        let est_un_dossier = match entree.file_type() {
            Ok(type_fichier) => type_fichier.is_dir(),
            Err(_) => false,
        };

        if est_un_dossier {
            search_files(&chemin, recherche);
        }
    }
}

pub fn search_in_folder(folder: &Path, recherche: &str) {
    let entrees = match fs::read_dir(folder) {
        Ok(entrees) => entrees,
        Err(erreur) => {
            eprintln!("Fail to read {} : {}", folder.display(), erreur);
            return;
        }
    };

    for entree in entrees {
        let entree = match entree {
            Ok(entree) => entree,
            Err(_) => continue,
        };

        let chemin = entree.path();

        let est_un_dossier = match entree.file_type() {
            Ok(type_fichier) => type_fichier.is_dir(),
            Err(_) => false,
        };

        if est_un_dossier {
            search_in_folder(&chemin, recherche);
        } else {
            let contenu = match fs::read_to_string(&chemin) {
                Ok(texte) => texte,
                Err(_) => continue,
            };

            let nom_affiche = chemin.display().to_string();
            search_in_file(&nom_affiche, &contenu, recherche);
        }
    }
}
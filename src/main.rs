use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn main() {
    // Vérifier si un argument a été passé (pour le menu contextuel)
    let args: Vec<String> = env::args().collect();

    let root_path = if args.len() > 1 {
        // Mode menu contextuel : utiliser l'argument fourni
        let path_arg = &args[1];

        // Retirer les guillemets de début et fin s'ils existent
        let cleaned_path = if path_arg.starts_with('"') && path_arg.ends_with('"') {
            &path_arg[1..path_arg.len() - 1]
        } else {
            path_arg
        };

        // Vérifier si le chemin existe
        if !Path::new(cleaned_path).exists() {
            eprintln!("Erreur: Le chemin '{}' n'existe pas.", cleaned_path);
            std::process::exit(1);
        }

        cleaned_path.to_string()
    } else {
        // Mode interactif : demander le chemin à l'utilisateur
        loop {
            print!("Entrez le chemin du dossier root : ");
            io::stdout().flush().unwrap();

            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();

            let trimmed = input.trim();

            // Retirer les guillemets de début et fin s'ils existent
            let cleaned_path = if trimmed.starts_with('"') && trimmed.ends_with('"') {
                &trimmed[1..trimmed.len() - 1]
            } else {
                trimmed
            };

            // Vérifier si le chemin existe
            if Path::new(cleaned_path).exists() {
                break cleaned_path.to_string();
            } else {
                println!("Le chemin '{}' n'existe pas. Veuillez réessayer.", cleaned_path);
            }
        }
    };

    println!("\nRecherche des dossiers node_modules dans : {}", root_path);

    // Trouver tous les dossiers node_modules
    let node_modules_paths = find_node_modules(&root_path);

    if node_modules_paths.is_empty() {
        println!("Aucun dossier node_modules trouvé.");
        return;
    }

    // Afficher le rapport
    println!("\n{} node_modules trouvé(s) :", node_modules_paths.len());
    for path in &node_modules_paths {
        if let Some(parent) = path.parent() {
            println!("- {}/node_modules", parent.display());
        } else {
            println!("- {}", path.display());
        }
    }

    // Demander confirmation
    loop {
        print!("\nVoulez-vous procéder à la suppression ? (y/n) : ");
        io::stdout().flush().unwrap();

        let mut confirmation = String::new();
        io::stdin().read_line(&mut confirmation).unwrap();

        let confirmation = confirmation.trim().to_lowercase();

        match confirmation.as_str() {
            "oui" | "o" | "yes" | "y" => {
                println!("\nSuppression en cours...");
                let deleted_count = delete_node_modules(&node_modules_paths);
                println!("\n{} dossier(s) node_modules supprimé(s) avec succès !", deleted_count);
                break;
            }
            _ => {
                println!("Opération annulée.");
                break;
            }
        }
    }
}

fn find_node_modules(root_path: &str) -> Vec<PathBuf> {
    let mut node_modules_paths = Vec::new();
    let root = Path::new(root_path);

    fn walk_dir(dir: &Path, paths: &mut Vec<PathBuf>) -> io::Result<()> {
        if dir.is_dir() {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();

                if path.is_dir() {
                    if entry.file_name() == "node_modules" {
                        paths.push(path.clone());
                    } else {
                        // Continuer la recherche récursive, mais éviter les dossiers node_modules
                        if entry.file_name() != "node_modules" {
                            walk_dir(&path, paths)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    if let Err(e) = walk_dir(root, &mut node_modules_paths) {
        eprintln!("Erreur lors de la recherche : {}", e);
    }

    node_modules_paths
}

fn delete_node_modules(paths: &[PathBuf]) -> usize {
    let mut deleted_count = 0;

    for path in paths {
        match fs::remove_dir_all(path) {
            Ok(_) => {
                deleted_count += 1;
                println!("✓ Supprimé : {}", path.display());
            }
            Err(e) => {
                eprintln!("✗ Erreur lors de la suppression de {} : {}", path.display(), e);
            }
        }
    }

    deleted_count
}

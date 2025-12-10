use std::io::{self, Write};
#[derive(Debug, Clone)]
struct Livre {
    titre: String,
    auteur: String,
    annee: u32,
    disponible: bool,
}

impl Livre {
    fn new(titre: String, auteur: String, annee: u32) -> Self {
        Livre {
            titre,
            auteur,
            annee,
            disponible: true,
        }
    }

    fn afficher(&self) {
        let statut = if self.disponible {
            "Disponible"
        } else {
            "Emprunté"
        };
        println!(
            "  - \"{}\" par {} ({}), Statut: {}",
            self.titre, self.auteur, self.annee, statut
        );
    }
}
fn afficher_menu() {
    println!("\n=== SYSTÈME DE GESTION DE BIBLIOTHÈQUE ===");
    println!("1. Ajouter un livre");
    println!("2. Emprunter un livre");
    println!("3. Retourner un livre");
    println!("4. Afficher tous les livres");
    println!("5. Afficher les livres disponibles");
    println!("6. Quitter");
    print!("\nChoisissez une option: ");
    io::stdout().flush().unwrap();
}
fn lire_entree() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Erreur lors de la lecture");
    input.trim().to_string()
}
fn ajouter_livre(bibliotheque: &mut Vec<Livre>) {
    println!("\n--- Ajouter un livre ---");
    
    print!("Titre: ");
    io::stdout().flush().unwrap();
    let titre = lire_entree();
    
    if titre.is_empty() {
        println!(" Erreur: Le titre ne peut pas être vide.");
        return;
    }
    
    if bibliotheque.iter().any(|livre| livre.titre == titre) {
        println!(" Erreur: Un livre avec ce titre existe déjà.");
        return;
    }
    
    print!("Auteur: ");
    io::stdout().flush().unwrap();
    let auteur = lire_entree();
    
    if auteur.is_empty() {
        println!(" Erreur: L'auteur ne peut pas être vide.");
        return;
    }
    
    print!("Année de publication: ");
    io::stdout().flush().unwrap();
    let annee_str = lire_entree();
    
    let annee = match annee_str.parse::<u32>() {
        Ok(a) if a >= 1000 && a <= 2025 => a,
        _ => {
            println!(" Erreur: Année invalide (doit être entre 1000 et 2025).");
            return;
        }
    };
    
    let livre = Livre::new(titre, auteur, annee);
    bibliotheque.push(livre);
    println!(" Livre ajouté avec succès!");
}

fn emprunter_livre(bibliotheque: &mut Vec<Livre>) {
    println!("\n--- Emprunter un livre ---");
    
    print!("Titre du livre à emprunter: ");
    io::stdout().flush().unwrap();
    let titre = lire_entree();
    
    if titre.is_empty() {
        println!(" Erreur: Le titre ne peut pas être vide.");
        return;
    }
        let livre_trouve = bibliotheque
        .iter_mut()
        .find(|livre| livre.titre == titre);
    
    match livre_trouve {
        Some(livre) if livre.disponible => {
            livre.disponible = false;
            println!(" Livre \"{}\" emprunté avec succès!", livre.titre);
        }
        Some(_) => {
            println!(" Erreur: Ce livre est déjà emprunté.");
        }
        None => {
            println!(" Erreur: Livre non trouvé dans la bibliothèque.");
        }
    }
}

fn retourner_livre(bibliotheque: &mut Vec<Livre>) {
    println!("\n--- Retourner un livre ---");
    
    print!("Titre du livre à retourner: ");
    io::stdout().flush().unwrap();
    let titre = lire_entree();
    
    if titre.is_empty() {
        println!(" Erreur: Le titre ne peut pas être vide.");
        return;
    }
    
    let livre_trouve = bibliotheque
        .iter_mut()
        .find(|livre| livre.titre == titre);
    
    match livre_trouve {
        Some(livre) if !livre.disponible => {
            livre.disponible = true;
            println!(" Livre \"{}\" retourné avec succès!", livre.titre);
        }
        Some(_) => {
            println!(" Erreur: Ce livre n'a pas été emprunté.");
        }
        None => {
            println!(" Erreur: Livre non trouvé dans la bibliothèque.");
        }
    }
}
fn afficher_tous_livres(bibliotheque: &Vec<Livre>) {
    println!("\n--- Tous les livres ---");
    
    if bibliotheque.is_empty() {
        println!("La bibliothèque est vide.");
        return;
    }
    
    for livre in bibliotheque.iter() {
        livre.afficher();
    }
    
    println!("\nTotal: {} livre(s)", bibliotheque.len());
}

fn afficher_livres_disponibles(bibliotheque: &Vec<Livre>) {
    println!("\n--- Livres disponibles ---");
    
    let livres_disponibles: Vec<&Livre> = bibliotheque
        .iter()
        .filter(|livre| livre.disponible)
        .collect();
    
    if livres_disponibles.is_empty() {
        println!("Aucun livre disponible pour le moment.");
        return;
    }
    
    for livre in livres_disponibles.iter() {
        livre.afficher();
    }
    
    println!("\nTotal disponible: {} livre(s)", livres_disponibles.len());
}
fn main() {
    let mut bibliotheque: Vec<Livre> = Vec::new();
    println!("Bienvenue dans le système de gestion de bibliothèque!");
    loop {
        afficher_menu();
        let choix = lire_entree();
        match choix.as_str() {
            "1" => ajouter_livre(&mut bibliotheque),
            "2" => emprunter_livre(&mut bibliotheque),
            "3" => retourner_livre(&mut bibliotheque),
            "4" => afficher_tous_livres(&bibliotheque),
            "5" => afficher_livres_disponibles(&bibliotheque),
            "6" => {
                println!("\n👋 Au revoir!");
                break;
            }
            _ => println!(" Option invalide. Veuillez choisir entre 1 et 6."),
        }
    }
}
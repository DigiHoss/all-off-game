// ce programme est le jeu: tout éteint !
// Usage : cargo run niveaux/<niveau>

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
#[derive(Debug)]
struct Niveau {
    cellules: Vec<Vec<bool>>, // si true : allumée, false: éteinte
}

impl Niveau {
    fn lecture(niveau: String) -> std::io::Result<Self> {
        // lire le fichier qui contient le niveau demandé et construire la structure Niveau
        let fichier = File::open(&niveau)?;
        let lecteur = BufReader::new(fichier);
        let mut cellules: Vec<Vec<bool>> = Vec::new();
        for ligne in lecteur.lines() {
            match ligne {
                Ok(l) => {
                    cellules.push(
                        l.chars()
                            .map(|c| match c {
                                '.' => true,
                                '_' => false,
                                _ => unreachable!(),
                            })
                            .collect(),
                    );
                }
                Err(e) => println!("Erreur : {e:?}"),
            }
        }
        Ok(Self { cellules })
    }

    fn gagne(&self) -> bool {
        // le joueur gagne ssi toutes les cases sont étaintes , veut dire toutes les cases
        // contiennent false commme valeur !
        self.cellules.iter().all(|l| l.iter().all(|c| !c))
    }

    fn affichage(&self) {
        // gere l'affichage en nottant les lignes de A à E et les colonnes de 1 à 5
        println!("  12345");
        let lettres_lignes = ['A', 'B', 'C', 'D', 'E'];
        for (i, ligne) in self.cellules.iter().enumerate() {
            print!("{} ", lettres_lignes[i]);
            for colonne in ligne {
                if !colonne {
                    print!("_");
                } else {
                    print!(".");
                }
            }
            println!();
        }
    }

    fn applique_coup(&mut self, ligne: usize, colonne: usize) {
        self.cellules[ligne][colonne] = !self.cellules[ligne][colonne];
        match (ligne, colonne) {
            (0, 0) => {
                self.cellules[ligne][colonne + 1] = !self.cellules[ligne][colonne + 1];
                self.cellules[ligne + 1][colonne] = !self.cellules[ligne + 1][colonne];
            }
            (4, 4) => {
                self.cellules[ligne - 1][colonne] = !self.cellules[ligne - 1][colonne];
                self.cellules[ligne][colonne - 1] = !self.cellules[ligne][colonne - 1];
            }
            (0, 4) => {
                self.cellules[ligne][colonne + 1] = !self.cellules[ligne][colonne + 1];
                self.cellules[ligne - 1][colonne] = !self.cellules[ligne - 1][colonne];
            }
            (4, 0) => {
                self.cellules[ligne + 1][colonne] = !self.cellules[ligne + 1][colonne];
                self.cellules[ligne][colonne - 1] = !self.cellules[ligne][colonne - 1];
            }
            (_, 4) => {
                self.cellules[ligne - 1][colonne] = !self.cellules[ligne - 1][colonne];
                self.cellules[ligne][colonne - 1] = !self.cellules[ligne][colonne - 1];
                self.cellules[ligne + 1][colonne] = !self.cellules[ligne + 1][colonne];
            }
            (_, 0) => {
                self.cellules[ligne - 1][colonne] = !self.cellules[ligne - 1][colonne];
                self.cellules[ligne][colonne + 1] = !self.cellules[ligne][colonne + 1];
                self.cellules[ligne + 1][colonne] = !self.cellules[ligne + 1][colonne];
            }
            (0, _) => {
                self.cellules[ligne][colonne + 1] = !self.cellules[ligne][colonne + 1];
                self.cellules[ligne][colonne - 1] = !self.cellules[ligne][colonne - 1];
                self.cellules[ligne + 1][colonne] = !self.cellules[ligne + 1][colonne];
            }
            (4, _) => {
                self.cellules[ligne][colonne + 1] = !self.cellules[ligne][colonne + 1];
                self.cellules[ligne][colonne - 1] = !self.cellules[ligne][colonne - 1];
                self.cellules[ligne - 1][colonne] = !self.cellules[ligne - 1][colonne];
            }
            _ => {
                self.cellules[ligne + 1][colonne] = !self.cellules[ligne + 1][colonne];
                self.cellules[ligne - 1][colonne] = !self.cellules[ligne - 1][colonne];
                self.cellules[ligne][colonne + 1] = !self.cellules[ligne][colonne + 1];
                self.cellules[ligne][colonne - 1] = !self.cellules[ligne][colonne - 1];
            }
        }
    }
}

fn lecture_coup() -> std::io::Result<(usize, usize)> {
    let mut input: String = String::new();
    print!("entrez un coup: ");
    std::io::stdout().flush()?;
    std::io::stdin().read_line(&mut input)?;
    let input_trimed = input.trim();
    if input_trimed.len() > 2 {
        panic!("L'entrée attendue est invalide");
    }
    let (ligne, colonne) = input.split_at(1);
    let ligne_res = ligne.parse::<char>();
    let colonne_res = colonne.trim().parse::<usize>();
    let (ligne, colonne) = match ligne_res {
        Ok(l) => match colonne_res {
            Ok(c) => (Some((l as u8 - 65) as usize), Some(c - 1)),
            Err(e) => {
                println!("Erreur : {e:?}");
                (None, None)
            }
        },
        Err(e) => {
            println!("Erreur : {e:?}");
            (None, None)
        }
    };
    Ok((ligne.unwrap(), colonne.unwrap()))
}

fn main() -> std::io::Result<()> {
    let mut niveau = Niveau::lecture(
        std::env::args()
            .nth(1)
            .unwrap_or("niveaux/niveau1".to_owned()),
    )?;
    let mut coups = 0; // calcule le nobmre de coups faits
    while !niveau.gagne() {
        niveau.affichage();
        let coup = lecture_coup();
        match coup {
            Ok((ligne, colonne)) => niveau.applique_coup(ligne, colonne),
            Err(_) => {
                println!("coup invalide !");
                continue;
            }
        }
        coups += 1;
    }
    println!("felicitation, niveau resolu en {} coups", coups);
    Ok(())
}

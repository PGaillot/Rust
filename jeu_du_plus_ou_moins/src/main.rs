use std::{cmp::Ordering, io};
use rand::Rng;

fn main() {
    let nombre_secret = rand::rng().random_range(1..101);
    println!("Devinez le nombre secrtet !");

    loop {
        println!("Veuillez entrer un nombre.");
        let mut supposition = String::new();

        io::stdin()
            .read_line(&mut supposition)
            .expect("echec de la lecture de l'entré utilisateur");

        let supposition:u32 = match supposition.trim().parse() {
            Ok(nombre) => nombre, 
            Err(_) => continue,
        };

        match supposition.cmp(&nombre_secret) {
            Ordering::Greater => println!("C'est moins !"),
            Ordering::Less => println!("C'est Plus !"),
            Ordering::Equal => {
                println!("Gagné !");
                break;
            }
        }
    }
}
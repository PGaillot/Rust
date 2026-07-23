use std::io;
use rand::Rng;


// étapes :
// choisir un nom
// opt: nom de l'aversaire
// choisir qui commence.
// melanger le barillet
// tirer;
// quand il ne reste qu'un paricipant on termine la partie.

fn main() {

    const BULLETS:u8 = 1;
    const CYLINDER:u8 = 6;

    let mut bullets:u8 = BULLETS;

    println!("Entrez un nom :");
    let player:String = chose_name();

    println!("Entrez le nom de votre adversaire :");
    let enemy:String = chose_name();

    loop{
        if play() {
            println!("PAN !");
            *&mut bullets = bullets - 1;
        }

        if bullets == 0 {
            break;
        }  
    }

    println!("Partie terminée.")
}

fn play() -> bool{
    let chance:u8 = rand::rng().random_range(0..CYLINDER);
    println!("{}", chance);
    return chance == 0;
}

fn chose_name() -> String {
    let mut name:String = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("echec de la saisie d'un nom").to_string();
    return name;
}
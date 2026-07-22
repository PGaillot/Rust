fn main() {
   // let mut x = 5; // si la variable n'est pas mutable, alors il ne veux pas assigné une nouvelle valeur a x
   // println!("La valeur de x est : {}", x);
   // x = 6;
   // println!("La valeur de x est : {}", x);

    let x = 5;
    println!("La valeur de x est : {}", x); // la elle est "masqué"
    let x = 6 + x;
    println!("La valeur de x est : {}", x);

}
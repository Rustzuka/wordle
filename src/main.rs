use std::io;

fn main() {
    let secret_word = String::from("brown");
    let mut tries = 0;
   
   loop {
    

     let mut input = String::new();
    println!("Please enter a word: ");
    io::stdin().read_line(&mut input).expect("Failed to read line");
    let input = input.trim().to_lowercase();
    if input.len() != 5 {
        println!("Five letters required");
        continue;
    };

    tries += 1;
    println!("Guess number {}", tries);

    println!("User input: {}", input);

   for (a, b) in input.chars().zip(secret_word.chars()){
    if a == b {
        println!("🟩")
    } else if secret_word.contains(a) {
        println!("🟨")
    }
    else{
        println!("⬜")
    }
   };

    if input == secret_word {
        println!("You win");
         break;
    }

    if tries == 6 {
        println!("Game over!");
        break;
    }
   
}
}



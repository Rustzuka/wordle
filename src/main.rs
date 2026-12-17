use std::io;
use rand::seq::IndexedRandom;

fn main() {
    // let secret_word = String::from("brown");
    const WORDS: &str = include_str!("words.txt");
    let list:Vec<&str> = WORDS.lines().map(|w|w.trim()).collect();
    let secret_word = *list.choose(&mut rand::rng()).expect("Word list is empty");

    let mut tries = 0;

    
   
   loop {
    

     let mut input = String::new();
    println!("Please enter a word or enter quit to exit: ");
    io::stdin().read_line(&mut input).expect("Failed to read line");
    let input = input.trim().to_lowercase();

    if input == "quit" {
        println!("You quit. The word was {}.", secret_word);
        break;
    }

    if input.len() != 5 {
        println!("Five letters required");
        continue;
    };

    tries += 1;
    println!("Guess number {}", tries);

    println!("User input: {}", input);

   let mut leftover = String::new();
for (a, b) in input.chars().zip(secret_word.chars()) {
    if a != b {
        leftover.push(b);
    }
}
// println!("{}", leftover);

   for (a, b) in input.chars().zip(secret_word.chars()) {
    if a == b {
        println!("🟩");
    } else if leftover.contains(a) {
        println!("🟨");
        leftover = leftover.replacen(a, "", 1);
    } else {
        println!("⬜");
    }
}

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



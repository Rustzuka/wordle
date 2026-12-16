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

    for letter in input.chars() {
       if secret_word.contains(letter){
        println!("CorrectLetter")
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



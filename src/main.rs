use std::io;
use rand::RngExt;
use std::cmp::Ordering;

fn main() -> io::Result<()> {
    println!("Devine mon nombre !\n\nSaisissez votre proposition.");
    let mut generator = rand::rng();
    let val = generator.random_range(1..=101);
    loop {
        let mut inputs = String::new();
        io::stdin().read_line(&mut inputs).unwrap();
        //let inputs = inputs.trim(); //supprime les expaces et sauts de ligne
        //println!("Tu as entré ceci:\n{}",input);
        //println!("Valeur random:\n{}",val);
        let input = match inputs.trim().parse::<u32>() {
            Ok(i) => i,
            Err(..) => {
                println!("Ce n'était pas un nombre rentré\n");
                continue;
            }
        };
        //println!("Tu as entré ceci:\n{}",input);
        //assert_eq!(Ok(input), input);
        let comp = input.cmp(&val);
        //println!("{}\n",comp); pas de formattage de ordering vers string par défaut en Rust
        let message = match comp {
            Ordering::Less => "TROP PETIT",
            Ordering::Greater => "TROP GRAND",
            Ordering::Equal => "BRAVO",   
        };
        println!("{}\n", message);
        if comp == Ordering::Equal {
            break;
        }
    }
    Ok(())
}
use std::io;
use rand::RngExt;
use std::cmp::Ordering;
//use console::Term;
use console::style;

// Premier crate en Rust

/// Fonction qui ignore les erreurs notés en input
/// # Examples
/// si on rentre xx qui n'est pas un nombre
/// None à l'option, qui sera catchée à la fin de la boucle
fn read_int_from_stdin() -> Option<u32> {
    let mut inputs = String::new();
    io::stdin().read_line(&mut inputs).unwrap();
    let input = match inputs.trim().parse::<u32>() {
        Ok(i) => Some(i),
        Err(..) => None,
    };
    return input;
}

/// ordre
fn get_ordering(secret_number: u32, input: u32) -> Ordering {
    return input.cmp(&secret_number);
}

/// Affichage
fn display_result(comparison: Ordering) {
    let message = match comparison {
        Ordering::Less => "TROP PETIT",
        Ordering::Greater => "TROP GRAND",
        Ordering::Equal => "BRAVO",   
    };
    println!("{}\n", message);
}

/// Trouvé
fn has_found(comparison: Ordering) -> bool {
    return comparison == Ordering::Equal;
}

/// Le main
fn main() -> io::Result<()> {
    println!("{}\n\nSaisissez votre proposition.", style("Devine mon nombre !").cyan());
    let mut generator = rand::rng();
    let secret_number = generator.random_range(1..=101);
    loop {
        let input = read_int_from_stdin();
        if let Some(input) = input { // if_let
            let comparison = get_ordering(secret_number, input);
            display_result(comparison);
            if has_found(comparison) {
                break;
            }
        } else {
        println!("Saisie incorrecte");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    # [test]  
    fn twelve_equals_twelve() {
        assert_eq!(get_ordering(12,12), Ordering::Equal);
    }
    # [test]  
    fn twelve_greater_than_five() {
        assert_eq!(get_ordering(12,5), Ordering::Less);
    }
    # [test]  
    fn twelve_lesser_than_twenty() {
        assert_eq!(get_ordering(12,20), Ordering::Greater);
    }
}



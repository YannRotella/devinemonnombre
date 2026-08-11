use std::io;

fn main() -> io::Result<()> {
    println!("Devine mon nombre !\n\nSaisissez votre proposition.");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    println!("Tu as entré ceci:\n{}",input);
    Ok(())
}
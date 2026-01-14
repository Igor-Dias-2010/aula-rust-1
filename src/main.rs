use std::io;

fn main(){
    println!("Jogo de adivinhação em Rust");
    println!("Digite um número: ");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Erro ao ler a entrada");

    let numero: i32 = input
        .trim()
        .parse()
        .expect("Digite um número válido");

    println!("Vc digitou: {}", numero);
}
use std::env; // trabajamos con el entorno de RUST
pub fn obtener_args() -> (String, String, bool){
    let args: Vec<String> = env::args().collect(); // Guardamos lo escrito en el entorno en un Vec

    if args.len() < 3{
     panic!("Se debe usar cargo run <archivo> <palabra> <-i>");  
}

    let archivo = args[1].clone(); // El primer argumento es el nombre del archivo
    let palabra = args[2].clone(); // El segundo argumento es la palabra a buscar
    let ignorar_mayusculas = args.contains(&"-i".to_string()); // El tercer argumento es opcional, si se incluye "i" se ignoran las mayúsculas

    (archivo, palabra, ignorar_mayusculas)

}

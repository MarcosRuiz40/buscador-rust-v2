use std::env; // trabajamos con el entorno de RUST
use std::fs; //Leer archivo
fn main() {
let args: Vec<String> = env::args().collect(); // Guardamos lo escrito en el entorno en un Vec

if args.len() < 3{
     println!("Se debe usar cargo run <archivo> <palabra>");
     return; //Cuando se ejecute el IF Se corta el programa
}
//Guardamos los datos en archivo y palabra 
let archivo = &args[1];
let palabra = &args[2];

//Leemos el contenido del archivo
let leer_archivo = fs::read_to_string(archivo).expect("No se encontro el archivo");

let palabra_lower = palabra.to_lowercase();
let mut cont = 0;

//Enumeramos las lineas del txt y buscamos las coincidencias 
for (numero_linea, linea) in leer_archivo.lines().enumerate() {
    if linea.to_lowercase().contains(&palabra_lower) {
        println!("Palabra encontrada en línea {}: {}", numero_linea + 1, linea);
        cont += 1;
    }
}
println!("El nombre del archivo es: {} y la palabra a buscar es: {}",archivo,palabra);
println!("Las coincidencias son: {}",cont);

}

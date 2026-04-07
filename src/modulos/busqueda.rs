pub fn buscar_palabra(contenido: &str, palabra: &str) -> usize{
let palabra_lower = palabra.to_lowercase();
let mut cont = 0;
    //Enumeramos las lineas del txt y buscamos las coincidencias 
for (numero_linea, linea) in contenido.lines().enumerate() {
    if linea.to_lowercase().contains(&palabra_lower) {
        println!("Palabra encontrada en línea {}: {}", numero_linea + 1, linea);
        cont += 1;
    }
}
cont
}
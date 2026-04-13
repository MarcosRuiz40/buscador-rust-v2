pub fn buscar_palabra(contenido: &str, palabra: &str, ignorar_mayusculas: bool) -> Result<usize, String> {
    let mut cont = 0;

    if palabra.trim().is_empty(){
        return Err("La palabra no puede estar vacia".to_string());
    }

    for (numero_linea, linea) in contenido.lines().enumerate() {
        let coincide = if ignorar_mayusculas {
            linea.to_lowercase().contains(&palabra.to_lowercase())
        } else {
            linea.contains(palabra)
        };

        if coincide {
            println!("Palabra encontrada en línea {}: {}", numero_linea + 1, linea);
            cont += 1;
        }
    }
    Ok(cont)
}

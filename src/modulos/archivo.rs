use std::fs;//Leer archivo
use std::io; // Manejo de errores
pub fn leer_archivo(archivo: &str) -> Result<String, io::Error> {
    let contenido = fs::read_to_string(archivo)?;
    Ok(contenido)
}
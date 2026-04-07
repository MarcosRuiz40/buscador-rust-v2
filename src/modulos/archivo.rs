use std::fs;//Leer archivo
pub fn leer_archivo(archivo: &str) -> String {
    fs::read_to_string(archivo)
        .expect("No se encontro el archivo")
}
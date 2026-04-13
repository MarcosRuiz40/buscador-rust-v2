mod modulos;

use modulos::archivo::leer_archivo;
use modulos::args::obtener_args;
use modulos::busqueda::buscar_palabra;


fn main() -> Result<(), Box<dyn std::error::Error>>{ // La función main devuelve un Result, lo que permite manejar errores de manera más elegante
let (archivo, palabra, ignorar_mayusculas ) = obtener_args();
let contenido_txt = leer_archivo(&archivo)?;
let encontrar = buscar_palabra(&contenido_txt, &palabra, ignorar_mayusculas)?; // El signo de interrogación al final de la llamada a buscar_palabra permite propagar cualquier error que pueda ocurrir, en lugar de manejarlo dentro de la función main

println!("Se han encontrado {} coincidencias", encontrar);

Ok(()) // Si todo va bien, se devuelve Ok(()), lo que indica que el programa terminó correctamente
}

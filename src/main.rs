mod modulos;

use modulos::archivo::leer_archivo;
use modulos::args::guarar_info_en_args;
use modulos::busqueda::buscar_palabra;


fn main() {
let (archivo, palabra) = guarar_info_en_args();
let contenido_txt = leer_archivo(&archivo);
let encontrar = buscar_palabra(&contenido_txt, &palabra);

println!("Se han encontrado {} coincidencias",encontrar)
}

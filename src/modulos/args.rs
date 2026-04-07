use std::env; // trabajamos con el entorno de RUST
pub fn guarar_info_en_args() -> (String, String){
    let args: Vec<String> = env::args().collect(); // Guardamos lo escrito en el entorno en un Vec

    if args.len() < 3{
     println!("Se debe usar cargo run <archivo> <palabra>");
     
}

(args[1].clone(), args[2].clone())

}

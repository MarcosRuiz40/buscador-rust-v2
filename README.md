# Buscador de palabras en archivos con agumentos (RUST)
Herramienta CLI desarrollada en el lenguaje RUST que permite buscar palabras en un archivo

## Ejecución rápida
```
cargo run <archivo> <palabra> <-i>
```
## Ejemplo con flag
cargo run archivo.txt rust -i

## Funcionalidades 
* Leer archivo
* Busca las coincidencias dentro del mismo
* Ignora las mayúsculas y minúsculas con -i que le pasamos en la terminal
* Cuentas las coincidencias


## Ejemplo
```
Palabra encontrada en línea 1: Soy Marcos
Palabra encontrada en línea 4: Marcos
El nombre del archivo es: archivo.txt y la palabra a buscar es: marcos
Las coincidencias son: 2
```
## Tecnologías 
![Rust](https://img.shields.io/badge/language-Rust-orange)

## Decisiones aplicadas:
* Uso de argumentos para el CLI
* Iteración con `.Line()` y `.Enumerate`

## Aprendizajes 

En esta versión trabajé:

- Modularización en Rust
- Separación de responsabilidades
- Uso de funciones con parámetros y retorno
- Manejo de errores
- Uso de flags

Este proyecto fue desarrollado como práctica, con enfoque a entender como se puede modularizar un proyecto en RUST.

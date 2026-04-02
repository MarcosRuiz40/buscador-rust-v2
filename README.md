# Buscador de palabras en archivos con agumentos (RUST)
Herramienta CLI desarrollada en el lenguaje RUST que permite buscar palabras en un archivo

## Ejecución rápida
```
cargo run <archivo> <palabra>
```
## Funcionalidades 
* Leer archivo
* Busca las coincidencias dentro del mismo
* Ignora las mayúsculas y minúsculas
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
Este proyecto me permitió practicar 

* Manejo de archivos con std::env
* Iteraciones con (`.lines()`, `.enumerate()`)
* Un poco de manejo de errores
* Manejo de Vec<String>

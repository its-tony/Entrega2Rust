//Antony Portillo
//Ejercicio 2: Estructuras de Datos en Rust
//En este ejercicio, se demostrará el uso de diferentes estructuras de datos en Rust, incluyendo Vec (vector), HashMap, Option y Result.

use std::collections::HashMap;

fn dividir(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("No se puede dividir entre cero"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    // 1. Uso de Vec (Vector)
    let mut numeros: Vec<i32> = Vec::new();
    numeros.push(10);
    numeros.push(20);
    numeros.push(30);

    println!("Contenido del vector:");
    for n in &numeros {
        println!("{}", n);
    }

 
    // 2. Uso de HashMap
 
    let mut edades: HashMap<&str, i32> = HashMap::new();
    edades.insert("Tony", 21);
    edades.insert("Ana", 25);

    println!("\nContenido del HashMap:");
    for (nombre, edad) in &edades {
        println!("{} tiene {} años", nombre, edad);
    }

 
    // 3. Uso de Option
 
    println!("\nBuscando edad de Carlos:");
    match edades.get("Carlos") {
        Some(edad) => println!("Carlos tiene {} años", edad),
        None => println!("No se encontró a Carlos"),
    }


    // 4. Uso de Result
    println!("\nIntentando dividir 10 entre 2:");
    match dividir(10.0, 2.0) {
        Ok(resultado) => println!("Resultado: {}", resultado),
        Err(error) => println!("Error: {}", error),
    }

    println!("\nIntentando dividir 10 entre 0:");
    match dividir(10.0, 0.0) {
        Ok(resultado) => println!("Resultado: {}", resultado),
        Err(error) => println!("Error: {}", error),
    }
}
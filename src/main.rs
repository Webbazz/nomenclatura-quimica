//! Nomenclatura química — app en Rust
//!
//! Uso interactivo:
//!   cargo run
//!
//! Uso rápido por línea de comandos (2 o 3 elementos, símbolo + valencia):
//!   cargo run -- Fe 3 O 2
//!   cargo run -- Na 1 Cl 1
//!   cargo run -- H 1 S 6 O 2
//!   cargo run -- Ca 2 P 5 O 2
//!
//! Otros comandos:
//!   cargo run -- ejemplos
//!   cargo run -- elementos
//!   cargo run -- ficha Fe
//!   cargo run -- funciones
//!   cargo run -- Na 1 H 1 C 4 O 2

mod elementos;
mod nomenclatura;

use elementos::{buscar, texto_grupo, ELEMENTOS};
use nomenclatura::{Entrada, Resultado};
use std::env;
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if !args.is_empty() {
        match args[0].as_str() {
            "ejemplos" => {
                mostrar_ejemplos();
                return;
            }
            "elementos" => {
                mostrar_elementos();
                return;
            }
            "funciones" => {
                mostrar_funciones();
                return;
            }
            "ficha" => {
                if args.len() != 2 {
                    eprintln!("Uso: cargo run -- ficha Fe");
                    std::process::exit(1);
                }
                mostrar_ficha(&args[1]);
                return;
            }
            "ayuda" | "--help" | "-h" => {
                mostrar_ayuda();
                return;
            }
            _ => {
                // Se esperan pares: Símbolo Valencia Símbolo Valencia...
                match parsear_args(&args) {
                    Ok(entradas) => {
                        mostrar_resultado(&entradas);
                        return;
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                        eprintln!();
                        mostrar_ayuda();
                        std::process::exit(1);
                    }
                }
            }
        }
    }

    modo_interactivo();
}

fn mostrar_ayuda() {
    println!("Nomenclatura química en Rust");
    println!();
    println!("Uso interactivo:  cargo run");
    println!("Uso rápido:       cargo run -- Fe 3 O 2");
    println!("                  cargo run -- Na 1 Cl 1");
    println!("                  cargo run -- H 1 S 6 O 2");
    println!("                  cargo run -- Ca 2 P 5 O 2");
    println!();
    println!("Otros:            cargo run -- ejemplos");
    println!("                  cargo run -- elementos");
    println!("                  cargo run -- ficha Fe");
    println!("                  cargo run -- funciones");
    println!();
    println!("Formato: símbolo y valencia de cada elemento, 2, 3 o 4 elementos.");
    println!("Ejemplos de 2: Fe 3 O 2 | Na 1 Cl 1 | H 1 O 2 | Cu 2 O 2");
    println!("Ejemplos de 3: Ca 2 O 2 H 1 | H 1 N 5 O 2 | Na 1 S 6 O 2");
}

fn parsear_args(args: &[String]) -> Result<Vec<Entrada>, String> {
    if args.len() % 2 != 0 {
        return Err("Faltan datos: escribe pares Símbolo Valencia. Ej.: Fe 3 O 2".to_string());
    }
    if args.len() != 4 && args.len() != 6 && args.len() != 8 {
        return Err("Pon 2, 3 o 4 elementos (4, 6 u 8 datos). Ej.: Fe 3 O 2".to_string());
    }
    let mut entradas = Vec::new();
    for par in args.chunks(2) {
        let simbolo = &par[0];
        let valencia: i32 = par[1]
            .parse()
            .map_err(|_| format!("La valencia de {} debe ser un número (1-8), no '{}'.", simbolo, par[1]))?;
        entradas.push(Entrada::new(simbolo, valencia)?);
    }
    Ok(entradas)
}

fn leer_linea(prompt: &str) -> String {
    print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
    s.trim().to_string()
}

fn modo_interactivo() {
    println!("==================================================");
    println!("  NOMENCLATURA QUÍMICA — en Rust");
    println!("  Pon 2, 3 o 4 elementos con su valencia y te doy");
    println!("  la fórmula, el nombre y el porqué de ese nombre.");
    println!("==================================================");
    println!();
    println!("Escribe 'ejemplos' para ver casos, 'elementos' para ver");
    println!("la lista, 'ficha Fe' para ver los datos de un elemento,");
    println!("'funciones' para ver las funciones químicas, o 'salir'.");
    println!();

    loop {
        let n_txt = leer_linea("¿Cuántos elementos? (2, 3 o 4, o 'salir'): ");
        if n_txt.eq_ignore_ascii_case("salir") || n_txt.eq_ignore_ascii_case("q") {
            println!("¡Hasta luego! Que te vaya bien con la química.");
            break;
        }
        if n_txt.eq_ignore_ascii_case("ejemplos") {
            mostrar_ejemplos();
            continue;
        }
        if n_txt.eq_ignore_ascii_case("elementos") {
            mostrar_elementos();
            continue;
        }
        if n_txt.eq_ignore_ascii_case("funciones") {
            mostrar_funciones();
            continue;
        }
        if n_txt.to_lowercase().starts_with("ficha ") {
            let simbolo = n_txt[6..].trim();
            mostrar_ficha(simbolo);
            println!();
            continue;
        }
        let n: usize = match n_txt.parse() {
            Ok(v) if v == 2 || v == 3 || v == 4 => v,
            _ => {
                println!("Pon 2, 3 o 4. Ej.: 2 para Fe + O, 3 para H + S + O, 4 para Na + H + C + O.\n");
                continue;
            }
        };

        let mut entradas: Vec<Entrada> = Vec::new();
        let mut ok = true;
        for i in 1..=n {
            let linea = leer_linea(&format!(
                "Elemento {} — símbolo y valencia (ej.: Fe 3): ",
                i
            ));
            let partes: Vec<&str> = linea.split_whitespace().collect();
            if partes.len() != 2 {
                println!("  Escribe símbolo y valencia separados por un espacio. Ej.: Fe 3\n");
                ok = false;
                break;
            }
            let valencia: i32 = match partes[1].parse() {
                Ok(v) => v,
                Err(_) => {
                    println!("  La valencia debe ser un número. Ej.: Fe 3\n");
                    ok = false;
                    break;
                }
            };
            match Entrada::new(partes[0], valencia) {
                Ok(e) => entradas.push(e),
                Err(err) => {
                    println!("  {}\n", err);
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            continue;
        }
        mostrar_resultado(&entradas);
        println!();
        let otra = leer_linea("¿Otro compuesto? (Enter = sí, 'salir' = no): ");
        if otra.eq_ignore_ascii_case("salir") || otra.eq_ignore_ascii_case("no") {
            println!("¡Hasta luego!");
            break;
        }
        println!();
    }
}

fn mostrar_resultado(entradas: &[Entrada]) {
    // Avisos de valencia poco habitual, antes del resultado.
    for e in entradas {
        if let Some(aviso) = e.aviso_valencia() {
            println!("⚠ {}", aviso);
        }
    }
    match nomenclatura::nombrar(entradas) {
        Ok(r) => imprimir_resultado(&r),
        Err(e) => println!("No lo puedo nombrar: {}", e),
    }
}

fn imprimir_resultado(r: &Resultado) {
    println!();
    println!("--------------------------------------------------");
    println!("Fórmula: {}", r.formula);
    println!("Tipo:    {}", r.tipo);
    println!("--------------------------------------------------");
    println!("Tradicional: {}", r.tradicional);
    println!("Stock:       {}", r.stock);
    println!("Sistemática: {}", r.sistematica);
    if let Some(comun) = &r.nombre_comun {
        println!("Nombre común: {}", comun);
    }
    println!();
    println!("¿Por qué se llama así?");
    for linea in &r.explicacion {
        println!("  {}", linea);
    }
    println!("--------------------------------------------------");
}

fn mostrar_ejemplos() {
    let casos: &[(&str, &[(&str, i32)])] = &[
        ("Óxido de hierro(III)", &[("Fe", 3), ("O", 2)]),
        ("Óxido ferroso", &[("Fe", 2), ("O", 2)]),
        ("Óxido de sodio", &[("Na", 1), ("O", 2)]),
        ("Cloruro de sodio (sal común)", &[("Na", 1), ("Cl", 1)]),
        ("Agua", &[("H", 1), ("O", 2)]),
        ("Hidróxido de calcio", &[("Ca", 2), ("O", 2), ("H", 1)]),
        ("Hidróxido férrico", &[("Fe", 3), ("O", 2), ("H", 1)]),
        ("Ácido sulfúrico", &[("H", 1), ("S", 6), ("O", 2)]),
        ("Ácido nítrico", &[("H", 1), ("N", 5), ("O", 2)]),
        ("Ácido hipocloroso", &[("H", 1), ("Cl", 1), ("O", 2)]),
        ("Ácido clórico", &[("H", 1), ("Cl", 5), ("O", 2)]),
        ("Nitrato de sodio", &[("Na", 1), ("N", 5), ("O", 2)]),
        ("Sulfato de calcio", &[("Ca", 2), ("S", 6), ("O", 2)]),
        ("Fosfato de calcio", &[("Ca", 2), ("P", 5), ("O", 2)]),
        ("Perclorato de potasio", &[("K", 1), ("Cl", 7), ("O", 2)]),
        ("Dióxido de titanio", &[("Ti", 4), ("O", 2)]),
        ("Óxido de uranio(VI)", &[("U", 6), ("O", 2)]),
        ("Ácido arsénico", &[("H", 1), ("As", 5), ("O", 2)]),
    ];
    for (titulo, partes) in casos {
        println!("\n=== {} ===", titulo);
        let entradas: Vec<Entrada> = partes
            .iter()
            .map(|(s, v)| Entrada::new(s, *v).unwrap())
            .collect();
        mostrar_resultado(&entradas);
    }
}

fn mostrar_ficha(simbolo: &str) {
    match buscar(simbolo) {
        None => println!("No conozco el símbolo '{}'.", elementos::normalizar_simbolo(simbolo)),
        Some(e) => {
            let vals = if e.valencias.is_empty() {
                "ninguna (gas noble)".to_string()
            } else {
                e.valencias
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let tipo = if e.tipo == elementos::Tipo::Metal { "metal" } else { "no metal" };
            println!();
            println!("--------------------------------------------------");
            println!("Ficha: {} — {}", e.simbolo, e.nombre);
            println!("--------------------------------------------------");
            println!("Número atómico (Z): {}", e.numero_atomico);
            println!("Masa atómica:        {} u", e.masa);
            println!("Símbolo:             {}", e.simbolo);
            println!("Nombre:              {}", e.nombre);
            println!("Grupo:               {}", texto_grupo(e.grupo));
            println!("Periodo:             {}", e.periodo);
            println!("Familia:             {}", e.familia);
            println!("Bloque:              {}", e.bloque);
            println!("Tipo:                {}", tipo);
            println!("Estado a 25 °C:      {}", e.estado);
            println!("Electronegatividad:  {}", e.electronegatividad);
            println!("Valencias habituales: {}", vals);
            if e.valencias.is_empty() {
                println!("Nota: es un gas noble, en condiciones normales no forma compuestos.");
            }
            println!("--------------------------------------------------");
        }
    }
}

fn mostrar_funciones() {
    println!("\nFunciones químicas (las que usa la app para nombrar):");
    for (nombre, patron, ejemplo, regla) in nomenclatura::lista_funciones() {
        println!("\n  {} — {}", nombre, patron);
        println!("    Ejemplo: {}", ejemplo);
        println!("    Regla: {}", regla);
    }
    println!();
}

fn mostrar_elementos() {
    println!("\nElementos disponibles: {} — para la ficha completa de uno escribe 'ficha Fe':", ELEMENTOS.len());
    for e in ELEMENTOS {
        let vals = if e.valencias.is_empty() {
            "ninguna (gas noble)".to_string()
        } else {
            e.valencias
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        };
        println!(
            "  {:<3} {:<12} Z={:<3} masa {:<7} grupo {:<12} periodo {}  {}  valencias: {}",
            e.simbolo,
            e.nombre,
            e.numero_atomico,
            e.masa,
            texto_grupo(e.grupo),
            e.periodo,
            e.familia,
            vals
        );
    }
    println!();
    let _ = buscar("Fe");
}

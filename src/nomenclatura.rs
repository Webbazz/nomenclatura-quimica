//! Lógica de nomenclatura en español (tradicional, Stock y sistemática).
//! Reglas de secundaria:
//! - Binario: el elemento negativo toma -uro (óxido si es O, hidruro si es H).
//! - Metal con 2 valencias: la menor es -oso, la mayor -ico (ferroso/férrico).
//! - Oxoácido: -oso/-ico según la valencia del átomo central, con hipo-/per-
//!   en los extremos (hipocloroso, cloroso, clórico, perclórico).
//! - Oxisal: el -oso del ácido pasa a -ito y el -ico a -ato.

use crate::elementos::*;

#[derive(Debug, Clone)]
pub struct Entrada {
    pub elemento: &'static Elemento,
    pub valencia: i32,
}

impl Entrada {
    pub fn new(simbolo: &str, valencia: i32) -> Result<Self, String> {
        match buscar(simbolo) {
            Some(e) => Ok(Entrada { elemento: e, valencia }),
            None => Err(format!(
                "No conozco el símbolo '{}'. Revisa la tabla periódica (ej.: Fe, O, Cl, Na).",
                normalizar_simbolo(simbolo)
            )),
        }
    }
    pub fn aviso_valencia(&self) -> Option<String> {
        if self.elemento.valencias.is_empty() {
            return Some(format!(
                "Ojo: {} es un gas noble y en condiciones normales no forma compuestos. Sigo con valencia {} porque así lo pediste, pero ese compuesto no existe en la práctica.",
                self.elemento.nombre, self.valencia
            ));
        }
        if !self.elemento.valencias.contains(&self.valencia) {
            Some(format!(
                "Ojo: {} normalmente usa valencia(s) {}, no {}. Sigo con {} porque así lo pediste, pero revísalo.",
                self.elemento.nombre,
                self.elemento
                    .valencias
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(", "),
                self.valencia,
                self.valencia
            ))
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub formula: String,
    pub tipo: String,
    pub tradicional: String,
    pub stock: String,
    pub sistematica: String,
    /// Nombre corto que se usa en la vida diaria, si lo hay (agua, sal común...).
    pub nombre_comun: Option<String>,
    pub explicacion: Vec<String>,
}

/// Nombre tradicional completo del metal, con acento correcto.
/// Ej.: Fe 2 -> ferroso, Fe 3 -> férrico.
fn nombre_metal_tradicional(e: &Elemento, valencia: i32) -> String {
    // Una sola valencia -> no hay oso/ico, se dice "de + nombre".
    if e.valencias.len() <= 1 {
        return format!("de {}", e.nombre);
    }
    // Formas tradicionales ya acentuadas (las que se usan en secundaria).
    let (oso, ico): (&str, &str) = match e.simbolo {
        "Fe" => ("ferroso", "férrico"),
        "Cu" => ("cuproso", "cúprico"),
        "Sn" => ("estannoso", "estánnico"),
        "Pb" => ("plumboso", "plúmbico"),
        "Hg" => ("mercuroso", "mercúrico"),
        "Au" => ("auroso", "áurico"),
        "Cr" => ("cromoso", "crómico"),
        "Mn" => ("manganoso", "mangánico"),
        "Ni" => ("niqueloso", "niquélico"),
        "Co" => ("cobaltoso", "cobáltico"),
        "Ti" => ("titanoso", "titánico"),
        "V" => ("vanadoso", "vanádico"),
        "Mo" => ("molibdenoso", "molíbdico"),
        "W" => ("wolframioso", "wólframico"),
        "U" => ("uranoso", "uránico"),
        "Pt" => ("platinoso", "platínico"),
        "Pd" => ("paladoso", "paládico"),
        "Tl" => ("taloso", "tálico"),
        "Bi" => ("bismutoso", "bismútico"),
        _ => {
            let raiz = e.raiz_tradicional.unwrap_or(e.raiz);
            // Fallback genérico (sin acento) para metales no listados.
            let _ = raiz;
            ("", "")
        }
    };
    if !oso.is_empty() {
        if e.valencias.len() == 2 {
            let menor = *e.valencias.iter().min().unwrap();
            return if valencia == menor { oso.to_string() } else { ico.to_string() };
        }
        let menor = *e.valencias.iter().min().unwrap();
        let mayor = *e.valencias.iter().max().unwrap();
        if valencia == menor {
            return format!("{} (poco usado)", oso);
        } else if valencia == mayor {
            return format!("{} (poco usado)", ico);
        } else {
            return format!("de {} (mejor usar Stock)", e.nombre);
        }
    }
    // Fallback: raíz + oso/ico
    let menor = *e.valencias.iter().min().unwrap();
    let sufijo = if valencia == menor { "oso" } else { "ico" };
    let raiz = e.raiz_tradicional.unwrap_or(e.raiz);
    format!("{}{}", raiz, sufijo)
}

fn nombre_metal_stock(e: &Elemento, valencia: i32) -> String {
    if e.valencias.len() <= 1 {
        format!("de {}", e.nombre)
    } else {
        format!("de {}({})", e.nombre, romano(valencia))
    }
}

/// Anión binario: Cl -> cloruro, S -> sulfuro, O -> óxido, H -> hidruro...
fn anion_binario(e: &Elemento) -> String {
    match e.simbolo {
        "O" => "óxido".to_string(),
        "H" => "hidruro".to_string(),
        // La raíz del ácido no siempre es la del anión:
        // azufre -> sulfuro (no sulfururo), fósforo -> fosfuro.
        "S" => "sulfuro".to_string(),
        "P" => "fosfuro".to_string(),
        "Si" => "siliciuro".to_string(),
        _ => format!("{}uro", e.raiz),
    }
}

/// Las funciones químicas que usa la app para nombrar.
/// (nombre, patrón, ejemplo, regla corta)
pub fn lista_funciones() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    vec![
        ("Óxido metálico", "Metal + O", "Fe2O3", "óxido + metal: -oso (valencia menor) / -ico (mayor), o Stock con (II), (III)..."),
        ("Óxido no metálico", "No metal + O", "CO2, SO3", "óxido de + no metal, con prefijos mono-, di-, tri-..."),
        ("Hidruro metálico", "Metal + H", "NaH, CaH2", "hidruro de + metal; el H actúa como negativo"),
        ("Hidruro no metálico", "H + No metal (gas)", "HCl, H2S", "cloruro / sulfuro de hidrógeno"),
        ("Ácido hidrácido", "H + No metal (en agua)", "HCl, H2S", "ácido + raíz + hídrico: ácido clorhídrico, ácido sulfhídrico"),
        ("Ácido oxoácido", "H + No metal + O", "H2SO4, HNO3", "ácido + -oso (valencia baja) / -ico (alta), con hipo- / per- en los extremos"),
        ("Hidróxido", "Metal + O + H", "Ca(OH)2, Fe(OH)3", "hidróxido de + metal; el grupo OH vale 1"),
        ("Sal binaria metálica", "Metal + No metal", "NaCl, CaS", "-uro de + metal: cloruro de sodio"),
        ("Sal binaria no metálica", "No metal + No metal", "PCl3, CS2", "no es una sal iónica, es un haluro no metálico, pero se nombra igual con -uro: tricloruro de fósforo"),
        ("Oxisal", "Metal + No metal + O", "NaNO3, CaSO4", "el -oso del ácido pasa a -ito y el -ico a -ato: nitrato, sulfato"),
        ("Sal ácida", "Metal + H + No metal (+ O)", "NaHCO3, KHSO4, NaHS", "queda H sin sustituir: hidrogeno- / dihidrogeno- + -uro / -ato / -ito de + metal"),
    ]
}

pub fn nombrar(entradas: &[Entrada]) -> Result<Resultado, String> {
    if entradas.len() < 2 || entradas.len() > 4 {
        return Err("Pon 2, 3 o 4 elementos. Ej.: Fe 3 O 2  |  H 1 S 6 O 2  |  Na 1 H 1 C 4 O 2".to_string());
    }
    for e in entradas {
        if e.valencia < 1 || e.valencia > 8 {
            return Err(format!("La valencia de {} debe ser entre 1 y 8.", e.elemento.simbolo));
        }
    }
    match entradas.len() {
        2 => nombrar_binario(entradas),
        3 => nombrar_ternario(entradas),
        _ => nombrar_cuaternario(entradas),
    }
}

// ---------------------------------------------------------------------------
// 2 elementos
// ---------------------------------------------------------------------------
fn nombrar_binario(entradas: &[Entrada]) -> Result<Resultado, String> {
    let a = &entradas[0];
    let b = &entradas[1];

    // Decidir cuál es el positivo (va primero en la fórmula).
    // Reglas: metal > no metal; H es positivo salvo con metal; O casi siempre negativo.
    let (pos, neg) = elegir_positivo_negativo(a, b);

    // Subíndices por mínimo común múltiplo: val_pos * x = val_neg * y
    let l = mcm(pos.valencia, neg.valencia);
    let x = l / pos.valencia;
    let y = l / neg.valencia;

    let formula = format!(
        "{}{}{}{}",
        pos.elemento.simbolo,
        sub(x),
        neg.elemento.simbolo,
        sub(y)
    );

    let anion = anion_binario(neg.elemento);
    let mut explicacion: Vec<String> = Vec::new();
    explicacion.push(format!(
        "1) Identifico los papeles: {} ({}) actúa como positivo y {} ({}) como negativo, porque {} es {} y {} es {}.",
        pos.elemento.nombre, pos.elemento.simbolo,
        neg.elemento.nombre, neg.elemento.simbolo,
        pos.elemento.nombre,
        if pos.elemento.tipo == Tipo::Metal { "metal" } else { "menos electronegativo" },
        neg.elemento.nombre,
        if neg.elemento.tipo == Tipo::Metal { "metal" } else { "no metal" },
    ));
    explicacion.push(format!(
        "2) Equilibro las cargas con el mínimo común múltiplo de {} y {}: mcm = {}. Por eso hacen falta {} átomo(s) de {} y {} átomo(s) de {}.",
        pos.valencia, neg.valencia, l, x, pos.elemento.simbolo, y, neg.elemento.simbolo
    ));
    explicacion.push(format!(
        "3) El elemento negativo se nombra con -uro: {} pasa a llamarse \"{}\". Por eso el nombre empieza por \"{}\".",
        neg.elemento.nombre, anion, anion
    ));

    // Casos especiales
    let nombre_comun = if pos.elemento.simbolo == "H" && neg.elemento.simbolo == "O" {
        Some("agua".to_string())
    } else if pos.elemento.simbolo == "Na" && neg.elemento.simbolo == "Cl" {
        Some("sal común".to_string())
    } else {
        None
    };

    // ¿Es un óxido? ¿Un hidruro? ¿Una sal binaria?
    let (tipo, tradicional, stock, sistematica) = if neg.elemento.simbolo == "O" {
        // Óxido
        let tipo = if pos.elemento.tipo == Tipo::Metal {
            "Óxido metálico".to_string()
        } else {
            "Óxido no metálico (anhídrido)".to_string()
        };
        let trad = if pos.elemento.tipo == Tipo::Metal {
            if pos.elemento.valencias.len() <= 1 {
                format!("óxido de {}", pos.elemento.nombre)
            } else {
                format!("óxido {}", nombre_metal_tradicional(pos.elemento, pos.valencia))
            }
        } else {
            format!("óxido de {}", pos.elemento.nombre)
        };
        let stk = format!("óxido {}", nombre_metal_stock(pos.elemento, pos.valencia));
        // "monóxido", no "monoóxido": dióxido, trióxido...
        let oxido_pref = if y == 1 {
            "monóxido".to_string()
        } else {
            format!("{}óxido", prefijo(y))
        };
        // Para no metal con 1 átomo, "monóxido de carbono" suena mejor que "monóxido de monocarbono".
        let sist = if x == 1 {
            format!("{} de {}", oxido_pref, pos.elemento.nombre)
        } else {
            format!("{} de {}{}", oxido_pref, prefijo(x), pos.elemento.nombre)
        };
        explicacion.push(format!(
            "4) Es un óxido porque lleva oxígeno. En tradicional, {} con valencia {} se dice \"{}\"; en Stock se escribe el número romano ({}); en sistemática se cuentan los átomos con mono-, di-, tri-...",
            pos.elemento.nombre, pos.valencia,
            if pos.elemento.tipo == Tipo::Metal { nombre_metal_tradicional(pos.elemento, pos.valencia) } else { format!("de {}", pos.elemento.nombre) },
            romano(pos.valencia)
        ));
        (tipo, trad, stk, sist)
    } else if neg.elemento.simbolo == "H" {
        // Hidruro metálico
        let tipo = "Hidruro".to_string();
        let trad = if pos.elemento.tipo == Tipo::Metal {
            if pos.elemento.valencias.len() <= 1 {
                format!("hidruro de {}", pos.elemento.nombre)
            } else {
                format!("hidruro {}", nombre_metal_tradicional(pos.elemento, pos.valencia))
            }
        } else {
            format!("hidruro de {}", pos.elemento.nombre)
        };
        let stk = format!("hidruro {}", nombre_metal_stock(pos.elemento, pos.valencia));
        let sist = format!("{}hidruro de {}", prefijo(y), pos.elemento.nombre);
        explicacion.push("4) Es un hidruro porque el hidrógeno actúa como negativo (H⁻) con un metal.".to_string());
        (tipo, trad, stk, sist)
    } else if pos.elemento.simbolo == "H" {
        // Hidruro volátil / ácido hidrácido en disolución: HCl, H2S...
        let tipo = "Hidruro volátil (ácido hidrácido en disolución acuosa)".to_string();
        let trad = format!("{} de hidrógeno", anion);
        let stk = trad.clone();
        let sist = format!("{} de hidrógeno", anion);
        explicacion.push(format!(
            "4) El hidrógeno es el positivo y {} el negativo. En gas se llama \"{} de hidrógeno\" y disuelto en agua es el ácido {}hídrico: por ejemplo, HCl en agua es ácido clorhídrico.",
            neg.elemento.nombre, anion, neg.elemento.raiz
        ));
        (tipo, trad, stk, sist)
    } else {
        // Sal binaria metal + no metal, o no metal + no metal
        let tipo = "Sal binaria".to_string();
        let trad = if pos.elemento.tipo == Tipo::Metal {
            if pos.elemento.valencias.len() <= 1 {
                format!("{} de {}", anion, pos.elemento.nombre)
            } else {
                format!("{} {}", anion, nombre_metal_tradicional(pos.elemento, pos.valencia))
            }
        } else {
            format!("{} de {}", anion, pos.elemento.nombre)
        };
        let stk = if pos.elemento.tipo == Tipo::Metal {
            format!("{} {}", anion, nombre_metal_stock(pos.elemento, pos.valencia))
        } else {
            format!("{} de {}", anion, pos.elemento.nombre)
        };
        let sist = if x == 1 {
            format!("{} de {}", anion_con_prefijo(&anion, y), pos.elemento.nombre)
        } else {
            format!("{} de {}{}", anion_con_prefijo(&anion, y), prefijo(x), pos.elemento.nombre)
        };
        explicacion.push(format!(
            "4) Es una sal binaria: el no metal toma -uro (\"{}\") y el metal se nombra después. Si el metal tiene dos valencias, la menor es -oso y la mayor -ico.",
            anion
        ));
        (tipo, trad, stk, sist)
    };

    Ok(Resultado {
        formula,
        tipo,
        tradicional,
        stock,
        sistematica,
        nombre_comun,
        explicacion,
    })
}

fn anion_con_prefijo(anion: &str, n: i32) -> String {
    if n == 1 {
        anion.to_string()
    } else {
        // cloruro -> dicloruro, sulfuro -> disulfuro...
        // El prefijo va antes de la raíz: di- + cloruro
        format!("{}{}", prefijo(n), anion)
    }
}

/// Decide positivo/negativo entre dos elementos.
fn elegir_positivo_negativo<'a>(a: &'a Entrada, b: &'a Entrada) -> (&'a Entrada, &'a Entrada) {
    // Metal siempre positivo frente a no metal.
    if a.elemento.tipo == Tipo::Metal && b.elemento.tipo == Tipo::NoMetal {
        return (a, b);
    }
    if b.elemento.tipo == Tipo::Metal && a.elemento.tipo == Tipo::NoMetal {
        return (b, a);
    }
    // Oxígeno casi siempre negativo.
    if a.elemento.simbolo == "O" {
        return (b, a);
    }
    if b.elemento.simbolo == "O" {
        return (a, b);
    }
    // Flúor siempre negativo.
    if a.elemento.simbolo == "F" {
        return (b, a);
    }
    if b.elemento.simbolo == "F" {
        return (a, b);
    }
    // Hidrógeno: positivo frente a no metal, negativo frente a metal (ya cubierto).
    if a.elemento.simbolo == "H" {
        return (a, b);
    }
    if b.elemento.simbolo == "H" {
        return (b, a);
    }
    // Dos no metales: el menos electronegativo es el positivo.
    if a.elemento.electronegatividad <= b.elemento.electronegatividad {
        (a, b)
    } else {
        (b, a)
    }
}

// ---------------------------------------------------------------------------
// 3 elementos
// ---------------------------------------------------------------------------
fn nombrar_ternario(entradas: &[Entrada]) -> Result<Resultado, String> {
    let simbolos: Vec<&str> = entradas.iter().map(|e| e.elemento.simbolo).collect();
    let tiene = |s: &str| simbolos.contains(&s);

    // Sal ácida binaria: metal + H + no metal, sin oxígeno. Ej.: NaHS.
    if tiene("H") && !tiene("O") {
        let metal = entradas.iter().find(|e| e.elemento.tipo == Tipo::Metal);
        let central = entradas
            .iter()
            .find(|e| e.elemento.tipo == Tipo::NoMetal && e.elemento.simbolo != "H");
        if let (Some(m), Some(c)) = (metal, central) {
            return sal_acida_binaria(m, c);
        }
    }

    if tiene("O") && tiene("H") {
        // ¿Hay un metal? -> hidróxido. ¿Hay un no metal central? -> oxoácido.
        let metal = entradas.iter().find(|e| e.elemento.tipo == Tipo::Metal);
        let central = entradas
            .iter()
            .find(|e| e.elemento.tipo == Tipo::NoMetal && e.elemento.simbolo != "O" && e.elemento.simbolo != "H");
        if let Some(m) = metal {
            return hidroxido(m, entradas);
        }
        if let Some(c) = central {
            return oxoacido_fn(c, entradas);
        }
        return Err("Con O y H necesito un metal (hidróxido) o un no metal central (oxoácido).".to_string());
    }

    if tiene("O") {
        // Metal + no metal central + O -> oxisal
        let metal = entradas.iter().find(|e| e.elemento.tipo == Tipo::Metal);
        let central = entradas
            .iter()
            .find(|e| e.elemento.tipo == Tipo::NoMetal && e.elemento.simbolo != "O");
        if let (Some(m), Some(c)) = (metal, central) {
            return oxisal(m, c);
        }
        return Err("Para una oxisal necesito un metal, un no metal central y oxígeno. Ej.: Na 1 S 6 O 2".to_string());
    }

    Err("Con 3 elementos solo cubro: hidróxido (metal + O + H), oxoácido (H + no metal + O), oxisal (metal + no metal + O) y sal ácida binaria (metal + H + no metal).".to_string())
}

// ---------------------------------------------------------------------------
// 4 elementos: sal ácida (oxisal ácida)
// ---------------------------------------------------------------------------
fn nombrar_cuaternario(entradas: &[Entrada]) -> Result<Resultado, String> {
    let simbolos: Vec<&str> = entradas.iter().map(|e| e.elemento.simbolo).collect();
    let tiene = |s: &str| simbolos.contains(&s);
    if tiene("H") && tiene("O") {
        let metal = entradas.iter().find(|e| e.elemento.tipo == Tipo::Metal);
        let central = entradas
            .iter()
            .find(|e| e.elemento.tipo == Tipo::NoMetal && e.elemento.simbolo != "O" && e.elemento.simbolo != "H");
        if let (Some(m), Some(c)) = (metal, central) {
            return sal_acida_oxisal(m, c);
        }
    }
    Err("Con 4 elementos solo cubro la sal ácida: metal + H + no metal + O. Ej.: Na 1 H 1 C 4 O 2 (NaHCO3) o K 1 H 1 S 6 O 2 (KHSO4).".to_string())
}

fn prefijo_hidrogeno(y: i32) -> &'static str {
    match y {
        1 => "hidrogeno",
        2 => "dihidrogeno",
        3 => "trihidrogeno",
        _ => "hidrogeno",
    }
}

fn sal_acida_binaria(metal: &Entrada, central: &Entrada) -> Result<Resultado, String> {
    // Ácido padre: H_a X, con a = valencia del no metal (H2S: a=2).
    let a = central.valencia;
    if a < 2 {
        return Err(format!(
            "No hay sal ácida de {}: su hidrácido H{} tiene solo 1 H, al sustituirlo queda la sal binaria normal ({}).",
            central.elemento.nombre,
            central.elemento.simbolo,
            anion_binario(central.elemento)
        ));
    }
    let y = a - 1; // H que quedan sin sustituir
    let z = metal.valencia; // nº de grupos (H_y X)
    let grupo = format!("H{}{}", sub(y), central.elemento.simbolo);
    let formula = if z == 1 {
        format!("{}{}", metal.elemento.simbolo, grupo)
    } else {
        format!("{}({}){}", metal.elemento.simbolo, grupo, z)
    };
    let nombre_anion = format!("{}{}", prefijo_hidrogeno(y), anion_binario(central.elemento));
    let tradicional = if metal.elemento.valencias.len() <= 1 {
        format!("{} de {}", nombre_anion, metal.elemento.nombre)
    } else {
        format!("{} {}", nombre_anion, nombre_metal_tradicional(metal.elemento, metal.valencia))
    };
    let stock = format!("{} {}", nombre_anion, nombre_metal_stock(metal.elemento, metal.valencia));
    let explicacion = vec![
        format!(
            "1) Es una sal ácida porque viene del hidrácido H{}{} y no se sustituyen todos sus H: quedan {} H sin sustituir.",
            sub(a), central.elemento.simbolo, y
        ),
        format!(
            "2) El metal {} (valencia {}) sustituye 1 H del ácido. El grupo que queda, {}⁻, se llama \"{}\": se pone hidrogeno- delante del anión -uro.",
            metal.elemento.nombre, metal.valencia, grupo, nombre_anion
        ),
        format!(
            "3) Equilibro: hacen falta {} grupo(s) {} para neutralizar al metal. Por eso la fórmula es {}.",
            z, grupo, formula
        ),
        "4) Por eso no es la sal normal: la sal normal no llevaría H (sería el sulfuro), y esta sí, porque el ácido era poliprótico (tenía 2 o más H).".to_string(),
    ];
    Ok(Resultado {
        formula,
        tipo: "Sal ácida binaria".to_string(),
        tradicional: tradicional.clone(),
        stock,
        sistematica: tradicional,
        nombre_comun: None,
        explicacion,
    })
}

fn sal_acida_oxisal(metal: &Entrada, central: &Entrada) -> Result<Resultado, String> {
    let info = match oxoacido(central.elemento.simbolo, central.valencia) {
        Some(v) => v,
        None => {
            return Err(format!(
                "No tengo la sal ácida de {} con valencia {}. Prueba con S 6, C 4 o P 5.",
                central.elemento.nombre, central.valencia
            ))
        }
    };
    let a = info.h; // H del ácido padre
    if a < 2 {
        return Err(format!(
            "No hay sal ácida de {}: su ácido {} tiene solo 1 H, al sustituirlo queda la oxisal normal ({}).",
            central.elemento.nombre, info.acido, info.anion
        ));
    }
    let y = a - 1; // H que quedan
    let z = metal.valencia; // nº de grupos anión
    let grupo = format!("H{}{}O{}", sub(y), central.elemento.simbolo, sub(info.o));
    let formula = if z == 1 {
        format!("{}{}", metal.elemento.simbolo, grupo)
    } else {
        format!("{}({}){}", metal.elemento.simbolo, grupo, z)
    };
    let nombre_anion = format!("{}{}", prefijo_hidrogeno(y), info.anion);
    let tradicional = if metal.elemento.valencias.len() <= 1 {
        format!("{} de {}", nombre_anion, metal.elemento.nombre)
    } else {
        format!("{} {}", nombre_anion, nombre_metal_tradicional(metal.elemento, metal.valencia))
    };
    let stock = format!("{} {}", nombre_anion, nombre_metal_stock(metal.elemento, metal.valencia));
    let nombre_comun = if metal.elemento.simbolo == "Na" && central.elemento.simbolo == "C" {
        Some("bicarbonato de sodio".to_string())
    } else {
        None
    };
    let explicacion = vec![
        format!(
            "1) Es una sal ácida porque viene del ácido {} (H{}{}O{}) y no se sustituyen todos sus H: quedan {} H sin sustituir.",
            info.acido, sub(a), central.elemento.simbolo, sub(info.o), y
        ),
        format!(
            "2) El metal {} (valencia {}) sustituye 1 H del ácido. El grupo que queda, {}⁻, se llama \"{}\": hidrogeno- delante del anión -ato / -ito.",
            metal.elemento.nombre, metal.valencia, grupo, nombre_anion
        ),
        format!(
            "3) Equilibro: hacen falta {} grupo(s) {} para neutralizar al metal. Por eso la fórmula es {}.",
            z, grupo, formula
        ),
        "4) Por eso no es la oxisal normal: la oxisal normal no llevaría H (sería el carbonato o el sulfato), y esta sí, porque el ácido era poliprótico.".to_string(),
    ];
    Ok(Resultado {
        formula,
        tipo: "Sal ácida".to_string(),
        tradicional: tradicional.clone(),
        stock,
        sistematica: tradicional,
        nombre_comun,
        explicacion,
    })
}

fn hidroxido(metal: &Entrada, entradas: &[Entrada]) -> Result<Resultado, String> {
    let n = metal.valencia; // nº de grupos OH
    let formula = if n == 1 {
        format!("{}OH", metal.elemento.simbolo)
    } else {
        format!("{}(OH){}", metal.elemento.simbolo, n)
    };
    let tradicional = if metal.elemento.valencias.len() <= 1 {
        format!("hidróxido de {}", metal.elemento.nombre)
    } else {
        format!("hidróxido {}", nombre_metal_tradicional(metal.elemento, metal.valencia))
    };
    let stock = format!("hidróxido {}", nombre_metal_stock(metal.elemento, metal.valencia));
    let sistematica = if n == 1 {
        format!("hidróxido de {}", metal.elemento.nombre)
    } else {
        format!("{}hidróxido de {}", prefijo(n), metal.elemento.nombre)
    };

    let _ = entradas;
    let mut explicacion = vec![
        format!(
            "1) Es un hidróxido porque lleva el grupo OH⁻. El metal {} tiene valencia {}, así que necesita {} grupo(s) OH para neutralizar su carga positiva.",
            metal.elemento.nombre, metal.valencia, n
        ),
        "2) El grupo hidróxido (OH) siempre vale 1 en negativo, por eso el subíndice del metal es 1 y el de (OH) es la valencia del metal.".to_string(),
        format!(
            "3) Se nombra \"hidróxido\" + el metal. Si el metal tiene dos valencias, la menor es -oso y la mayor -ico; en Stock se pone el número romano ({}).",
            romano(metal.valencia)
        ),
    ];
    if metal.elemento.valencias.len() > 1 {
        explicacion.push(format!(
            "   Por eso {} con valencia {} es \"{}\".",
            metal.elemento.nombre, metal.valencia,
            nombre_metal_tradicional(metal.elemento, metal.valencia)
        ));
    }
    Ok(Resultado {
        formula,
        tipo: "Hidróxido".to_string(),
        tradicional,
        stock,
        sistematica,
        nombre_comun: None,
        explicacion,
    })
}

fn oxoacido_fn(central: &Entrada, entradas: &[Entrada]) -> Result<Resultado, String> {
    let h_entrada = entradas.iter().find(|e| e.elemento.simbolo == "H").unwrap();
    let _ = h_entrada;
    let info = match oxoacido(central.elemento.simbolo, central.valencia) {
        Some(v) => v,
        None => {
            return Err(format!(
                "No tengo el oxoácido de {} con valencia {}. Prueba con Cl 1/3/5/7, S 4/6, N 3/5, P/As/Sb 3/5, Te 4/6 o C 4.",
                central.elemento.nombre, central.valencia
            ))
        }
    };
    let formula = format!(
        "H{}{}O{}",
        sub(info.h),
        central.elemento.simbolo,
        sub(info.o)
    );
    // Nombre completo ya acentuado desde la tabla (ej. "sulfúrico", no "sulfurico").
    let nombre_acido = format!("ácido {}", info.acido);
    let tradicional = nombre_acido.clone();
    let stock = nombre_acido.clone();
    let sistematica = format!("{} (en secundaria se usa la tradicional)", nombre_acido);

    let mut explicacion = vec![
        format!(
            "1) Es un oxoácido porque lleva hidrógeno + un no metal central ({}) + oxígeno. Su fórmula conocida es H{}{}O{}.",
            central.elemento.nombre, sub(info.h), central.elemento.simbolo, sub(info.o)
        ),
        format!(
            "2) El átomo central es {} con valencia {}. Esa valencia decide el sufijo: valencia baja -> -oso, valencia alta -> -ico.",
            central.elemento.nombre, central.valencia
        ),
    ];
    // Explicación del prefijo según la serie del halógeno
    if central.elemento.simbolo == "Cl" || central.elemento.simbolo == "Br" || central.elemento.simbolo == "I" {
        explicacion.push(format!(
            "3) El cloro (y el bromo y el yodo) tienen 4 valencias: 1, 3, 5 y 7. Por eso hay 4 ácidos: hipo-...-oso (1), ...-oso (3), ...-ico (5) y per-...-ico (7). Con valencia {} toca \"{}\".",
            central.valencia, info.acido
        ));
    } else if central.elemento.simbolo == "S" {
        explicacion.push("3) El azufre tiene valencias 4 y 6: con 4 es sulfuroso (H2SO3) y con 6 es sulfúrico (H2SO4).".to_string());
    } else if central.elemento.simbolo == "N" {
        explicacion.push("3) El nitrógeno tiene valencias 3 y 5: con 3 es nitroso (HNO2) y con 5 es nítrico (HNO3).".to_string());
    } else if central.elemento.simbolo == "P" {
        explicacion.push("3) El fósforo tiene valencias 3 y 5: con 3 es fosforoso (H3PO3) y con 5 es fosfórico (H3PO4).".to_string());
    } else {
        explicacion.push(format!(
            "3) Con valencia {} el sufijo es -{}, por eso el ácido se llama \"{}\".",
            central.valencia, info.sufijo_acido, nombre_acido
        ));
    }
    explicacion.push(format!(
        "4) Por eso no se llama de otra forma: el nombre guarda la valencia del átomo central. Si cambiara la valencia, cambiaría el sufijo (y el prefijo hipo-/per- si fuera un extremo)."
    ));
    let _ = sistematica.clone();
    Ok(Resultado {
        formula,
        tipo: "Oxoácido".to_string(),
        tradicional,
        stock,
        sistematica,
        nombre_comun: None,
        explicacion,
    })
}

fn oxisal(metal: &Entrada, central: &Entrada) -> Result<Resultado, String> {
    let info = match oxoacido(central.elemento.simbolo, central.valencia) {
        Some(v) => v,
        None => {
            return Err(format!(
                "No tengo la oxisal de {} con valencia {}. Prueba con Cl 1/3/5/7, S 4/6, N 3/5, P/As/Sb 3/5, Te 4/6 o C 4.",
                central.elemento.nombre, central.valencia
            ))
        }
    };
    // La carga del anión es el nº de H del ácido (ej. SO4²⁻, NO3⁻, PO4³⁻).
    let carga_anion = info.h;
    let l = mcm(metal.valencia, carga_anion);
    let x_metal = l / metal.valencia;
    let y_anion = l / carga_anion;

    // Fórmula: Metal_x (Central O_o)_y
    // Si x_metal > 1, va tras el metal: Ca3(PO4)2
    let formula = if y_anion == 1 {
        format!(
            "{}{}{}O{}",
            metal.elemento.simbolo,
            sub(x_metal),
            central.elemento.simbolo,
            sub(info.o)
        )
    } else {
        format!(
            "{}{}({}O{}){}",
            metal.elemento.simbolo,
            sub(x_metal),
            central.elemento.simbolo,
            sub(info.o),
            y_anion
        )
    };

    let nombre_anion = info.anion.to_string();
    let tradicional = if metal.elemento.valencias.len() <= 1 {
        format!("{} de {}", nombre_anion, metal.elemento.nombre)
    } else {
        format!("{} {}", nombre_anion, nombre_metal_tradicional(metal.elemento, metal.valencia))
    };
    let stock = format!("{} {}", nombre_anion, nombre_metal_stock(metal.elemento, metal.valencia));
    let sistematica = tradicional.clone();

    let explicacion = vec![
        format!(
            "1) Es una oxisal: viene del oxoácido de {} (valencia {}). Ese ácido es \"ácido {}\" y su anión es \"{}\" con carga {}⁻.",
            central.elemento.nombre, central.valencia,
            info.acido,
            nombre_anion, carga_anion
        ),
        "2) Regla clave: el sufijo del ácido se transforma en el de la sal: -oso pasa a -ito y -ico pasa a -ato. Por eso no se dice \"sulfúrico de sodio\", se dice \"sulfato de sodio\".".to_string(),
        format!(
            "3) Equilibro cargas: el metal {} vale +{} y el anión vale -{}. Con el mcm de {} y {} hacen falta {} átomo(s) de metal y {} grupo(s) anión. Por eso la fórmula es {}.",
            metal.elemento.nombre, metal.valencia, carga_anion,
            metal.valencia, carga_anion, x_metal, y_anion, formula
        ),
        format!(
            "4) Si el grupo anión se repite ({} veces), va entre paréntesis: ({}O{}){}. Si es una sola vez, no hace falta paréntesis.",
            y_anion, central.elemento.simbolo, sub(info.o), if y_anion == 1 { "".to_string() } else { y_anion.to_string() }
        ),
    ];

    Ok(Resultado {
        formula,
        tipo: "Oxisal".to_string(),
        tradicional,
        stock,
        sistematica,
        nombre_comun: None,
        explicacion,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nombrar_str(partes: &[(&str, i32)]) -> Resultado {
        let entradas: Vec<Entrada> = partes
            .iter()
            .map(|(s, v)| Entrada::new(s, *v).unwrap())
            .collect();
        nombrar(&entradas).unwrap()
    }

    #[test]
    fn oxido_de_hierro_ii() {
        let r = nombrar_str(&[("Fe", 2), ("O", 2)]);
        assert_eq!(r.formula, "FeO");
        assert_eq!(r.tradicional, "óxido ferroso");
        assert_eq!(r.stock, "óxido de hierro(II)");
    }

    #[test]
    fn oxido_de_hierro_iii() {
        let r = nombrar_str(&[("Fe", 3), ("O", 2)]);
        assert_eq!(r.formula, "Fe2O3");
        assert_eq!(r.tradicional, "óxido férrico");
        assert_eq!(r.stock, "óxido de hierro(III)");
    }

    #[test]
    fn oxido_de_sodio() {
        let r = nombrar_str(&[("Na", 1), ("O", 2)]);
        assert_eq!(r.formula, "Na2O");
        assert_eq!(r.tradicional, "óxido de sodio");
    }

    #[test]
    fn cloruro_de_sodio() {
        let r = nombrar_str(&[("Na", 1), ("Cl", 1)]);
        assert_eq!(r.formula, "NaCl");
        assert_eq!(r.tradicional, "cloruro de sodio");
    }

    #[test]
    fn agua() {
        let r = nombrar_str(&[("H", 1), ("O", 2)]);
        assert_eq!(r.formula, "H2O");
        assert_eq!(r.nombre_comun.as_deref(), Some("agua"));
    }

    #[test]
    fn hidroxido_de_calcio() {
        let r = nombrar_str(&[("Ca", 2), ("O", 2), ("H", 1)]);
        assert_eq!(r.formula, "Ca(OH)2");
        assert_eq!(r.tradicional, "hidróxido de calcio");
    }

    #[test]
    fn hidroxido_ferrico() {
        let r = nombrar_str(&[("Fe", 3), ("O", 2), ("H", 1)]);
        assert_eq!(r.formula, "Fe(OH)3");
        assert_eq!(r.tradicional, "hidróxido férrico");
    }

    #[test]
    fn acido_sulfurico() {
        let r = nombrar_str(&[("H", 1), ("S", 6), ("O", 2)]);
        assert_eq!(r.formula, "H2SO4");
        assert_eq!(r.tradicional, "ácido sulfúrico");
    }

    #[test]
    fn acido_nitrico() {
        let r = nombrar_str(&[("H", 1), ("N", 5), ("O", 2)]);
        assert_eq!(r.formula, "HNO3");
        assert_eq!(r.tradicional, "ácido nítrico");
    }

    #[test]
    fn acido_hipocloroso() {
        let r = nombrar_str(&[("H", 1), ("Cl", 1), ("O", 2)]);
        assert_eq!(r.formula, "HClO");
        assert_eq!(r.tradicional, "ácido hipocloroso");
    }

    #[test]
    fn nitrato_de_sodio() {
        let r = nombrar_str(&[("Na", 1), ("N", 5), ("O", 2)]);
        assert_eq!(r.formula, "NaNO3");
        assert_eq!(r.tradicional, "nitrato de sodio");
    }

    #[test]
    fn sulfato_de_calcio() {
        let r = nombrar_str(&[("Ca", 2), ("S", 6), ("O", 2)]);
        assert_eq!(r.formula, "CaSO4");
        assert_eq!(r.tradicional, "sulfato de calcio");
    }

    #[test]
    fn fosfato_de_calcio() {
        let r = nombrar_str(&[("Ca", 2), ("P", 5), ("O", 2)]);
        assert_eq!(r.formula, "Ca3(PO4)2");
        assert_eq!(r.tradicional, "fosfato de calcio");
    }

    #[test]
    fn perclorato_de_potasio() {
        let r = nombrar_str(&[("K", 1), ("Cl", 7), ("O", 2)]);
        assert_eq!(r.formula, "KClO4");
        assert_eq!(r.tradicional, "perclorato de potasio");
    }

    #[test]
    fn tabla_completa_118() {
        assert_eq!(ELEMENTOS.len(), 118);
        // Sin duplicados y en orden atómico: H primero, Og último.
        assert_eq!(ELEMENTOS.first().unwrap().simbolo, "H");
        assert_eq!(ELEMENTOS.last().unwrap().simbolo, "Og");
        let mut simbolos: Vec<&str> = ELEMENTOS.iter().map(|e| e.simbolo).collect();
        simbolos.sort();
        simbolos.dedup();
        assert_eq!(simbolos.len(), 118);
    }

    #[test]
    fn dioxido_de_titanio() {
        let r = nombrar_str(&[("Ti", 4), ("O", 2)]);
        assert_eq!(r.formula, "TiO2");
        assert_eq!(r.stock, "óxido de titanio(IV)");
        assert_eq!(r.sistematica, "dióxido de titanio");
    }

    #[test]
    fn oxido_de_uranio_vi() {
        let r = nombrar_str(&[("U", 6), ("O", 2)]);
        assert_eq!(r.formula, "UO3");
        assert_eq!(r.stock, "óxido de uranio(VI)");
    }

    #[test]
    fn oxido_de_osmio_viii() {
        let r = nombrar_str(&[("Os", 8), ("O", 2)]);
        assert_eq!(r.formula, "OsO4");
        assert_eq!(r.stock, "óxido de osmio(VIII)");
    }

    #[test]
    fn acido_arsenico() {
        let r = nombrar_str(&[("H", 1), ("As", 5), ("O", 2)]);
        assert_eq!(r.formula, "H3AsO4");
        assert_eq!(r.tradicional, "ácido arsénico");
    }

    #[test]
    fn gas_noble_avisa() {
        let e = Entrada::new("He", 1).unwrap();
        assert!(e.aviso_valencia().unwrap().contains("gas noble"));
    }

    #[test]
    fn ficha_hierro() {
        let e = buscar("Fe").unwrap();
        assert_eq!(e.numero_atomico, 26);
        assert!((e.masa - 55.845).abs() < 0.01);
        assert_eq!(e.grupo, 8);
        assert_eq!(e.periodo, 4);
        assert_eq!(e.familia, "metal de transición");
        assert_eq!(e.bloque, "d");
        assert_eq!(e.estado, "sólido");
    }

    #[test]
    fn ficha_cloro_y_uranio() {
        let cl = buscar("Cl").unwrap();
        assert_eq!(cl.numero_atomico, 17);
        assert_eq!(cl.grupo, 17);
        assert_eq!(cl.periodo, 3);
        assert_eq!(cl.familia, "halógeno");
        let u = buscar("U").unwrap();
        assert_eq!(u.numero_atomico, 92);
        assert_eq!(u.periodo, 7);
        assert_eq!(u.familia, "actínido");
        assert_eq!(u.grupo, 0); // bloque f, sin grupo numerado
    }

    #[test]
    fn ficha_oganeson() {
        let og = buscar("Og").unwrap();
        assert_eq!(og.numero_atomico, 118);
        assert_eq!(og.grupo, 18);
        assert_eq!(og.periodo, 7);
        assert_eq!(og.familia, "gas noble");
    }

    #[test]
    fn lista_funciones_completa() {
        let lista = lista_funciones();
        assert_eq!(lista.len(), 11);
        assert!(lista.iter().any(|(n, _, _, _)| *n == "Sal ácida"));
        assert!(lista.iter().any(|(n, _, _, _)| *n == "Óxido metálico"));
        assert!(lista.iter().any(|(n, _, _, _)| *n == "Ácido oxoácido"));
    }

    #[test]
    fn bicarbonato_de_sodio() {
        let entradas: Vec<Entrada> = [("Na", 1), ("H", 1), ("C", 4), ("O", 2)]
            .iter()
            .map(|(s, v)| Entrada::new(s, *v).unwrap())
            .collect();
        let r = nombrar(&entradas).unwrap();
        assert_eq!(r.formula, "NaHCO3");
        assert_eq!(r.tradicional, "hidrogenocarbonato de sodio");
        assert_eq!(r.nombre_comun.as_deref(), Some("bicarbonato de sodio"));
    }

    #[test]
    fn hidrogenosulfato_de_potasio() {
        let entradas: Vec<Entrada> = [("K", 1), ("H", 1), ("S", 6), ("O", 2)]
            .iter()
            .map(|(s, v)| Entrada::new(s, *v).unwrap())
            .collect();
        let r = nombrar(&entradas).unwrap();
        assert_eq!(r.formula, "KHSO4");
        assert_eq!(r.tradicional, "hidrogenosulfato de potasio");
    }

    #[test]
    fn dihidrogenofosfato_de_sodio() {
        let entradas: Vec<Entrada> = [("Na", 1), ("H", 1), ("P", 5), ("O", 2)]
            .iter()
            .map(|(s, v)| Entrada::new(s, *v).unwrap())
            .collect();
        let r = nombrar(&entradas).unwrap();
        assert_eq!(r.formula, "NaH2PO4");
        assert_eq!(r.tradicional, "dihidrogenofosfato de sodio");
    }

    #[test]
    fn bicarbonato_de_calcio() {
        let entradas: Vec<Entrada> = [("Ca", 2), ("H", 1), ("C", 4), ("O", 2)]
            .iter()
            .map(|(s, v)| Entrada::new(s, *v).unwrap())
            .collect();
        let r = nombrar(&entradas).unwrap();
        assert_eq!(r.formula, "Ca(HCO3)2");
        assert_eq!(r.tradicional, "hidrogenocarbonato de calcio");
    }

    #[test]
    fn hidrogenosulfuro_de_sodio() {
        let r = nombrar_str(&[("Na", 1), ("H", 1), ("S", 2)]);
        assert_eq!(r.formula, "NaHS");
        assert_eq!(r.tradicional, "hidrogenosulfuro de sodio");
    }

    #[test]
    fn sal_binaria_no_metalica() {
        let r = nombrar_str(&[("P", 3), ("Cl", 1)]);
        assert_eq!(r.formula, "PCl3");
        assert_eq!(r.tradicional, "cloruro de fósforo");
    }
}

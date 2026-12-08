//! Tabla periódica completa: los 118 elementos.
//! `valencias` son las valencias (valor absoluto) más habituales.
//! Los gases nobles (He, Ne, Ar, Kr, Rn, Og) llevan lista vacía:
//! en condiciones normales no forman compuestos.
//! El usuario puede usar otra valencia: el programa avisa, pero sigue.
//!
//! Datos de la ficha: número atómico (Z), masa atómica aproximada (u),
//! grupo (0 = bloque f, sin grupo numerado), periodo, familia,
//! bloque (s/p/d/f) y estado a 25 °C.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Metal,
    NoMetal,
}

#[derive(Debug, Clone, Copy)]
pub struct Elemento {
    pub simbolo: &'static str,
    pub nombre: &'static str,
    pub tipo: Tipo,
    /// Valencias habituales (valor absoluto, sin signo).
    pub valencias: &'static [i32],
    /// Raíz para nombrar el anión / el ácido: clor-, sulfur-, nitr-...
    pub raiz: &'static str,
    /// Raíz tradicional del metal cuando tiene 2 valencias: ferr-, cupr-...
    /// Si es None se usa el nombre tal cual + oso/ico.
    pub raiz_tradicional: Option<&'static str>,
    /// Electronegatividad aproximada (Pauling), para decidir
    /// cuál de dos no metales actúa como positivo.
    pub electronegatividad: f32,
    /// Número atómico (Z).
    pub numero_atomico: u8,
    /// Masa atómica aproximada en u. Para los radiactivos/sintéticos,
    /// masa del isótopo más estable conocido.
    pub masa: f32,
    /// Grupo 1-18. 0 = bloque f (lantánidos/actínidos interiores, sin grupo).
    pub grupo: u8,
    /// Periodo 1-7.
    pub periodo: u8,
    /// Familia: metal alcalino, alcalinotérreo, metal de transición,
    /// metal post-transición, metaloide, no metal, halógeno, gas noble,
    /// lantánido o actínido.
    pub familia: &'static str,
    /// Bloque: s, p, d o f.
    pub bloque: &'static str,
    /// Estado a 25 °C: sólido, líquido o gas.
    pub estado: &'static str,
}

// Ordenados por número atómico, del 1 al 118.
pub const ELEMENTOS: &[Elemento] = &[
    Elemento { simbolo: "H", nombre: "hidrógeno", tipo: Tipo::NoMetal, valencias: &[1], raiz: "hidr", raiz_tradicional: None, electronegatividad: 2.20, numero_atomico: 1, masa: 1.008, grupo: 1, periodo: 1, familia: "no metal", bloque: "s", estado: "gas" },
    Elemento { simbolo: "He", nombre: "helio", tipo: Tipo::NoMetal, valencias: &[], raiz: "hel", raiz_tradicional: None, electronegatividad: 3.00, numero_atomico: 2, masa: 4.003, grupo: 18, periodo: 1, familia: "gas noble", bloque: "s", estado: "gas" },
    Elemento { simbolo: "Li", nombre: "litio", tipo: Tipo::Metal, valencias: &[1], raiz: "lit", raiz_tradicional: None, electronegatividad: 0.98, numero_atomico: 3, masa: 6.94, grupo: 1, periodo: 2, familia: "metal alcalino", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "Be", nombre: "berilio", tipo: Tipo::Metal, valencias: &[2], raiz: "beril", raiz_tradicional: None, electronegatividad: 1.57, numero_atomico: 4, masa: 9.012, grupo: 2, periodo: 2, familia: "metal alcalinotérreo", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "B", nombre: "boro", tipo: Tipo::NoMetal, valencias: &[3], raiz: "bor", raiz_tradicional: None, electronegatividad: 2.04, numero_atomico: 5, masa: 10.81, grupo: 13, periodo: 2, familia: "metaloide", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "C", nombre: "carbono", tipo: Tipo::NoMetal, valencias: &[2, 4], raiz: "carb", raiz_tradicional: None, electronegatividad: 2.55, numero_atomico: 6, masa: 12.011, grupo: 14, periodo: 2, familia: "no metal", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "N", nombre: "nitrógeno", tipo: Tipo::NoMetal, valencias: &[1, 2, 3, 4, 5], raiz: "nitr", raiz_tradicional: None, electronegatividad: 3.04, numero_atomico: 7, masa: 14.007, grupo: 15, periodo: 2, familia: "no metal", bloque: "p", estado: "gas" },
    Elemento { simbolo: "O", nombre: "oxígeno", tipo: Tipo::NoMetal, valencias: &[2], raiz: "ox", raiz_tradicional: None, electronegatividad: 3.44, numero_atomico: 8, masa: 15.999, grupo: 16, periodo: 2, familia: "no metal", bloque: "p", estado: "gas" },
    Elemento { simbolo: "F", nombre: "flúor", tipo: Tipo::NoMetal, valencias: &[1], raiz: "fluor", raiz_tradicional: None, electronegatividad: 3.98, numero_atomico: 9, masa: 18.998, grupo: 17, periodo: 2, familia: "halógeno", bloque: "p", estado: "gas" },
    Elemento { simbolo: "Ne", nombre: "neón", tipo: Tipo::NoMetal, valencias: &[], raiz: "ne", raiz_tradicional: None, electronegatividad: 3.00, numero_atomico: 10, masa: 20.180, grupo: 18, periodo: 2, familia: "gas noble", bloque: "p", estado: "gas" },
    Elemento { simbolo: "Na", nombre: "sodio", tipo: Tipo::Metal, valencias: &[1], raiz: "sod", raiz_tradicional: None, electronegatividad: 0.93, numero_atomico: 11, masa: 22.990, grupo: 1, periodo: 3, familia: "metal alcalino", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "Mg", nombre: "magnesio", tipo: Tipo::Metal, valencias: &[2], raiz: "magnes", raiz_tradicional: None, electronegatividad: 1.31, numero_atomico: 12, masa: 24.305, grupo: 2, periodo: 3, familia: "metal alcalinotérreo", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "Al", nombre: "aluminio", tipo: Tipo::Metal, valencias: &[3], raiz: "alumin", raiz_tradicional: None, electronegatividad: 1.61, numero_atomico: 13, masa: 26.982, grupo: 13, periodo: 3, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Si", nombre: "silicio", tipo: Tipo::NoMetal, valencias: &[4], raiz: "silic", raiz_tradicional: None, electronegatividad: 1.90, numero_atomico: 14, masa: 28.085, grupo: 14, periodo: 3, familia: "metaloide", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "P", nombre: "fósforo", tipo: Tipo::NoMetal, valencias: &[3, 5], raiz: "fosfor", raiz_tradicional: None, electronegatividad: 2.19, numero_atomico: 15, masa: 30.974, grupo: 15, periodo: 3, familia: "no metal", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "S", nombre: "azufre", tipo: Tipo::NoMetal, valencias: &[2, 4, 6], raiz: "sulfur", raiz_tradicional: None, electronegatividad: 2.58, numero_atomico: 16, masa: 32.06, grupo: 16, periodo: 3, familia: "no metal", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Cl", nombre: "cloro", tipo: Tipo::NoMetal, valencias: &[1, 3, 5, 7], raiz: "clor", raiz_tradicional: None, electronegatividad: 3.16, numero_atomico: 17, masa: 35.45, grupo: 17, periodo: 3, familia: "halógeno", bloque: "p", estado: "gas" },
    Elemento { simbolo: "Ar", nombre: "argón", tipo: Tipo::NoMetal, valencias: &[], raiz: "arg", raiz_tradicional: None, electronegatividad: 3.00, numero_atomico: 18, masa: 39.948, grupo: 18, periodo: 3, familia: "gas noble", bloque: "p", estado: "gas" },
    Elemento { simbolo: "K", nombre: "potasio", tipo: Tipo::Metal, valencias: &[1], raiz: "potas", raiz_tradicional: None, electronegatividad: 0.82, numero_atomico: 19, masa: 39.098, grupo: 1, periodo: 4, familia: "metal alcalino", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "Ca", nombre: "calcio", tipo: Tipo::Metal, valencias: &[2], raiz: "calc", raiz_tradicional: None, electronegatividad: 1.00, numero_atomico: 20, masa: 40.078, grupo: 2, periodo: 4, familia: "metal alcalinotérreo", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "Sc", nombre: "escandio", tipo: Tipo::Metal, valencias: &[3], raiz: "escand", raiz_tradicional: None, electronegatividad: 1.36, numero_atomico: 21, masa: 44.956, grupo: 3, periodo: 4, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Ti", nombre: "titanio", tipo: Tipo::Metal, valencias: &[2, 3, 4], raiz: "titan", raiz_tradicional: Some("titan"), electronegatividad: 1.54, numero_atomico: 22, masa: 47.867, grupo: 4, periodo: 4, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "V", nombre: "vanadio", tipo: Tipo::Metal, valencias: &[2, 3, 4, 5], raiz: "vanad", raiz_tradicional: Some("vanad"), electronegatividad: 1.63, numero_atomico: 23, masa: 50.942, grupo: 5, periodo: 4, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Cr", nombre: "cromo", tipo: Tipo::Metal, valencias: &[2, 3, 6], raiz: "crom", raiz_tradicional: Some("crom"), electronegatividad: 1.66, numero_atomico: 24, masa: 51.996, grupo: 6, periodo: 4, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Mn", nombre: "manganeso", tipo: Tipo::Metal, valencias: &[2, 3, 4, 6, 7], raiz: "manganes", raiz_tradicional: Some("mangan"), electronegatividad: 1.55, numero_atomico: 25, masa: 54.938, grupo: 7, periodo: 4, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Fe", nombre: "hierro", tipo: Tipo::Metal, valencias: &[2, 3], raiz: "hier", raiz_tradicional: Some("ferr"), electronegatividad: 1.83, numero_atomico: 26, masa: 55.845, grupo: 8, periodo: 4, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Co", nombre: "cobalto", tipo: Tipo::Metal, valencias: &[2, 3], raiz: "cobalt", raiz_tradicional: Some("cobalt"), electronegatividad: 1.88, numero_atomico: 27, masa: 58.933, grupo: 9, periodo: 4, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Ni", nombre: "níquel", tipo: Tipo::Metal, valencias: &[2, 3], raiz: "niquel", raiz_tradicional: Some("niquel"), electronegatividad: 1.91, numero_atomico: 28, masa: 58.693, grupo: 10, periodo: 4, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Cu", nombre: "cobre", tipo: Tipo::Metal, valencias: &[1, 2], raiz: "cobr", raiz_tradicional: Some("cupr"), electronegatividad: 1.90, numero_atomico: 29, masa: 63.546, grupo: 11, periodo: 4, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Zn", nombre: "cinc", tipo: Tipo::Metal, valencias: &[2], raiz: "cinc", raiz_tradicional: None, electronegatividad: 1.65, numero_atomico: 30, masa: 65.38, grupo: 12, periodo: 4, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Ga", nombre: "galio", tipo: Tipo::Metal, valencias: &[3], raiz: "gal", raiz_tradicional: None, electronegatividad: 1.81, numero_atomico: 31, masa: 69.723, grupo: 13, periodo: 4, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Ge", nombre: "germanio", tipo: Tipo::NoMetal, valencias: &[2, 4], raiz: "german", raiz_tradicional: None, electronegatividad: 2.01, numero_atomico: 32, masa: 72.630, grupo: 14, periodo: 4, familia: "metaloide", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "As", nombre: "arsénico", tipo: Tipo::NoMetal, valencias: &[3, 5], raiz: "arsen", raiz_tradicional: None, electronegatividad: 2.18, numero_atomico: 33, masa: 74.922, grupo: 15, periodo: 4, familia: "metaloide", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Se", nombre: "selenio", tipo: Tipo::NoMetal, valencias: &[2, 4, 6], raiz: "selen", raiz_tradicional: None, electronegatividad: 2.55, numero_atomico: 34, masa: 78.971, grupo: 16, periodo: 4, familia: "no metal", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Br", nombre: "bromo", tipo: Tipo::NoMetal, valencias: &[1, 3, 5, 7], raiz: "brom", raiz_tradicional: None, electronegatividad: 2.96, numero_atomico: 35, masa: 79.904, grupo: 17, periodo: 4, familia: "halógeno", bloque: "p", estado: "líquido" },
    Elemento { simbolo: "Kr", nombre: "criptón", tipo: Tipo::NoMetal, valencias: &[], raiz: "cript", raiz_tradicional: None, electronegatividad: 3.00, numero_atomico: 36, masa: 83.798, grupo: 18, periodo: 4, familia: "gas noble", bloque: "p", estado: "gas" },
    Elemento { simbolo: "Rb", nombre: "rubidio", tipo: Tipo::Metal, valencias: &[1], raiz: "rubid", raiz_tradicional: None, electronegatividad: 0.82, numero_atomico: 37, masa: 85.468, grupo: 1, periodo: 5, familia: "metal alcalino", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "Sr", nombre: "estroncio", tipo: Tipo::Metal, valencias: &[2], raiz: "estronc", raiz_tradicional: None, electronegatividad: 0.95, numero_atomico: 38, masa: 87.62, grupo: 2, periodo: 5, familia: "metal alcalinotérreo", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "Y", nombre: "itrio", tipo: Tipo::Metal, valencias: &[3], raiz: "itr", raiz_tradicional: None, electronegatividad: 1.22, numero_atomico: 39, masa: 88.906, grupo: 3, periodo: 5, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Zr", nombre: "circonio", tipo: Tipo::Metal, valencias: &[4], raiz: "circon", raiz_tradicional: None, electronegatividad: 1.33, numero_atomico: 40, masa: 91.224, grupo: 4, periodo: 5, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Nb", nombre: "niobio", tipo: Tipo::Metal, valencias: &[3, 5], raiz: "niob", raiz_tradicional: None, electronegatividad: 1.60, numero_atomico: 41, masa: 92.906, grupo: 5, periodo: 5, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Mo", nombre: "molibdeno", tipo: Tipo::Metal, valencias: &[2, 3, 4, 5, 6], raiz: "molibden", raiz_tradicional: None, electronegatividad: 2.16, numero_atomico: 42, masa: 95.95, grupo: 6, periodo: 5, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Tc", nombre: "tecnecio", tipo: Tipo::Metal, valencias: &[4, 7], raiz: "tecnec", raiz_tradicional: None, electronegatividad: 1.90, numero_atomico: 43, masa: 98.0, grupo: 7, periodo: 5, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Ru", nombre: "rutenio", tipo: Tipo::Metal, valencias: &[2, 3, 4, 6, 8], raiz: "ruten", raiz_tradicional: None, electronegatividad: 2.20, numero_atomico: 44, masa: 101.07, grupo: 8, periodo: 5, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Rh", nombre: "rodio", tipo: Tipo::Metal, valencias: &[2, 3, 4], raiz: "rod", raiz_tradicional: None, electronegatividad: 2.28, numero_atomico: 45, masa: 102.91, grupo: 9, periodo: 5, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Pd", nombre: "paladio", tipo: Tipo::Metal, valencias: &[2, 4], raiz: "palad", raiz_tradicional: None, electronegatividad: 2.20, numero_atomico: 46, masa: 106.42, grupo: 10, periodo: 5, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Ag", nombre: "plata", tipo: Tipo::Metal, valencias: &[1], raiz: "plat", raiz_tradicional: Some("argent"), electronegatividad: 1.93, numero_atomico: 47, masa: 107.87, grupo: 11, periodo: 5, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Cd", nombre: "cadmio", tipo: Tipo::Metal, valencias: &[2], raiz: "cadm", raiz_tradicional: None, electronegatividad: 1.69, numero_atomico: 48, masa: 112.41, grupo: 12, periodo: 5, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "In", nombre: "indio", tipo: Tipo::Metal, valencias: &[1, 3], raiz: "ind", raiz_tradicional: None, electronegatividad: 1.78, numero_atomico: 49, masa: 114.82, grupo: 13, periodo: 5, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Sn", nombre: "estaño", tipo: Tipo::Metal, valencias: &[2, 4], raiz: "estañ", raiz_tradicional: Some("estann"), electronegatividad: 1.96, numero_atomico: 50, masa: 118.71, grupo: 14, periodo: 5, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Sb", nombre: "antimonio", tipo: Tipo::NoMetal, valencias: &[3, 5], raiz: "antimon", raiz_tradicional: None, electronegatividad: 2.05, numero_atomico: 51, masa: 121.76, grupo: 15, periodo: 5, familia: "metaloide", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Te", nombre: "telurio", tipo: Tipo::NoMetal, valencias: &[2, 4, 6], raiz: "telur", raiz_tradicional: None, electronegatividad: 2.10, numero_atomico: 52, masa: 127.60, grupo: 16, periodo: 5, familia: "metaloide", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "I", nombre: "yodo", tipo: Tipo::NoMetal, valencias: &[1, 3, 5, 7], raiz: "yod", raiz_tradicional: None, electronegatividad: 2.66, numero_atomico: 53, masa: 126.90, grupo: 17, periodo: 5, familia: "halógeno", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Xe", nombre: "xenón", tipo: Tipo::NoMetal, valencias: &[2, 4, 6, 8], raiz: "xen", raiz_tradicional: None, electronegatividad: 2.60, numero_atomico: 54, masa: 131.29, grupo: 18, periodo: 5, familia: "gas noble", bloque: "p", estado: "gas" },
    Elemento { simbolo: "Cs", nombre: "cesio", tipo: Tipo::Metal, valencias: &[1], raiz: "ces", raiz_tradicional: None, electronegatividad: 0.79, numero_atomico: 55, masa: 132.91, grupo: 1, periodo: 6, familia: "metal alcalino", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "Ba", nombre: "bario", tipo: Tipo::Metal, valencias: &[2], raiz: "bar", raiz_tradicional: None, electronegatividad: 0.89, numero_atomico: 56, masa: 137.33, grupo: 2, periodo: 6, familia: "metal alcalinotérreo", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "La", nombre: "lantano", tipo: Tipo::Metal, valencias: &[3], raiz: "lantan", raiz_tradicional: None, electronegatividad: 1.10, numero_atomico: 57, masa: 138.91, grupo: 3, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Ce", nombre: "cerio", tipo: Tipo::Metal, valencias: &[3, 4], raiz: "cer", raiz_tradicional: None, electronegatividad: 1.12, numero_atomico: 58, masa: 140.12, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Pr", nombre: "praseodimio", tipo: Tipo::Metal, valencias: &[3, 4], raiz: "praseodim", raiz_tradicional: None, electronegatividad: 1.13, numero_atomico: 59, masa: 140.91, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Nd", nombre: "neodimio", tipo: Tipo::Metal, valencias: &[3], raiz: "neodim", raiz_tradicional: None, electronegatividad: 1.14, numero_atomico: 60, masa: 144.24, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Pm", nombre: "prometio", tipo: Tipo::Metal, valencias: &[3], raiz: "promet", raiz_tradicional: None, electronegatividad: 1.13, numero_atomico: 61, masa: 145.0, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Sm", nombre: "samario", tipo: Tipo::Metal, valencias: &[2, 3], raiz: "samar", raiz_tradicional: None, electronegatividad: 1.17, numero_atomico: 62, masa: 150.36, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Eu", nombre: "europio", tipo: Tipo::Metal, valencias: &[2, 3], raiz: "europ", raiz_tradicional: None, electronegatividad: 1.20, numero_atomico: 63, masa: 151.96, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Gd", nombre: "gadolinio", tipo: Tipo::Metal, valencias: &[3], raiz: "gadolin", raiz_tradicional: None, electronegatividad: 1.20, numero_atomico: 64, masa: 157.25, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Tb", nombre: "terbio", tipo: Tipo::Metal, valencias: &[3, 4], raiz: "terb", raiz_tradicional: None, electronegatividad: 1.20, numero_atomico: 65, masa: 158.93, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Dy", nombre: "disprosio", tipo: Tipo::Metal, valencias: &[3], raiz: "dispros", raiz_tradicional: None, electronegatividad: 1.22, numero_atomico: 66, masa: 162.50, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Ho", nombre: "holmio", tipo: Tipo::Metal, valencias: &[3], raiz: "holm", raiz_tradicional: None, electronegatividad: 1.23, numero_atomico: 67, masa: 164.93, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Er", nombre: "erbio", tipo: Tipo::Metal, valencias: &[3], raiz: "erb", raiz_tradicional: None, electronegatividad: 1.24, numero_atomico: 68, masa: 167.26, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Tm", nombre: "tulio", tipo: Tipo::Metal, valencias: &[2, 3], raiz: "tul", raiz_tradicional: None, electronegatividad: 1.25, numero_atomico: 69, masa: 168.93, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Yb", nombre: "iterbio", tipo: Tipo::Metal, valencias: &[2, 3], raiz: "iterb", raiz_tradicional: None, electronegatividad: 1.10, numero_atomico: 70, masa: 173.05, grupo: 0, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Lu", nombre: "lutecio", tipo: Tipo::Metal, valencias: &[3], raiz: "lutec", raiz_tradicional: None, electronegatividad: 1.27, numero_atomico: 71, masa: 174.97, grupo: 3, periodo: 6, familia: "lantánido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Hf", nombre: "hafnio", tipo: Tipo::Metal, valencias: &[4], raiz: "hafn", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 72, masa: 178.49, grupo: 4, periodo: 6, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Ta", nombre: "tántalo", tipo: Tipo::Metal, valencias: &[5], raiz: "tantal", raiz_tradicional: None, electronegatividad: 1.50, numero_atomico: 73, masa: 180.95, grupo: 5, periodo: 6, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "W", nombre: "wolframio", tipo: Tipo::Metal, valencias: &[4, 5, 6], raiz: "wolfram", raiz_tradicional: None, electronegatividad: 2.36, numero_atomico: 74, masa: 183.84, grupo: 6, periodo: 6, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Re", nombre: "renio", tipo: Tipo::Metal, valencias: &[4, 6, 7], raiz: "ren", raiz_tradicional: None, electronegatividad: 1.90, numero_atomico: 75, masa: 186.21, grupo: 7, periodo: 6, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Os", nombre: "osmio", tipo: Tipo::Metal, valencias: &[4, 6, 8], raiz: "osm", raiz_tradicional: None, electronegatividad: 2.20, numero_atomico: 76, masa: 190.23, grupo: 8, periodo: 6, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Ir", nombre: "iridio", tipo: Tipo::Metal, valencias: &[3, 4], raiz: "irid", raiz_tradicional: None, electronegatividad: 2.20, numero_atomico: 77, masa: 192.22, grupo: 9, periodo: 6, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Pt", nombre: "platino", tipo: Tipo::Metal, valencias: &[2, 4], raiz: "platin", raiz_tradicional: None, electronegatividad: 2.28, numero_atomico: 78, masa: 195.08, grupo: 10, periodo: 6, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Au", nombre: "oro", tipo: Tipo::Metal, valencias: &[1, 3], raiz: "or", raiz_tradicional: Some("aur"), electronegatividad: 2.54, numero_atomico: 79, masa: 196.97, grupo: 11, periodo: 6, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Hg", nombre: "mercurio", tipo: Tipo::Metal, valencias: &[1, 2], raiz: "mercur", raiz_tradicional: Some("mercur"), electronegatividad: 2.00, numero_atomico: 80, masa: 200.59, grupo: 12, periodo: 6, familia: "metal de transición", bloque: "d", estado: "líquido" },
    Elemento { simbolo: "Tl", nombre: "talio", tipo: Tipo::Metal, valencias: &[1, 3], raiz: "tal", raiz_tradicional: None, electronegatividad: 1.62, numero_atomico: 81, masa: 204.38, grupo: 13, periodo: 6, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Pb", nombre: "plomo", tipo: Tipo::Metal, valencias: &[2, 4], raiz: "plom", raiz_tradicional: Some("plumb"), electronegatividad: 2.33, numero_atomico: 82, masa: 207.2, grupo: 14, periodo: 6, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Bi", nombre: "bismuto", tipo: Tipo::Metal, valencias: &[3, 5], raiz: "bismut", raiz_tradicional: None, electronegatividad: 2.02, numero_atomico: 83, masa: 208.98, grupo: 15, periodo: 6, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Po", nombre: "polonio", tipo: Tipo::Metal, valencias: &[2, 4], raiz: "polon", raiz_tradicional: None, electronegatividad: 2.00, numero_atomico: 84, masa: 209.0, grupo: 16, periodo: 6, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "At", nombre: "astato", tipo: Tipo::NoMetal, valencias: &[1, 3, 5, 7], raiz: "astat", raiz_tradicional: None, electronegatividad: 2.20, numero_atomico: 85, masa: 210.0, grupo: 17, periodo: 6, familia: "halógeno", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Rn", nombre: "radón", tipo: Tipo::NoMetal, valencias: &[], raiz: "rad", raiz_tradicional: None, electronegatividad: 3.00, numero_atomico: 86, masa: 222.0, grupo: 18, periodo: 6, familia: "gas noble", bloque: "p", estado: "gas" },
    Elemento { simbolo: "Fr", nombre: "francio", tipo: Tipo::Metal, valencias: &[1], raiz: "franc", raiz_tradicional: None, electronegatividad: 0.70, numero_atomico: 87, masa: 223.0, grupo: 1, periodo: 7, familia: "metal alcalino", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "Ra", nombre: "radio", tipo: Tipo::Metal, valencias: &[2], raiz: "rad", raiz_tradicional: None, electronegatividad: 0.90, numero_atomico: 88, masa: 226.0, grupo: 2, periodo: 7, familia: "metal alcalinotérreo", bloque: "s", estado: "sólido" },
    Elemento { simbolo: "Ac", nombre: "actinio", tipo: Tipo::Metal, valencias: &[3], raiz: "actin", raiz_tradicional: None, electronegatividad: 1.10, numero_atomico: 89, masa: 227.0, grupo: 3, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Th", nombre: "torio", tipo: Tipo::Metal, valencias: &[4], raiz: "tor", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 90, masa: 232.04, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Pa", nombre: "protactinio", tipo: Tipo::Metal, valencias: &[4, 5], raiz: "protactin", raiz_tradicional: None, electronegatividad: 1.50, numero_atomico: 91, masa: 231.04, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "U", nombre: "uranio", tipo: Tipo::Metal, valencias: &[3, 4, 5, 6], raiz: "uran", raiz_tradicional: None, electronegatividad: 1.38, numero_atomico: 92, masa: 238.03, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Np", nombre: "neptunio", tipo: Tipo::Metal, valencias: &[3, 4, 5, 6], raiz: "neptun", raiz_tradicional: None, electronegatividad: 1.36, numero_atomico: 93, masa: 237.0, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Pu", nombre: "plutonio", tipo: Tipo::Metal, valencias: &[3, 4, 5, 6], raiz: "pluton", raiz_tradicional: None, electronegatividad: 1.28, numero_atomico: 94, masa: 244.0, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Am", nombre: "americio", tipo: Tipo::Metal, valencias: &[3, 4, 5, 6], raiz: "americ", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 95, masa: 243.0, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Cm", nombre: "curio", tipo: Tipo::Metal, valencias: &[3, 4], raiz: "cur", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 96, masa: 247.0, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Bk", nombre: "berkelio", tipo: Tipo::Metal, valencias: &[3, 4], raiz: "berkel", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 97, masa: 247.0, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Cf", nombre: "californio", tipo: Tipo::Metal, valencias: &[3, 4], raiz: "californ", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 98, masa: 251.0, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Es", nombre: "einstenio", tipo: Tipo::Metal, valencias: &[3], raiz: "einstein", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 99, masa: 252.0, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Fm", nombre: "fermio", tipo: Tipo::Metal, valencias: &[3], raiz: "ferm", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 100, masa: 257.0, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Md", nombre: "mendelevio", tipo: Tipo::Metal, valencias: &[2, 3], raiz: "mendelev", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 101, masa: 258.0, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "No", nombre: "nobelio", tipo: Tipo::Metal, valencias: &[2, 3], raiz: "nobel", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 102, masa: 259.0, grupo: 0, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Lr", nombre: "lawrencio", tipo: Tipo::Metal, valencias: &[3], raiz: "lawrenc", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 103, masa: 266.0, grupo: 3, periodo: 7, familia: "actínido", bloque: "f", estado: "sólido" },
    Elemento { simbolo: "Rf", nombre: "rutherfordio", tipo: Tipo::Metal, valencias: &[4], raiz: "rutherford", raiz_tradicional: None, electronegatividad: 1.30, numero_atomico: 104, masa: 267.0, grupo: 4, periodo: 7, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Db", nombre: "dubnio", tipo: Tipo::Metal, valencias: &[5], raiz: "dubn", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 105, masa: 268.0, grupo: 5, periodo: 7, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Sg", nombre: "seaborgio", tipo: Tipo::Metal, valencias: &[6], raiz: "seaborg", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 106, masa: 269.0, grupo: 6, periodo: 7, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Bh", nombre: "bohrio", tipo: Tipo::Metal, valencias: &[7], raiz: "bohr", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 107, masa: 270.0, grupo: 7, periodo: 7, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Hs", nombre: "hasio", tipo: Tipo::Metal, valencias: &[8], raiz: "has", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 108, masa: 277.0, grupo: 8, periodo: 7, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Mt", nombre: "meitnerio", tipo: Tipo::Metal, valencias: &[3], raiz: "meitner", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 109, masa: 278.0, grupo: 9, periodo: 7, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Ds", nombre: "darmstadtio", tipo: Tipo::Metal, valencias: &[2], raiz: "darmstadt", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 110, masa: 281.0, grupo: 10, periodo: 7, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Rg", nombre: "roentgenio", tipo: Tipo::Metal, valencias: &[1, 3], raiz: "roentgen", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 111, masa: 282.0, grupo: 11, periodo: 7, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Cn", nombre: "copernicio", tipo: Tipo::Metal, valencias: &[2], raiz: "copernic", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 112, masa: 285.0, grupo: 12, periodo: 7, familia: "metal de transición", bloque: "d", estado: "sólido" },
    Elemento { simbolo: "Nh", nombre: "nihonio", tipo: Tipo::Metal, valencias: &[1, 3], raiz: "nihon", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 113, masa: 286.0, grupo: 13, periodo: 7, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Fl", nombre: "flerovio", tipo: Tipo::Metal, valencias: &[2, 4], raiz: "flerov", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 114, masa: 289.0, grupo: 14, periodo: 7, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Mc", nombre: "moscovio", tipo: Tipo::Metal, valencias: &[1, 3], raiz: "moscov", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 115, masa: 290.0, grupo: 15, periodo: 7, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Lv", nombre: "livermorio", tipo: Tipo::Metal, valencias: &[2, 4], raiz: "livermor", raiz_tradicional: None, electronegatividad: 1.40, numero_atomico: 116, masa: 293.0, grupo: 16, periodo: 7, familia: "metal post-transición", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Ts", nombre: "teneso", tipo: Tipo::NoMetal, valencias: &[1, 3, 5, 7], raiz: "tenes", raiz_tradicional: None, electronegatividad: 2.20, numero_atomico: 117, masa: 294.0, grupo: 17, periodo: 7, familia: "halógeno", bloque: "p", estado: "sólido" },
    Elemento { simbolo: "Og", nombre: "oganesón", tipo: Tipo::NoMetal, valencias: &[], raiz: "oganes", raiz_tradicional: None, electronegatividad: 3.00, numero_atomico: 118, masa: 294.0, grupo: 18, periodo: 7, familia: "gas noble", bloque: "p", estado: "gas" },
];

/// Normaliza un símbolo: "fe", "FE", "Fe" -> "Fe".
pub fn normalizar_simbolo(s: &str) -> String {
    let t = s.trim();
    let mut chars = t.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out = String::new();
            out.push(first.to_ascii_uppercase());
            for c in chars {
                out.push(c.to_ascii_lowercase());
            }
            out
        }
    }
}

pub fn buscar(simbolo: &str) -> Option<&'static Elemento> {
    let n = normalizar_simbolo(simbolo);
    ELEMENTOS.iter().find(|e| e.simbolo == n)
}

/// Busca por número atómico.
#[allow(dead_code)]
pub fn buscar_por_z(z: u8) -> Option<&'static Elemento> {
    ELEMENTOS.iter().find(|e| e.numero_atomico == z)
}

/// Texto del grupo: 0 = bloque f, sin grupo numerado.
pub fn texto_grupo(grupo: u8) -> String {
    if grupo == 0 {
        "— (bloque f)".to_string()
    } else {
        grupo.to_string()
    }
}

/// Tabla de oxoácidos conocidos: (central, valencia) -> (H, O, prefijo, sufijo_ácido, sufijo_sal)
/// Ej.: Cl con valencia 5 -> HClO3, ácido clórico, sal clorato.
/// El nº de H del ácido es la carga del anión que forma la oxisal.
#[allow(dead_code)]
pub struct Oxoacido {
    pub h: i32,
    pub o: i32,
    pub prefijo: &'static str, // "", "hipo-" o "per-"
    pub sufijo_acido: &'static str, // "oso" o "ico"
    pub sufijo_sal: &'static str,   // "ito" o "ato"
    /// Nombre completo del ácido sin "ácido " (ya acentuado): "sulfúrico", "hipocloroso".
    pub acido: &'static str,
    /// Nombre completo del anión (ya acentuado): "sulfato", "hipoclorito".
    pub anion: &'static str,
}

pub fn oxoacido(simbolo: &str, valencia: i32) -> Option<Oxoacido> {
    match (simbolo, valencia) {
        ("Cl", 1) => Some(Oxoacido { h: 1, o: 1, prefijo: "hipo-", sufijo_acido: "oso", sufijo_sal: "ito", acido: "hipocloroso", anion: "hipoclorito" }),
        ("Br", 1) => Some(Oxoacido { h: 1, o: 1, prefijo: "hipo-", sufijo_acido: "oso", sufijo_sal: "ito", acido: "hipobromoso", anion: "hipobromito" }),
        ("I", 1) => Some(Oxoacido { h: 1, o: 1, prefijo: "hipo-", sufijo_acido: "oso", sufijo_sal: "ito", acido: "hipoyodoso", anion: "hipoyodito" }),
        ("Cl", 3) => Some(Oxoacido { h: 1, o: 2, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "cloroso", anion: "clorito" }),
        ("Br", 3) => Some(Oxoacido { h: 1, o: 2, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "bromoso", anion: "bromito" }),
        ("I", 3) => Some(Oxoacido { h: 1, o: 2, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "yodoso", anion: "yodito" }),
        ("Cl", 5) => Some(Oxoacido { h: 1, o: 3, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "clórico", anion: "clorato" }),
        ("Br", 5) => Some(Oxoacido { h: 1, o: 3, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "brómico", anion: "bromato" }),
        ("I", 5) => Some(Oxoacido { h: 1, o: 3, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "yódico", anion: "yodato" }),
        ("Cl", 7) => Some(Oxoacido { h: 1, o: 4, prefijo: "per-", sufijo_acido: "ico", sufijo_sal: "ato", acido: "perclórico", anion: "perclorato" }),
        ("Br", 7) => Some(Oxoacido { h: 1, o: 4, prefijo: "per-", sufijo_acido: "ico", sufijo_sal: "ato", acido: "perbrómico", anion: "perbromato" }),
        ("I", 7) => Some(Oxoacido { h: 1, o: 4, prefijo: "per-", sufijo_acido: "ico", sufijo_sal: "ato", acido: "peryódico", anion: "peryodato" }),
        ("S", 4) => Some(Oxoacido { h: 2, o: 3, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "sulfuroso", anion: "sulfito" }),
        ("Se", 4) => Some(Oxoacido { h: 2, o: 3, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "selenioso", anion: "selenito" }),
        ("S", 6) => Some(Oxoacido { h: 2, o: 4, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "sulfúrico", anion: "sulfato" }),
        ("Se", 6) => Some(Oxoacido { h: 2, o: 4, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "selénico", anion: "selenato" }),
        ("N", 1) => Some(Oxoacido { h: 1, o: 1, prefijo: "hipo-", sufijo_acido: "oso", sufijo_sal: "ito", acido: "hiponitroso", anion: "hiponitrito" }),
        ("N", 3) => Some(Oxoacido { h: 1, o: 2, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "nitroso", anion: "nitrito" }),
        ("N", 5) => Some(Oxoacido { h: 1, o: 3, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "nítrico", anion: "nitrato" }),
        ("P", 3) => Some(Oxoacido { h: 3, o: 3, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "fosforoso", anion: "fosfito" }),
        ("P", 5) => Some(Oxoacido { h: 3, o: 4, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "fosfórico", anion: "fosfato" }),
        ("As", 3) => Some(Oxoacido { h: 3, o: 3, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "arsenioso", anion: "arsenito" }),
        ("As", 5) => Some(Oxoacido { h: 3, o: 4, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "arsénico", anion: "arseniato" }),
        ("Sb", 3) => Some(Oxoacido { h: 3, o: 3, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "antimonioso", anion: "antimonito" }),
        ("Sb", 5) => Some(Oxoacido { h: 3, o: 4, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "antimónico", anion: "antimoniato" }),
        ("Te", 4) => Some(Oxoacido { h: 2, o: 3, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "teluroso", anion: "telurito" }),
        ("Te", 6) => Some(Oxoacido { h: 2, o: 4, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "telúrico", anion: "telurato" }),
        ("C", 4) => Some(Oxoacido { h: 2, o: 3, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "carbónico", anion: "carbonato" }),
        ("Si", 4) => Some(Oxoacido { h: 2, o: 3, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "silícico", anion: "silicato" }),
        ("B", 3) => Some(Oxoacido { h: 3, o: 3, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "bórico", anion: "borato" }),
        ("Mn", 4) => Some(Oxoacido { h: 2, o: 3, prefijo: "", sufijo_acido: "oso", sufijo_sal: "ito", acido: "manganoso", anion: "manganito" }),
        ("Mn", 6) => Some(Oxoacido { h: 2, o: 4, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "mangánico", anion: "manganato" }),
        ("Mn", 7) => Some(Oxoacido { h: 1, o: 4, prefijo: "per-", sufijo_acido: "ico", sufijo_sal: "ato", acido: "permangánico", anion: "permanganato" }),
        ("Cr", 6) => Some(Oxoacido { h: 2, o: 4, prefijo: "", sufijo_acido: "ico", sufijo_sal: "ato", acido: "crómico", anion: "cromato" }),
        _ => None,
    }
}

pub fn romano(n: i32) -> &'static str {
    match n {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        5 => "V",
        6 => "VI",
        7 => "VII",
        8 => "VIII",
        _ => "?",
    }
}

pub fn prefijo(n: i32) -> &'static str {
    match n {
        1 => "mono",
        2 => "di",
        3 => "tri",
        4 => "tetra",
        5 => "penta",
        6 => "hexa",
        7 => "hepta",
        8 => "octa",
        _ => "",
    }
}

pub fn mcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a.abs()
}

pub fn mcm(a: i32, b: i32) -> i32 {
    if a == 0 || b == 0 {
        0
    } else {
        (a / mcd(a, b) * b).abs()
    }
}

/// Escribe un subíndice: 1 no se escribe, el resto sí.
pub fn sub(n: i32) -> String {
    if n == 1 {
        String::new()
    } else {
        n.to_string()
    }
}

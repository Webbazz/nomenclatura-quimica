# Nomenclatura química — App en Rust

Pon **2, 3 o 4 elementos de la tabla periódica con su valencia** y la app te devuelve:

- la **fórmula** (con los subíndices equilibrados por mcm),
- el nombre en **tradicional, Stock y sistemática**,
- y una **explicación paso a paso de por qué se llama así**.

Hecho en Rust, sin dependencias externas. Solo usa la biblioteca estándar.

**Tabla completa: los 118 elementos** (del H al Og, en orden atómico).
Los gases nobles (He, Ne, Ar, Kr, Rn, Og) están incluidos pero la app avisa
que en condiciones normales no forman compuestos. Las valencias habituales
de cada elemento están en `src/elementos.rs`; si pones otra, la app avisa
pero sigue.

## Qué cubre

| Nº elementos | Tipo | Ejemplo de entrada | Resultado |
|---|---|---|---|
| 2 | Óxido metálico | `Fe 3 O 2` | Fe₂O₃ — óxido férrico / óxido de hierro(III) / trióxido de dihierro |
| 2 | Óxido no metálico | `C 4 O 2` | CO₂ — dióxido de carbono |
| 2 | Sal binaria | `Na 1 Cl 1` | NaCl — cloruro de sodio (sal común) |
| 2 | Hidruro volátil | `H 1 Cl 1` | HCl — cloruro de hidrógeno / ácido clorhídrico en agua |
| 2 | Agua | `H 1 O 2` | H₂O — agua / óxido de dihidrógeno |
| 3 | Hidróxido | `Ca 2 O 2 H 1` | Ca(OH)₂ — hidróxido de calcio |
| 3 | Oxoácido | `H 1 S 6 O 2` | H₂SO₄ — ácido sulfúrico |
| 3 | Oxoácido | `H 1 Cl 1 O 2` | HClO — ácido hipocloroso |
| 3 | Oxisal | `Na 1 N 5 O 2` | NaNO₃ — nitrato de sodio |
| 3 | Oxisal | `Ca 2 P 5 O 2` | Ca₃(PO₄)₂ — fosfato de calcio |
| 3 | Oxisal | `K 1 Cl 7 O 2` | KClO₄ — perclorato de potasio |

## Cómo se usa

### 1. Instalar Rust (solo la primera vez)

En Linux / Mac:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Y luego cierra y vuelve a abrir la terminal (o ejecuta `. "$HOME/.cargo/env"`).

### 2. Compilar y probar

```bash
cd nomenclatura-quimica
cargo test        # 30 pruebas: óxidos, sales, hidróxidos, oxoácidos, oxisales, sales ácidas, tabla de 118 y fichas
cargo run -- ejemplos
```

### 3. Usarla

**Modo interactivo** (te va preguntando):

```bash
cargo run
```

```
¿Cuántos elementos? (2, 3 o 4, o 'salir'): 2
Elemento 1 — símbolo y valencia (ej.: Fe 3): Fe 3
Elemento 2 — símbolo y valencia (ej.: Fe 3): O 2
```

**Modo rápido** (todo en una línea, símbolo + valencia por elemento):

```bash
cargo run -- Fe 3 O 2
cargo run -- Na 1 Cl 1
cargo run -- H 1 S 6 O 2
cargo run -- Ca 2 P 5 O 2
cargo run -- Ca 2 O 2 H 1
```

**Ver la lista de elementos:**

```bash
cargo run -- elementos
```

**Ficha completa de un elemento** (masa, número atómico, grupo, periodo, familia, bloque, estado, electronegatividad y valencias):

```bash
cargo run -- ficha Fe
cargo run -- ficha Cl
cargo run -- ficha U
```

Ejemplo — `cargo run -- ficha Fe`:

```
Ficha: Fe — hierro
Número atómico (Z): 26
Masa atómica:        55.845 u
Grupo:               8
Periodo:             4
Familia:             metal de transición
Bloque:              d
Tipo:                metal
Estado a 25 °C:      sólido
Electronegatividad:  1.83
Valencias habituales: 2, 3
```

En modo interactivo también puedes escribir `ficha Fe`.
Los lantánidos y actínidos interiores no tienen grupo numerado:
aparecen como “— (bloque f)”.

## Funciones químicas que cubre

Verlas todas con `cargo run -- funciones` (también en modo interactivo escribiendo `funciones`):

| Función | Patrón | Ejemplo |
|---|---|---|
| Óxido metálico | Metal + O | Fe2O3 |
| Óxido no metálico | No metal + O | CO2 |
| Hidruro metálico | Metal + H | NaH |
| Hidruro no metálico | H + No metal (gas) | HCl |
| Ácido hidrácido | H + No metal (en agua) | HCl → ácido clorhídrico |
| Ácido oxoácido | H + No metal + O | H2SO4 |
| Hidróxido | Metal + O + H | Ca(OH)2 |
| Sal binaria metálica | Metal + No metal | NaCl |
| Sal binaria no metálica | No metal + No metal | PCl3 |
| Oxisal | Metal + No metal + O | NaNO3 |
| Sal ácida | Metal + H + No metal (+ O) | NaHCO3, KHSO4, NaHS |

Dos precisiones:
- **Hidróxido** se escribe con hache: hidr-óxido, no "hodrixido".
- **Sal binaria no metálica** no es una sal iónica, es un haluro no metálico
  (PCl3, tricloruro de fósforo), pero se nombra igual con -uro.
- **Sal ácida:** viene de un ácido poliprótico al que no se le sustituyen
  todos los H. Ej.: `Na 1 H 1 C 4 O 2` → NaHCO3, hidrogenocarbonato
  de sodio (bicarbonato); `K 1 H 1 S 6 O 2` → KHSO4, hidrogenosulfato
  de potasio; `Ca 2 H 1 C 4 O 2` → Ca(HCO3)2. Ahora la app acepta
  2, 3 o 4 elementos.

## ¿Por qué se llama así? — las reglas que usa la app

- **El negativo toma -uro:** Cl → cloruro, S → sulfuro, O → óxido, H → hidruro.
- **Metal con 2 valencias:** la menor es **-oso** y la mayor **-ico**.
  Fe 2 → ferroso, Fe 3 → férrico. Cu 1 → cuproso, Cu 2 → cúprico.
- **Stock:** se escribe el número romano de la valencia: óxido de hierro(III).
- **Sistemática:** se cuentan los átomos: mono-, di-, tri-, tetra-…
  Fe₂O₃ → trióxido de dihierro.
- **Oxoácido:** la valencia del átomo central decide el sufijo.
  Cl 1 → hipocloroso, Cl 3 → cloroso, Cl 5 → clórico, Cl 7 → perclórico.
  S 4 → sulfuroso, S 6 → sulfúrico. N 3 → nitroso, N 5 → nítrico.
- **Oxisal:** el sufijo del ácido se transforma: **-oso → -ito, -ico → -ato**.
  Ácido sulfúrico → sulfato, ácido nítrico → nitrato.
  Por eso no se dice “sulfúrico de sodio”, se dice “sulfato de sodio”.
- **Fórmula:** los subíndices salen del mínimo común múltiplo de las valencias,
  para que la carga positiva y la negativa se neutralicen.
  Ej.: Ca²⁺ y PO₄³⁻ → mcm(2,3)=6 → Ca₃(PO₄)₂.

## App para Android e iOS (Flutter)

En `mobile/` está la misma app en Flutter, un solo código para Android
e iOS (`com.roman.nomenclaturaquimica`): los 118 elementos con su ficha,
las 11 funciones químicas, las sales ácidas y la explicación paso a paso.
La tabla de elementos en Dart se genera desde `src/elementos.rs` con
`mobile/tools/generar_elementos.py`, así que no hay dos tablas a mano.
Instrucciones, verificación y límites (la interfaz aún no se compiló con
Flutter en esta VM; la lógica Dart pasó 27/27 pruebas según
`mobile/README.md`): ver `mobile/README.md`.

## Archivos

- `Cargo.toml` — proyecto Rust, sin dependencias.
- `src/main.rs` — modo interactivo, modo rápido por argumentos y ejemplos.
- `src/elementos.rs` — tabla periódica completa, 118 elementos (símbolo, nombre, valencias, electronegatividad) y tabla de oxoácidos.
- `src/nomenclatura.rs` — la lógica de nombres y explicaciones, con 30 pruebas.
- `mobile/` — app Flutter para Android e iOS, con el mismo motor portado a Dart.

## Límites (a propósito, para secundaria)

- Solo 2, 3 o 4 elementos (4 solo para sales ácidas).
- Oxoácidos y oxisales cubiertos: Cl, Br, I (1/3/5/7), S y Se (4/6), N (3/5), P/As/Sb (3/5), Te (4/6), C y Si (4), B (3), Mn (4/6/7), Cr (6).
- Los 118 elementos están disponibles para óxidos, sales binarias e hidróxidos; para oxoácidos solo los de la lista anterior tienen ácido conocido.
- Si pones una valencia poco habitual, la app avisa pero sigue con la que pediste.
- No cubre peróxidos ni compuestos con más de 4 elementos distintos.

## Probar sin instalar nada

Hay una demo pública con la misma lógica, sin instalar nada:
https://muse.ai/s/nomenclatura-quimica-qxr6xexko1gxax0xc/oSsAlnoWC26dchWYV5v0o7SklrC5R7Kx7rouN4Fo5gs

Elige los elementos y sus valencias y te da el nombre y la explicación al instante.
El código que se compila y se prueba es este repositorio: el proyecto Rust
de arriba y la app Flutter de `mobile/`.

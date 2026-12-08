#!/usr/bin/env python3
"""Genera lib/elementos.dart a partir de ../src/elementos.rs.

Lee la tabla ELEMENTOS y la tabla de oxoácidos del Rust y las vuelca
a Dart, sin copiarlas a mano. Uso:

    python3 tools/generar_elementos.py

Verifica: 118 elementos únicos, Z 1..118 en orden, y que cada
entrada de oxoácido tenga su central y valencia en la tabla.
"""
import re
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
RS = RAIZ / "src" / "elementos.rs"
# El Rust vive un nivel arriba de mobile/
if not RS.exists():
    RS = RAIZ.parent / "src" / "elementos.rs"
OUT = RAIZ / "lib" / "elementos.dart"

texto = RS.read_text(encoding="utf-8")

PAT_ELEM = re.compile(
    r'Elemento \{ simbolo: "([^"]+)", nombre: "([^"]+)", tipo: Tipo::(Metal|NoMetal), '
    r'valencias: &\[([0-9, ]*)\], raiz: "([^"]+)", raiz_tradicional: (None|Some\("([^"]+)"\)), '
    r'electronegatividad: ([0-9.]+), numero_atomico: (\d+), masa: ([0-9.]+), grupo: (\d+), '
    r'periodo: (\d+), familia: "([^"]+)", bloque: "([^"]+)", estado: "([^"]+)" \}'
)
PAT_OXO = re.compile(
    r'\("([A-Z][a-z]?)", (\d+)\) => Some\(Oxoacido \{ h: (\d+), o: (\d+), prefijo: "([^"]*)", '
    r'sufijo_acido: "([^"]+)", sufijo_sal: "([^"]+)", acido: "([^"]+)", anion: "([^"]+)" \}\)'
)

elementos = []
for m in PAT_ELEM.finditer(texto):
    simbolo, nombre, tipo, vals, raiz, rt, rt_val, en, z, masa, grupo, periodo, familia, bloque, estado = m.groups()
    valencias = [int(v) for v in vals.split(",") if v.strip()]
    elementos.append({
        "simbolo": simbolo, "nombre": nombre, "metal": tipo == "Metal",
        "valencias": valencias, "raiz": raiz,
        "raiz_tradicional": rt_val if rt == "None" else rt_val,
        "en": float(en), "z": int(z), "masa": float(masa),
        "grupo": int(grupo), "periodo": int(periodo),
        "familia": familia, "bloque": bloque, "estado": estado,
    })

oxoacidos = []
for m in PAT_OXO.finditer(texto):
    simbolo, val, h, o, prefijo, suf_acido, suf_sal, acido, anion = m.groups()
    oxoacidos.append({
        "simbolo": simbolo, "valencia": int(val), "h": int(h), "o": int(o),
        "prefijo": prefijo, "sufijo_acido": suf_acido, "sufijo_sal": suf_sal,
        "acido": acido, "anion": anion,
    })

# --- Verificaciones -------------------------------------------------------
assert len(elementos) == 118, f"esperaba 118 elementos, hay {len(elementos)}"
assert len({e["simbolo"] for e in elementos}) == 118, "símbolos duplicados"
assert [e["z"] for e in elementos] == list(range(1, 119)), "Z no es 1..118 en orden"
assert elementos[0]["simbolo"] == "H" and elementos[-1]["simbolo"] == "Og"
for o in oxoacidos:
    assert any(e["simbolo"] == o["simbolo"] and o["valencia"] in e["valencias"]
               for e in elementos), f"oxoácido sin central válido: {o}"
assert len(oxoacidos) == 34, f"esperaba 34 oxoácidos, hay {len(oxoacidos)}"


def dart_str(s):
    return "'" + s.replace("'", "\\'") + "'"


def fmt_masa(m):
    # Masa como en Rust (f32): 1.008, 55.845, 98.0 -> 98.0 en Dart.
    s = repr(m)
    return s if "." in s else s + ".0"


lineas = []
lineas.append("// GENERATED — no editar a mano.")
lineas.append("// Generado por tools/generar_elementos.py desde ../src/elementos.rs")
lineas.append("// (118 elementos H-Og y la tabla de oxoácidos).")
lineas.append("")
lineas.append("/// Metal o no metal.")
lineas.append("enum Tipo { metal, noMetal }")
lineas.append("")
lineas.append("/// Un elemento de la tabla periódica, con su ficha completa.")
lineas.append("class Elemento {")
lineas.append("  const Elemento({")
lineas.append("    required this.simbolo,")
lineas.append("    required this.nombre,")
lineas.append("    required this.tipo,")
lineas.append("    required this.valencias,")
lineas.append("    required this.raiz,")
lineas.append("    this.raizTradicional,")
lineas.append("    required this.electronegatividad,")
lineas.append("    required this.numeroAtomico,")
lineas.append("    required this.masa,")
lineas.append("    required this.grupo,")
lineas.append("    required this.periodo,")
lineas.append("    required this.familia,")
lineas.append("    required this.bloque,")
lineas.append("    required this.estado,")
lineas.append("  });")
lineas.append("")
lineas.append("  final String simbolo;")
lineas.append("  final String nombre;")
lineas.append("  final Tipo tipo;")
lineas.append("  /// Valencias habituales (valor absoluto, sin signo).")
lineas.append("  final List<int> valencias;")
lineas.append("  /// Raíz para nombrar el anión / el ácido: clor-, sulfur-, nitr-...")
lineas.append("  final String raiz;")
lineas.append("  /// Raíz tradicional del metal cuando tiene 2 valencias (ferr-, cupr-...).")
lineas.append("  final String? raizTradicional;")
lineas.append("  /// Electronegatividad aproximada (Pauling).")
lineas.append("  final double electronegatividad;")
lineas.append("  /// Número atómico (Z).")
lineas.append("  final int numeroAtomico;")
lineas.append("  /// Masa atómica aproximada en u.")
lineas.append("  final double masa;")
lineas.append("  /// Grupo 1-18. 0 = bloque f, sin grupo numerado.")
lineas.append("  final int grupo;")
lineas.append("  /// Periodo 1-7.")
lineas.append("  final int periodo;")
lineas.append("  /// Familia: metal alcalino, halógeno, gas noble, lantánido, etc.")
lineas.append("  final String familia;")
lineas.append("  /// Bloque: s, p, d o f.")
lineas.append("  final String bloque;")
lineas.append("  /// Estado a 25 °C: sólido, líquido o gas.")
lineas.append("  final String estado;")
lineas.append("")
lineas.append("  bool get esMetal => tipo == Tipo.metal;")
lineas.append("  bool get esGasNoble => familia == 'gas noble';")
lineas.append("  String get textoGrupo => grupo == 0 ? '— (bloque f)' : '$grupo';")
lineas.append("}")
lineas.append("")
lineas.append("/// Tabla periódica completa, en orden atómico del 1 al 118.")
lineas.append("const List<Elemento> elementos = [")
for e in elementos:
    vals = ", ".join(str(v) for v in e["valencias"])
    rt = "null" if e["raiz_tradicional"] is None else dart_str(e["raiz_tradicional"])
    lineas.append(
        f"  Elemento(simbolo: {dart_str(e['simbolo'])}, nombre: {dart_str(e['nombre'])}, "
        f"tipo: Tipo.{'metal' if e['metal'] else 'noMetal'}, valencias: const [{vals}], "
        f"raiz: {dart_str(e['raiz'])}, raizTradicional: {rt}, "
        f"electronegatividad: {e['en']}, numeroAtomico: {e['z']}, masa: {fmt_masa(e['masa'])}, "
        f"grupo: {e['grupo']}, periodo: {e['periodo']}, familia: {dart_str(e['familia'])}, "
        f"bloque: {dart_str(e['bloque'])}, estado: {dart_str(e['estado'])}),"
    )
lineas.append("];")
lineas.append("")
lineas.append("/// Normaliza un símbolo: \"fe\", \"FE\", \"Fe\" -> \"Fe\".")
lineas.append("String normalizarSimbolo(String s) {")
lineas.append("  final t = s.trim();")
lineas.append("  if (t.isEmpty) return '';")
lineas.append("  return t[0].toUpperCase() + t.substring(1).toLowerCase();")
lineas.append("}")
lineas.append("")
lineas.append("/// Busca un elemento por su símbolo. Devuelve null si no existe.")
lineas.append("Elemento? buscar(String simbolo) {")
lineas.append("  final n = normalizarSimbolo(simbolo);")
lineas.append("  for (final e in elementos) {")
lineas.append("    if (e.simbolo == n) return e;")
lineas.append("  }")
lineas.append("  return null;")
lineas.append("}")
lineas.append("")
lineas.append("/// Busca un elemento por su número atómico.")
lineas.append("Elemento? buscarPorZ(int z) {")
lineas.append("  for (final e in elementos) {")
lineas.append("    if (e.numeroAtomico == z) return e;")
lineas.append("  }")
lineas.append("  return null;")
lineas.append("}")
lineas.append("")
lineas.append("/// Un oxoácido conocido: (central, valencia) -> H, O, prefijo y sufijos.")
lineas.append("class Oxoacido {")
lineas.append("  const Oxoacido({")
lineas.append("    required this.h,")
lineas.append("    required this.o,")
lineas.append("    required this.prefijo,")
lineas.append("    required this.sufijoAcido,")
lineas.append("    required this.sufijoSal,")
lineas.append("    required this.acido,")
lineas.append("    required this.anion,")
lineas.append("  });")
lineas.append("  final int h;")
lineas.append("  final int o;")
lineas.append("  final String prefijo; // '', 'hipo-' o 'per-'")
lineas.append("  final String sufijoAcido; // 'oso' o 'ico'")
lineas.append("  final String sufijoSal; // 'ito' o 'ato'")
lineas.append("  /// Nombre del ácido sin 'ácido ' (ya acentuado): 'sulfúrico'.")
lineas.append("  final String acido;")
lineas.append("  /// Nombre del anión (ya acentuado): 'sulfato'.")
lineas.append("  final String anion;")
lineas.append("}")
lineas.append("")
lineas.append("/// Tabla de oxoácidos: clave 'Símbolo|valencia'.")
lineas.append("const Map<String, Oxoacido> oxoacidos = {")
for o in oxoacidos:
    lineas.append(
        f"  {dart_str(o['simbolo'] + '|' + str(o['valencia']))}: Oxoacido(h: {o['h']}, o: {o['o']}, "
        f"prefijo: {dart_str(o['prefijo'])}, sufijoAcido: {dart_str(o['sufijo_acido'])}, "
        f"sufijoSal: {dart_str(o['sufijo_sal'])}, acido: {dart_str(o['acido'])}, anion: {dart_str(o['anion'])}),"
    )
lineas.append("};")
lineas.append("")
lineas.append("/// Devuelve el oxoácido del átomo central con esa valencia, o null.")
lineas.append("Oxoacido? oxoacido(String simbolo, int valencia) =>")
lineas.append("    oxoacidos['$simbolo|$valencia'];")
lineas.append("")
lineas.append("/// Número romano del 1 al 8.")
lineas.append("String romano(int n) => const {")
lineas.append("      1: 'I', 2: 'II', 3: 'III', 4: 'IV',")
lineas.append("      5: 'V', 6: 'VI', 7: 'VII', 8: 'VIII',")
lineas.append("    }[n] ?? '?';")
lineas.append("")
lineas.append("/// Prefijo de cantidad: mono-, di-, tri-, tetra-...")
lineas.append("String prefijo(int n) => const {")
lineas.append("      1: 'mono', 2: 'di', 3: 'tri', 4: 'tetra',")
lineas.append("      5: 'penta', 6: 'hexa', 7: 'hepta', 8: 'octa',")
lineas.append("    }[n] ?? '';")
lineas.append("")
lineas.append("int mcd(int a, int b) {")
lineas.append("  var x = a.abs();")
lineas.append("  var y = b.abs();")
lineas.append("  while (y != 0) {")
lineas.append("    final t = y;")
lineas.append("    y = x % y;")
lineas.append("    x = t;")
lineas.append("  }")
lineas.append("  return x;")
lineas.append("}")
lineas.append("")
lineas.append("int mcm(int a, int b) =>")
lineas.append("    a == 0 || b == 0 ? 0 : (a ~/ mcd(a, b) * b).abs();")
lineas.append("")
lineas.append("/// Escribe un subíndice: 1 no se escribe, el resto sí.")
lineas.append("String sub(int n) => n == 1 ? '' : '$n';")
lineas.append("")

OUT.write_text("\n".join(lineas), encoding="utf-8")
print(f"OK: {len(elementos)} elementos, {len(oxoacidos)} oxoácidos -> {OUT}")

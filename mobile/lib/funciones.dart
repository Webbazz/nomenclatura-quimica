/// Las 11 funciones químicas que usa la app para nombrar.
/// Port fiel de `lista_funciones()` de src/nomenclatura.rs.

/// Un ejemplo que se puede cargar con el botón "Probar".
class Ejemplo {
  const Ejemplo(this.simbolo, this.valencia);
  final String simbolo;
  final int valencia;
}

/// Una función química: cómo reconocerla, cómo se nombra y un ejemplo.
class FuncionQuimica {
  const FuncionQuimica({
    required this.nombre,
    required this.patron,
    required this.ejemploTexto,
    required this.regla,
    required this.ejemplo,
  });

  final String nombre;
  final String patron;
  final String ejemploTexto;
  final String regla;

  /// Elementos (símbolo, valencia) que cargan el ejemplo en la calculadora.
  final List<Ejemplo> ejemplo;
}

const List<FuncionQuimica> funciones = [
  FuncionQuimica(
    nombre: 'Óxido metálico',
    patron: 'Metal + O',
    ejemploTexto: 'Fe2O3',
    regla: 'óxido + metal: -oso (valencia menor) / -ico (mayor), o Stock con (II), (III)...',
    ejemplo: [Ejemplo('Fe', 3), Ejemplo('O', 2)],
  ),
  FuncionQuimica(
    nombre: 'Óxido no metálico',
    patron: 'No metal + O',
    ejemploTexto: 'CO2, SO3',
    regla: 'óxido de + no metal, con prefijos mono-, di-, tri-...',
    ejemplo: [Ejemplo('C', 4), Ejemplo('O', 2)],
  ),
  FuncionQuimica(
    nombre: 'Hidruro metálico',
    patron: 'Metal + H',
    ejemploTexto: 'NaH, CaH2',
    regla: 'hidruro de + metal; el H actúa como negativo',
    ejemplo: [Ejemplo('Ca', 2), Ejemplo('H', 1)],
  ),
  FuncionQuimica(
    nombre: 'Hidruro no metálico',
    patron: 'H + No metal (gas)',
    ejemploTexto: 'HCl, H2S, NH3',
    regla: 'cloruro / sulfuro de hidrógeno; NH3 es amoniaco',
    ejemplo: [Ejemplo('H', 1), Ejemplo('N', 3)],
  ),
  FuncionQuimica(
    nombre: 'Ácido hidrácido',
    patron: 'H + No metal (en agua)',
    ejemploTexto: 'HCl, H2S',
    regla: 'ácido + raíz + hídrico: ácido clorhídrico, ácido sulfhídrico',
    ejemplo: [Ejemplo('H', 1), Ejemplo('Cl', 1)],
  ),
  FuncionQuimica(
    nombre: 'Ácido oxoácido',
    patron: 'H + No metal + O',
    ejemploTexto: 'H2SO4, HNO3',
    regla: 'ácido + -oso (valencia baja) / -ico (alta), con hipo- / per- en los extremos',
    ejemplo: [Ejemplo('H', 1), Ejemplo('S', 6), Ejemplo('O', 2)],
  ),
  FuncionQuimica(
    nombre: 'Hidróxido',
    patron: 'Metal + O + H',
    ejemploTexto: 'Ca(OH)2, Fe(OH)3',
    regla: 'hidróxido de + metal; el grupo OH vale 1',
    ejemplo: [Ejemplo('Ca', 2), Ejemplo('O', 2), Ejemplo('H', 1)],
  ),
  FuncionQuimica(
    nombre: 'Sal binaria metálica',
    patron: 'Metal + No metal',
    ejemploTexto: 'NaCl, CaS',
    regla: '-uro de + metal: cloruro de sodio',
    ejemplo: [Ejemplo('Na', 1), Ejemplo('Cl', 1)],
  ),
  FuncionQuimica(
    nombre: 'Sal binaria no metálica',
    patron: 'No metal + No metal',
    ejemploTexto: 'PCl3, CS2',
    regla: 'no es una sal iónica, es un haluro no metálico, pero se nombra igual con -uro: tricloruro de fósforo',
    ejemplo: [Ejemplo('P', 3), Ejemplo('Cl', 1)],
  ),
  FuncionQuimica(
    nombre: 'Oxisal',
    patron: 'Metal + No metal + O',
    ejemploTexto: 'NaNO3, CaSO4',
    regla: 'el -oso del ácido pasa a -ito y el -ico a -ato: nitrato, sulfato',
    ejemplo: [Ejemplo('Na', 1), Ejemplo('N', 5), Ejemplo('O', 2)],
  ),
  FuncionQuimica(
    nombre: 'Sal ácida',
    patron: 'Metal + H + No metal (+ O)',
    ejemploTexto: 'NaHCO3, KHSO4, NaHS',
    regla: 'queda H sin sustituir: hidrogeno- / dihidrogeno- + -uro / -ato / -ito de + metal',
    ejemplo: [
      Ejemplo('Na', 1),
      Ejemplo('H', 1),
      Ejemplo('C', 4),
      Ejemplo('O', 2),
    ],
  ),
];

/// Ejemplos predefinidos de la pantalla principal.
const List<(String, List<Ejemplo>)> ejemplosPredefinidos = [
  ('Óxido férrico', [Ejemplo('Fe', 3), Ejemplo('O', 2)]),
  ('Sal común', [Ejemplo('Na', 1), Ejemplo('Cl', 1)]),
  ('Ácido sulfúrico', [Ejemplo('H', 1), Ejemplo('S', 6), Ejemplo('O', 2)]),
  ('Hidróxido de calcio', [Ejemplo('Ca', 2), Ejemplo('O', 2), Ejemplo('H', 1)]),
  (
    'Bicarbonato de sodio',
    [Ejemplo('Na', 1), Ejemplo('H', 1), Ejemplo('C', 4), Ejemplo('O', 2)],
  ),
];

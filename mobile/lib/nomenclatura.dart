/// Lógica de nomenclatura en español (tradicional, Stock y sistemática).
/// Port fiel de src/nomenclatura.rs del proyecto Rust.
///
/// Reglas de secundaria:
/// - Binario: el elemento negativo toma -uro (óxido si es O, hidruro si es H).
/// - Metal con 2 valencias: la menor es -oso, la mayor -ico (ferroso/férrico).
/// - Oxoácido: -oso/-ico según la valencia del átomo central, con hipo-/per-
///   en los extremos (hipocloroso, cloroso, clórico, perclórico).
/// - Oxisal: el -oso del ácido pasa a -ito y el -ico a -ato.
/// - Sal ácida: queda H sin sustituir: hidrogeno- / dihidrogeno- + -uro/-ato/-ito.
///
/// Diferencia intencionada con el Rust: los hidruros volátiles con nombre
/// propio (NH3 amoniaco, CH4 metano, PH3 fosfina) se escriben en la forma
/// convencional (el no metal primero) en vez de H3N / H4C / H3P.

import 'elementos.dart';

/// Un elemento con la valencia que se va a usar en el compuesto.
class Entrada {
  const Entrada(this.elemento, this.valencia);

  final Elemento elemento;
  final int valencia;

  /// Aviso cuando la valencia no es habitual, o el elemento es un gas noble.
  String? avisoValencia() {
    if (elemento.valencias.isEmpty) {
      return 'Ojo: ${elemento.nombre} es un gas noble y en condiciones '
          'normales no forma compuestos. Sigo con valencia $valencia porque '
          'así lo pediste, pero ese compuesto no existe en la práctica.';
    }
    if (!elemento.valencias.contains(valencia)) {
      return 'Ojo: ${elemento.nombre} normalmente usa valencia(s) '
          '${elemento.valencias.join(', ')}, no $valencia. Sigo con '
          '$valencia porque así lo pediste, pero revísalo.';
    }
    return null;
  }
}

/// El resultado de nombrar un compuesto.
class Resultado {
  const Resultado({
    required this.formula,
    required this.tipo,
    required this.tradicional,
    required this.stock,
    required this.sistematica,
    this.nombreComun,
    required this.explicacion,
  });

  /// Fórmula sin formato (p. ej. Fe2O3, Ca(OH)2, NaHCO3).
  final String formula;

  /// Función química: Óxido metálico, Oxisal, Sal ácida...
  final String tipo;

  /// Nombre tradicional.
  final String tradicional;

  /// Nombre Stock (con números romanos).
  final String stock;

  /// Nombre sistemático (con prefijos mono-, di-, tri-...).
  final String sistematica;

  /// Nombre corto de la vida diaria, si lo hay (agua, sal común...).
  final String? nombreComun;

  /// Explicación paso a paso de por qué se llama así.
  final List<String> explicacion;
}

/// Nombre tradicional completo del metal, con acento correcto.
/// Ej.: Fe 2 -> ferroso, Fe 3 -> férrico.
String nombreMetalTradicional(Elemento e, int valencia) {
  // Una sola valencia -> no hay oso/ico, se dice "de + nombre".
  if (e.valencias.length <= 1) return 'de ${e.nombre}';
  // Formas tradicionales ya acentuadas (las que se usan en secundaria).
  const formas = <String, (String, String)>{
    'Fe': ('ferroso', 'férrico'),
    'Cu': ('cuproso', 'cúprico'),
    'Sn': ('estannoso', 'estánnico'),
    'Pb': ('plumboso', 'plúmbico'),
    'Hg': ('mercuroso', 'mercúrico'),
    'Au': ('auroso', 'áurico'),
    'Cr': ('cromoso', 'crómico'),
    'Mn': ('manganoso', 'mangánico'),
    'Ni': ('niqueloso', 'niquélico'),
    'Co': ('cobaltoso', 'cobáltico'),
    'Ti': ('titanoso', 'titánico'),
    'V': ('vanadoso', 'vanádico'),
    'Mo': ('molibdenoso', 'molíbdico'),
    'W': ('wolframioso', 'wólframico'),
    'U': ('uranoso', 'uránico'),
    'Pt': ('platinoso', 'platínico'),
    'Pd': ('paladoso', 'paládico'),
    'Tl': ('taloso', 'tálico'),
    'Bi': ('bismutoso', 'bismútico'),
  };
  final par = formas[e.simbolo];
  if (par != null) {
    if (e.valencias.length == 2) {
      final menor = e.valencias.reduce((a, b) => a < b ? a : b);
      return valencia == menor ? par.$1 : par.$2;
    }
    final menor = e.valencias.reduce((a, b) => a < b ? a : b);
    final mayor = e.valencias.reduce((a, b) => a > b ? a : b);
    if (valencia == menor) return '${par.$1} (poco usado)';
    if (valencia == mayor) return '${par.$2} (poco usado)';
    return 'de ${e.nombre} (mejor usar Stock)';
  }
  // Fallback: raíz + oso/ico
  final menor = e.valencias.reduce((a, b) => a < b ? a : b);
  final sufijo = valencia == menor ? 'oso' : 'ico';
  final raiz = e.raizTradicional ?? e.raiz;
  return '$raiz$sufijo';
}

String nombreMetalStock(Elemento e, int valencia) {
  if (e.valencias.length <= 1) return 'de ${e.nombre}';
  return 'de ${e.nombre}(${romano(valencia)})';
}

/// Anión binario: Cl -> cloruro, S -> sulfuro, O -> óxido, H -> hidruro...
String anionBinario(Elemento e) {
  switch (e.simbolo) {
    case 'O':
      return 'óxido';
    case 'H':
      return 'hidruro';
    // La raíz del ácido no siempre es la del anión:
    // azufre -> sulfuro (no sulfururo), fósforo -> fosfuro.
    case 'S':
      return 'sulfuro';
    case 'P':
      return 'fosfuro';
    case 'Si':
      return 'siliciuro';
    default:
      return '${e.raiz}uro';
  }
}

/// Nombra un compuesto a partir de 2, 3 o 4 elementos con su valencia.
/// Lanza [ArgumentError] si la combinación no está cubierta.
Resultado nombrar(List<Entrada> entradas) {
  if (entradas.length < 2 || entradas.length > 4) {
    throw ArgumentError(
      'Pon 2, 3 o 4 elementos. Ej.: Fe 3 O 2  |  H 1 S 6 O 2  |  '
      'Na 1 H 1 C 4 O 2',
    );
  }
  for (final e in entradas) {
    if (e.valencia < 1 || e.valencia > 8) {
      throw ArgumentError(
        'La valencia de ${e.elemento.simbolo} debe ser entre 1 y 8.',
      );
    }
  }
  switch (entradas.length) {
    case 2:
      return _nombrarBinario(entradas);
    case 3:
      return _nombrarTernario(entradas);
    default:
      return _nombrarCuaternario(entradas);
  }
}

// ---------------------------------------------------------------------------
// 2 elementos
// ---------------------------------------------------------------------------
Resultado _nombrarBinario(List<Entrada> entradas) {
  final a = entradas[0];
  final b = entradas[1];

  // Decidir cuál es el positivo (va primero en la fórmula).
  final (pos, neg) = _elegirPositivoNegativo(a, b);

  // Subíndices por mínimo común múltiplo: val_pos * x = val_neg * y
  final l = mcm(pos.valencia, neg.valencia);
  final x = l ~/ pos.valencia;
  final y = l ~/ neg.valencia;

  var formula =
      '${pos.elemento.simbolo}${sub(x)}'
      '${neg.elemento.simbolo}${sub(y)}';

  final anion = anionBinario(neg.elemento);
  final explicacion = <String>[
    '1) Identifico los papeles: ${pos.elemento.nombre} '
        '(${pos.elemento.simbolo}) actúa como positivo y '
        '${neg.elemento.nombre} (${neg.elemento.simbolo}) como negativo, '
        'porque ${pos.elemento.nombre} es '
        '${pos.elemento.esMetal ? 'metal' : 'menos electronegativo'} y '
        '${neg.elemento.nombre} es '
        '${neg.elemento.esMetal ? 'metal' : 'no metal'}.',
    '2) Equilibro las cargas con el mínimo común múltiplo de '
        '${pos.valencia} y ${neg.valencia}: mcm = $l. Por eso hacen falta '
        '$x átomo(s) de ${pos.elemento.simbolo} y $y átomo(s) de '
        '${neg.elemento.simbolo}.',
    '3) El elemento negativo se nombra con -uro: ${neg.elemento.nombre} '
        'pasa a llamarse "$anion". Por eso el nombre empieza por "$anion".',
  ];

  // Nombres comunes y forma convencional de los hidruros volátiles.
  String? nombreComun;
  if (pos.elemento.simbolo == 'H' && neg.elemento.simbolo == 'O') {
    nombreComun = 'agua';
  } else if (pos.elemento.simbolo == 'Na' && neg.elemento.simbolo == 'Cl') {
    nombreComun = 'sal común';
  } else if (pos.elemento.simbolo == 'H' &&
      neg.elemento.simbolo == 'N' &&
      neg.valencia == 3) {
    nombreComun = 'amoniaco';
    formula = 'NH3'; // forma convencional, no H3N
  } else if (pos.elemento.simbolo == 'H' &&
      neg.elemento.simbolo == 'C' &&
      neg.valencia == 4) {
    nombreComun = 'metano';
    formula = 'CH4';
  } else if (pos.elemento.simbolo == 'H' &&
      neg.elemento.simbolo == 'P' &&
      neg.valencia == 3) {
    nombreComun = 'fosfina';
    formula = 'PH3';
  }

  // ¿Es un óxido? ¿Un hidruro? ¿Una sal binaria?
  late final String tipo;
  late final String tradicional;
  late final String stock;
  late final String sistematica;

  if (neg.elemento.simbolo == 'O') {
    // Óxido
    tipo = pos.elemento.esMetal
        ? 'Óxido metálico'
        : 'Óxido no metálico (anhídrido)';
    if (pos.elemento.esMetal) {
      tradicional = pos.elemento.valencias.length <= 1
          ? 'óxido de ${pos.elemento.nombre}'
          : 'óxido ${nombreMetalTradicional(pos.elemento, pos.valencia)}';
    } else {
      tradicional = 'óxido de ${pos.elemento.nombre}';
    }
    stock = 'óxido ${nombreMetalStock(pos.elemento, pos.valencia)}';
    // "monóxido", no "monoóxido": dióxido, trióxido...
    final oxidoPref = y == 1 ? 'monóxido' : '${prefijo(y)}óxido';
    // Para no metal con 1 átomo, "monóxido de carbono" suena mejor que
    // "monóxido de monocarbono".
    sistematica = x == 1
        ? '$oxidoPref de ${pos.elemento.nombre}'
        : '$oxidoPref de ${prefijo(x)}${pos.elemento.nombre}';
    explicacion.add(
      '4) Es un óxido porque lleva oxígeno. En tradicional, '
      '${pos.elemento.nombre} con valencia ${pos.valencia} se dice '
      '"${pos.elemento.esMetal ? nombreMetalTradicional(pos.elemento, pos.valencia) : 'de ${pos.elemento.nombre}'}"'
      '; en Stock se escribe el número romano (${romano(pos.valencia)}); '
      'en sistemática se cuentan los átomos con mono-, di-, tri-...',
    );
  } else if (neg.elemento.simbolo == 'H') {
    // Hidruro metálico
    tipo = 'Hidruro';
    if (pos.elemento.esMetal) {
      tradicional = pos.elemento.valencias.length <= 1
          ? 'hidruro de ${pos.elemento.nombre}'
          : 'hidruro ${nombreMetalTradicional(pos.elemento, pos.valencia)}';
    } else {
      tradicional = 'hidruro de ${pos.elemento.nombre}';
    }
    stock = 'hidruro ${nombreMetalStock(pos.elemento, pos.valencia)}';
    sistematica = '${prefijo(y)}hidruro de ${pos.elemento.nombre}';
    explicacion.add(
      '4) Es un hidruro porque el hidrógeno actúa como negativo (H⁻) '
      'con un metal.',
    );
  } else if (pos.elemento.simbolo == 'H') {
    // Hidruro volátil / ácido hidrácido en disolución: HCl, H2S...
    tipo = 'Hidruro volátil (ácido hidrácido en disolución acuosa)';
    tradicional = '$anion de hidrógeno';
    stock = tradicional;
    sistematica = '$anion de hidrógeno';
    explicacion.add(
      '4) El hidrógeno es el positivo y ${neg.elemento.nombre} el '
      'negativo. En gas se llama "$anion de hidrógeno" y disuelto en '
      'agua es el ácido ${neg.elemento.raiz}hídrico: por ejemplo, HCl '
      'en agua es ácido clorhídrico.',
    );
    if (nombreComun != null) {
      explicacion.add(
        '5) Además tiene nombre propio: se conoce como "$nombreComun" y '
        'se escribe en la forma convencional ($formula).',
      );
    }
  } else {
    // Sal binaria metal + no metal, o no metal + no metal
    tipo = 'Sal binaria';
    if (pos.elemento.esMetal) {
      tradicional = pos.elemento.valencias.length <= 1
          ? '$anion de ${pos.elemento.nombre}'
          : '$anion ${nombreMetalTradicional(pos.elemento, pos.valencia)}';
    } else {
      tradicional = '$anion de ${pos.elemento.nombre}';
    }
    stock = pos.elemento.esMetal
        ? '$anion ${nombreMetalStock(pos.elemento, pos.valencia)}'
        : '$anion de ${pos.elemento.nombre}';
    sistematica = x == 1
        ? '${_anionConPrefijo(anion, y)} de ${pos.elemento.nombre}'
        : '${_anionConPrefijo(anion, y)} de ${prefijo(x)}${pos.elemento.nombre}';
    explicacion.add(
      '4) Es una sal binaria: el no metal toma -uro ("$anion") y el '
      'metal se nombra después. Si el metal tiene dos valencias, la '
      'menor es -oso y la mayor -ico.',
    );
  }

  return Resultado(
    formula: formula,
    tipo: tipo,
    tradicional: tradicional,
    stock: stock,
    sistematica: sistematica,
    nombreComun: nombreComun,
    explicacion: explicacion,
  );
}

String _anionConPrefijo(String anion, int n) {
  if (n == 1) return anion;
  // cloruro -> dicloruro, sulfuro -> disulfuro...
  return '${prefijo(n)}$anion';
}

/// Decide positivo/negativo entre dos elementos.
(Entrada, Entrada) _elegirPositivoNegativo(Entrada a, Entrada b) {
  // Metal siempre positivo frente a no metal.
  if (a.elemento.esMetal && !b.elemento.esMetal) return (a, b);
  if (b.elemento.esMetal && !a.elemento.esMetal) return (b, a);
  // Oxígeno casi siempre negativo.
  if (a.elemento.simbolo == 'O') return (b, a);
  if (b.elemento.simbolo == 'O') return (a, b);
  // Flúor siempre negativo.
  if (a.elemento.simbolo == 'F') return (b, a);
  if (b.elemento.simbolo == 'F') return (a, b);
  // Hidrógeno: positivo frente a no metal, negativo frente a metal
  // (ya cubierto).
  if (a.elemento.simbolo == 'H') return (a, b);
  if (b.elemento.simbolo == 'H') return (b, a);
  // Dos no metales: el menos electronegativo es el positivo.
  if (a.elemento.electronegatividad <= b.elemento.electronegatividad) {
    return (a, b);
  }
  return (b, a);
}

// ---------------------------------------------------------------------------
// 3 elementos
// ---------------------------------------------------------------------------
Resultado _nombrarTernario(List<Entrada> entradas) {
  final simbolos = entradas.map((e) => e.elemento.simbolo).toList();
  bool tiene(String s) => simbolos.contains(s);

  // Sal ácida binaria: metal + H + no metal, sin oxígeno. Ej.: NaHS.
  if (tiene('H') && !tiene('O')) {
    final metal = entradas.where((e) => e.elemento.esMetal).firstOrNull;
    final central = entradas
        .where((e) => !e.elemento.esMetal && e.elemento.simbolo != 'H')
        .firstOrNull;
    if (metal != null && central != null) {
      return _salAcidaBinaria(metal, central);
    }
  }

  if (tiene('O') && tiene('H')) {
    // ¿Hay un metal? -> hidróxido. ¿Hay un no metal central? -> oxoácido.
    final metal = entradas.where((e) => e.elemento.esMetal).firstOrNull;
    final central = entradas
        .where(
          (e) =>
              !e.elemento.esMetal &&
              e.elemento.simbolo != 'O' &&
              e.elemento.simbolo != 'H',
        )
        .firstOrNull;
    if (metal != null) return _hidroxido(metal);
    if (central != null) return _oxoacidoFn(central);
    throw ArgumentError(
      'Con O y H necesito un metal (hidróxido) o un no metal central '
      '(oxoácido).',
    );
  }

  if (tiene('O')) {
    // Metal + no metal central + O -> oxisal
    final metal = entradas.where((e) => e.elemento.esMetal).firstOrNull;
    final central = entradas
        .where((e) => !e.elemento.esMetal && e.elemento.simbolo != 'O')
        .firstOrNull;
    if (metal != null && central != null) return _oxisal(metal, central);
    throw ArgumentError(
      'Para una oxisal necesito un metal, un no metal central y oxígeno. '
      'Ej.: Na 1 S 6 O 2',
    );
  }

  throw ArgumentError(
    'Con 3 elementos solo cubro: hidróxido (metal + O + H), oxoácido '
    '(H + no metal + O), oxisal (metal + no metal + O) y sal ácida '
    'binaria (metal + H + no metal).',
  );
}

// ---------------------------------------------------------------------------
// 4 elementos: sal ácida (oxisal ácida)
// ---------------------------------------------------------------------------
Resultado _nombrarCuaternario(List<Entrada> entradas) {
  final simbolos = entradas.map((e) => e.elemento.simbolo).toList();
  bool tiene(String s) => simbolos.contains(s);
  if (tiene('H') && tiene('O')) {
    final metal = entradas.where((e) => e.elemento.esMetal).firstOrNull;
    final central = entradas
        .where(
          (e) =>
              !e.elemento.esMetal &&
              e.elemento.simbolo != 'O' &&
              e.elemento.simbolo != 'H',
        )
        .firstOrNull;
    if (metal != null && central != null) {
      return _salAcidaOxisal(metal, central);
    }
  }
  throw ArgumentError(
    'Con 4 elementos solo cubro la sal ácida: metal + H + no metal + O. '
    'Ej.: Na 1 H 1 C 4 O 2 (NaHCO3) o K 1 H 1 S 6 O 2 (KHSO4).',
  );
}

String _prefijoHidrogeno(int y) {
  switch (y) {
    case 1:
      return 'hidrogeno';
    case 2:
      return 'dihidrogeno';
    case 3:
      return 'trihidrogeno';
    default:
      return 'hidrogeno';
  }
}

Resultado _salAcidaBinaria(Entrada metal, Entrada central) {
  // Ácido padre: H_a X, con a = valencia del no metal (H2S: a=2).
  final a = central.valencia;
  if (a < 2) {
    throw ArgumentError(
      'No hay sal ácida de ${central.elemento.nombre}: su hidrácido '
      'H${central.elemento.simbolo} tiene solo 1 H, al sustituirlo queda '
      'la sal binaria normal (${anionBinario(central.elemento)}).',
    );
  }
  final y = a - 1; // H que quedan sin sustituir
  final z = metal.valencia; // nº de grupos (H_y X)
  final grupo = 'H${sub(y)}${central.elemento.simbolo}';
  final formula = z == 1
      ? '${metal.elemento.simbolo}$grupo'
      : '${metal.elemento.simbolo}($grupo)$z';
  final nombreAnion =
      '${_prefijoHidrogeno(y)}${anionBinario(central.elemento)}';
  final tradicional = metal.elemento.valencias.length <= 1
      ? '$nombreAnion de ${metal.elemento.nombre}'
      : '$nombreAnion ${nombreMetalTradicional(metal.elemento, metal.valencia)}';
  final stock =
      '$nombreAnion ${nombreMetalStock(metal.elemento, metal.valencia)}';
  return Resultado(
    formula: formula,
    tipo: 'Sal ácida binaria',
    tradicional: tradicional,
    stock: stock,
    sistematica: tradicional,
    explicacion: [
      '1) Es una sal ácida porque viene del hidrácido H${sub(a)}'
          '${central.elemento.simbolo} y no se sustituyen todos sus H: '
          'quedan $y H sin sustituir.',
      '2) El metal ${metal.elemento.nombre} (valencia ${metal.valencia}) '
          'sustituye 1 H del ácido. El grupo que queda, $grupo⁻, se llama '
          '"$nombreAnion": se pone hidrogeno- delante del anión -uro.',
      '3) Equilibro: hacen falta $z grupo(s) $grupo para neutralizar al '
          'metal. Por eso la fórmula es $formula.',
      '4) Por eso no es la sal normal: la sal normal no llevaría H (sería '
          'el sulfuro), y esta sí, porque el ácido era poliprótico (tenía '
          '2 o más H).',
    ],
  );
}

Resultado _salAcidaOxisal(Entrada metal, Entrada central) {
  final info = oxoacido(central.elemento.simbolo, central.valencia);
  if (info == null) {
    throw ArgumentError(
      'No tengo la sal ácida de ${central.elemento.nombre} con valencia '
      '${central.valencia}. Prueba con S 6, C 4 o P 5.',
    );
  }
  final a = info.h; // H del ácido padre
  if (a < 2) {
    throw ArgumentError(
      'No hay sal ácida de ${central.elemento.nombre}: su ácido '
      '${info.acido} tiene solo 1 H, al sustituirlo queda la oxisal '
      'normal (${info.anion}).',
    );
  }
  final y = a - 1; // H que quedan
  final z = metal.valencia; // nº de grupos anión
  final grupo = 'H${sub(y)}${central.elemento.simbolo}O${sub(info.o)}';
  final formula = z == 1
      ? '${metal.elemento.simbolo}$grupo'
      : '${metal.elemento.simbolo}($grupo)$z';
  final nombreAnion = '${_prefijoHidrogeno(y)}${info.anion}';
  final tradicional = metal.elemento.valencias.length <= 1
      ? '$nombreAnion de ${metal.elemento.nombre}'
      : '$nombreAnion ${nombreMetalTradicional(metal.elemento, metal.valencia)}';
  final stock =
      '$nombreAnion ${nombreMetalStock(metal.elemento, metal.valencia)}';
  final nombreComun =
      metal.elemento.simbolo == 'Na' && central.elemento.simbolo == 'C'
      ? 'bicarbonato de sodio'
      : null;
  return Resultado(
    formula: formula,
    tipo: 'Sal ácida',
    tradicional: tradicional,
    stock: stock,
    sistematica: tradicional,
    nombreComun: nombreComun,
    explicacion: [
      '1) Es una sal ácida porque viene del ácido ${info.acido} '
          '(H${sub(a)}${central.elemento.simbolo}O${sub(info.o)}) y no se '
          'sustituyen todos sus H: quedan $y H sin sustituir.',
      '2) El metal ${metal.elemento.nombre} (valencia ${metal.valencia}) '
          'sustituye 1 H del ácido. El grupo que queda, $grupo⁻, se llama '
          '"$nombreAnion": hidrogeno- delante del anión -ato / -ito.',
      '3) Equilibro: hacen falta $z grupo(s) $grupo para neutralizar al '
          'metal. Por eso la fórmula es $formula.',
      '4) Por eso no es la oxisal normal: la oxisal normal no llevaría H '
          '(sería el carbonato o el sulfato), y esta sí, porque el ácido '
          'era poliprótico.',
    ],
  );
}

Resultado _hidroxido(Entrada metal) {
  final n = metal.valencia; // nº de grupos OH
  final formula = n == 1
      ? '${metal.elemento.simbolo}OH'
      : '${metal.elemento.simbolo}(OH)$n';
  final tradicional = metal.elemento.valencias.length <= 1
      ? 'hidróxido de ${metal.elemento.nombre}'
      : 'hidróxido ${nombreMetalTradicional(metal.elemento, metal.valencia)}';
  final stock = 'hidróxido ${nombreMetalStock(metal.elemento, metal.valencia)}';
  final sistematica = n == 1
      ? 'hidróxido de ${metal.elemento.nombre}'
      : '${prefijo(n)}hidróxido de ${metal.elemento.nombre}';

  final explicacion = <String>[
    '1) Es un hidróxido porque lleva el grupo OH⁻. El metal '
        '${metal.elemento.nombre} tiene valencia ${metal.valencia}, así que '
        'necesita $n grupo(s) OH para neutralizar su carga positiva.',
    '2) El grupo hidróxido (OH) siempre vale 1 en negativo, por eso el '
        'subíndice del metal es 1 y el de (OH) es la valencia del metal.',
    '3) Se nombra "hidróxido" + el metal. Si el metal tiene dos '
        'valencias, la menor es -oso y la mayor -ico; en Stock se pone el '
        'número romano (${romano(metal.valencia)}).',
  ];
  if (metal.elemento.valencias.length > 1) {
    explicacion.add(
      '   Por eso ${metal.elemento.nombre} con valencia '
      '${metal.valencia} es '
      '"${nombreMetalTradicional(metal.elemento, metal.valencia)}".',
    );
  }
  return Resultado(
    formula: formula,
    tipo: 'Hidróxido',
    tradicional: tradicional,
    stock: stock,
    sistematica: sistematica,
    explicacion: explicacion,
  );
}

Resultado _oxoacidoFn(Entrada central) {
  final info = oxoacido(central.elemento.simbolo, central.valencia);
  if (info == null) {
    throw ArgumentError(
      'No tengo el oxoácido de ${central.elemento.nombre} con valencia '
      '${central.valencia}. Prueba con Cl 1/3/5/7, S 4/6, N 3/5, P/As/Sb '
      '3/5, Te 4/6 o C 4.',
    );
  }
  final formula = 'H${sub(info.h)}${central.elemento.simbolo}O${sub(info.o)}';
  // Nombre completo ya acentuado desde la tabla (ej. "sulfúrico").
  final nombreAcido = 'ácido ${info.acido}';

  final explicacion = <String>[
    '1) Es un oxoácido porque lleva hidrógeno + un no metal central '
        '(${central.elemento.nombre}) + oxígeno. Su fórmula conocida es '
        'H${sub(info.h)}${central.elemento.simbolo}O${sub(info.o)}.',
    '2) El átomo central es ${central.elemento.nombre} con valencia '
        '${central.valencia}. Esa valencia decide el sufijo: valencia baja '
        '-> -oso, valencia alta -> -ico.',
  ];
  if (central.elemento.simbolo == 'Cl' ||
      central.elemento.simbolo == 'Br' ||
      central.elemento.simbolo == 'I') {
    explicacion.add(
      '3) El cloro (y el bromo y el yodo) tienen 4 valencias: 1, 3, 5 y '
      '7. Por eso hay 4 ácidos: hipo-...-oso (1), ...-oso (3), ...-ico '
      '(5) y per-...-ico (7). Con valencia ${central.valencia} toca '
      '"${info.acido}".',
    );
  } else if (central.elemento.simbolo == 'S') {
    explicacion.add(
      '3) El azufre tiene valencias 4 y 6: con 4 es sulfuroso (H2SO3) y '
      'con 6 es sulfúrico (H2SO4).',
    );
  } else if (central.elemento.simbolo == 'N') {
    explicacion.add(
      '3) El nitrógeno tiene valencias 3 y 5: con 3 es nitroso (HNO2) y '
      'con 5 es nítrico (HNO3).',
    );
  } else if (central.elemento.simbolo == 'P') {
    explicacion.add(
      '3) El fósforo tiene valencias 3 y 5: con 3 es fosforoso (H3PO3) '
      'y con 5 es fosfórico (H3PO4).',
    );
  } else {
    explicacion.add(
      '3) Con valencia ${central.valencia} el sufijo es '
      '-${info.sufijoAcido}, por eso el ácido se llama "$nombreAcido".',
    );
  }
  explicacion.add(
    '4) Por eso no se llama de otra forma: el nombre guarda la valencia '
    'del átomo central. Si cambiara la valencia, cambiaría el sufijo (y '
    'el prefijo hipo-/per- si fuera un extremo).',
  );
  return Resultado(
    formula: formula,
    tipo: 'Oxoácido',
    tradicional: nombreAcido,
    stock: nombreAcido,
    sistematica: '$nombreAcido (en secundaria se usa la tradicional)',
    explicacion: explicacion,
  );
}

Resultado _oxisal(Entrada metal, Entrada central) {
  final info = oxoacido(central.elemento.simbolo, central.valencia);
  if (info == null) {
    throw ArgumentError(
      'No tengo la oxisal de ${central.elemento.nombre} con valencia '
      '${central.valencia}. Prueba con Cl 1/3/5/7, S 4/6, N 3/5, P/As/Sb '
      '3/5, Te 4/6 o C 4.',
    );
  }
  // La carga del anión es el nº de H del ácido (ej. SO4²⁻, NO3⁻, PO4³⁻).
  final cargaAnion = info.h;
  final l = mcm(metal.valencia, cargaAnion);
  final xMetal = l ~/ metal.valencia;
  final yAnion = l ~/ cargaAnion;

  // Fórmula: Metal_x (Central O_o)_y
  final formula = yAnion == 1
      ? '${metal.elemento.simbolo}${sub(xMetal)}'
            '${central.elemento.simbolo}O${sub(info.o)}'
      : '${metal.elemento.simbolo}${sub(xMetal)}'
            '(${central.elemento.simbolo}O${sub(info.o)})$yAnion';

  final nombreAnion = info.anion;
  final tradicional = metal.elemento.valencias.length <= 1
      ? '$nombreAnion de ${metal.elemento.nombre}'
      : '$nombreAnion ${nombreMetalTradicional(metal.elemento, metal.valencia)}';
  final stock =
      '$nombreAnion ${nombreMetalStock(metal.elemento, metal.valencia)}';

  return Resultado(
    formula: formula,
    tipo: 'Oxisal',
    tradicional: tradicional,
    stock: stock,
    sistematica: tradicional,
    explicacion: [
      '1) Es una oxisal: viene del oxoácido de ${central.elemento.nombre} '
          '(valencia ${central.valencia}). Ese ácido es "ácido '
          '${info.acido}" y su anión es "$nombreAnion" con carga '
          '$cargaAnion⁻.',
      '2) Regla clave: el sufijo del ácido se transforma en el de la sal: '
          '-oso pasa a -ito y -ico pasa a -ato. Por eso no se dice '
          '"sulfúrico de sodio", se dice "sulfato de sodio".',
      '3) Equilibro cargas: el metal ${metal.elemento.nombre} vale '
          '+${metal.valencia} y el anión vale -$cargaAnion. Con el mcm de '
          '${metal.valencia} y $cargaAnion hacen falta $xMetal átomo(s) de '
          'metal y $yAnion grupo(s) anión. Por eso la fórmula es $formula.',
      '4) Si el grupo anión se repite ($yAnion veces), va entre '
          'paréntesis: (${central.elemento.simbolo}O${sub(info.o)})'
          '${yAnion == 1 ? '' : '$yAnion'}. Si es una sola vez, no hace '
          'falta paréntesis.',
    ],
  );
}

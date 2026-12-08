/// Nomenclatura Química — app para Android e iOS (Flutter).
///
/// Elige 2, 3 o 4 elementos con su valencia y la app devuelve la fórmula,
/// el nombre (tradicional, Stock y sistemática) y la explicación paso a
/// paso. Incluye los 118 elementos con su ficha y las 11 funciones químicas.

import 'package:flutter/material.dart';

import 'elementos.dart';
import 'funciones.dart';
import 'nomenclatura.dart';

void main() {
  runApp(const NomenclaturaApp());
}

class NomenclaturaApp extends StatelessWidget {
  const NomenclaturaApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Nomenclatura Química',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: Colors.teal),
        useMaterial3: true,
      ),
      home: const PaginaPrincipal(),
    );
  }
}

/// Un hueco de elemento en la calculadora: elemento elegido + valencia.
class _Hueco {
  _Hueco({this.elemento, this.valencia = 1});

  Elemento? elemento;
  int valencia;
}

/// Convierte los dígitos de una fórmula en subíndices: Fe2O3 -> Fe₂O₃.
String conSubindices(String formula) {
  const mapa = {
    '0': '₀',
    '1': '₁',
    '2': '₂',
    '3': '₃',
    '4': '₄',
    '5': '₅',
    '6': '₆',
    '7': '₇',
    '8': '₈',
    '9': '₉',
  };
  final buffer = StringBuffer();
  var enSubindice = false;
  for (var i = 0; i < formula.length; i++) {
    final c = formula[i];
    if (c == '(') {
      enSubindice = false;
      buffer.write(c);
    } else if (c == ')') {
      enSubindice = true; // el número tras ) es subíndice del grupo
      buffer.write(c);
    } else if (RegExp(r'[0-9]').hasMatch(c) && enSubindice) {
      buffer.write(mapa[c]);
    } else if (RegExp(r'[0-9]').hasMatch(c)) {
      buffer.write(mapa[c]);
      enSubindice = false;
    } else {
      // Una letra mayúscula empieza un símbolo nuevo: lo que sigue en
      // minúscula es parte del símbolo, y un dígito tras él es subíndice.
      buffer.write(c);
      enSubindice = true;
    }
  }
  return buffer.toString();
}

class PaginaPrincipal extends StatefulWidget {
  const PaginaPrincipal({super.key});

  @override
  State<PaginaPrincipal> createState() => _PaginaPrincipalState();
}

class _PaginaPrincipalState extends State<PaginaPrincipal> {
  // Empieza con el ejemplo clásico: Fe 3 O 2.
  final List<_Hueco> _huecos = [
    _Hueco(elemento: buscar('Fe'), valencia: 3),
    _Hueco(elemento: buscar('O'), valencia: 2),
  ];

  Elemento? _ficha = buscar('Fe');
  Resultado? _resultado;
  String? _error;
  List<String> _avisos = [];

  int get _nElementos => _huecos.length;

  void _cambiarCantidad(int n) {
    setState(() {
      _resultado = null;
      _error = null;
      while (_huecos.length < n) {
        _huecos.add(_Hueco());
      }
      while (_huecos.length > n) {
        _huecos.removeLast();
      }
    });
  }

  void _cargarEjemplo(List<Ejemplo> ejemplo) {
    setState(() {
      _resultado = null;
      _error = null;
      _avisos = [];
      while (_huecos.length < ejemplo.length) {
        _huecos.add(_Hueco());
      }
      while (_huecos.length > ejemplo.length) {
        _huecos.removeLast();
      }
      for (var i = 0; i < ejemplo.length; i++) {
        _huecos[i].elemento = buscar(ejemplo[i].simbolo);
        _huecos[i].valencia = ejemplo[i].valencia;
      }
      _ficha = _huecos.first.elemento;
    });
    _nombrar();
  }

  void _nombrar() {
    final entradas = <Entrada>[];
    for (final h in _huecos) {
      if (h.elemento == null) {
        setState(() {
          _resultado = null;
          _error = 'Elige un elemento en cada hueco.';
          _avisos = [];
        });
        return;
      }
      entradas.add(Entrada(h.elemento!, h.valencia));
    }
    setState(() {
      _avisos = entradas
          .map((e) => e.avisoValencia())
          .whereType<String>()
          .toList();
      try {
        _resultado = nombrar(entradas);
        _error = null;
      } on ArgumentError catch (e) {
        _resultado = null;
        _error = e.message as String;
      }
    });
  }

  Future<void> _elegirElemento(int indice) async {
    final elegido = await showDialog<Elemento>(
      context: context,
      builder: (context) => const _DialogoElementos(),
    );
    if (elegido != null) {
      setState(() {
        _huecos[indice].elemento = elegido;
        // Valencia por defecto: la primera habitual, o 1.
        _huecos[indice].valencia = elegido.valencias.isNotEmpty
            ? elegido.valencias.first
            : 1;
        _ficha = elegido;
        _resultado = null;
        _error = null;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Nomenclatura Química'),
        backgroundColor: Theme.of(context).colorScheme.inversePrimary,
      ),
      body: SingleChildScrollView(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const Text(
              'Elige 2, 3 o 4 elementos con su valencia y te doy la '
              'fórmula, el nombre y el porqué paso a paso.',
              style: TextStyle(fontSize: 15),
            ),
            const SizedBox(height: 12),
            // Cantidad de elementos: 2, 3 o 4.
            SegmentedButton<int>(
              segments: const [
                ButtonSegment(value: 2, label: const Text('2 elementos')),
                ButtonSegment(value: 3, label: const Text('3 elementos')),
                ButtonSegment(value: 4, label: const Text('4 elementos')),
              ],
              selected: {_nElementos},
              onSelectionChanged: (s) => _cambiarCantidad(s.first),
            ),
            const SizedBox(height: 12),
            // Huecos de elementos.
            ...List.generate(_huecos.length, (i) {
              final h = _huecos[i];
              final opcionesValencia = h.elemento == null
                  ? [1, 2, 3, 4, 5, 6, 7, 8]
                  : (h.elemento!.valencias.isEmpty
                        ? [1, 2, 3, 4, 5, 6, 7, 8]
                        : List<int>.from(h.elemento!.valencias));
              if (!opcionesValencia.contains(h.valencia)) {
                opcionesValencia.add(h.valencia);
              }
              return Card(
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Row(
                    children: [
                      Expanded(
                        child: OutlinedButton(
                          onPressed: () => _elegirElemento(i),
                          child: Text(
                            h.elemento == null
                                ? 'Elemento ${i + 1}: toca para elegir'
                                : '${h.elemento!.simbolo} — '
                                      '${h.elemento!.nombre}',
                          ),
                        ),
                      ),
                      const SizedBox(width: 8),
                      DropdownButton<int>(
                        value: h.valencia,
                        items: opcionesValencia
                            .map(
                              (v) => DropdownMenuItem(
                                value: v,
                                child: Text('val. $v'),
                              ),
                            )
                            .toList(),
                        onChanged: (v) {
                          if (v == null) return;
                          setState(() {
                            h.valencia = v;
                            _resultado = null;
                            _error = null;
                          });
                        },
                      ),
                      IconButton(
                        icon: const Icon(Icons.info_outline),
                        tooltip: 'Ver ficha',
                        onPressed: h.elemento == null
                            ? null
                            : () => setState(() => _ficha = h.elemento),
                      ),
                    ],
                  ),
                ),
              );
            }),
            const SizedBox(height: 8),
            FilledButton.icon(
              onPressed: _nombrar,
              icon: const Icon(Icons.science),
              label: const Text('Nombrar'),
            ),
            if (_avisos.isNotEmpty) ...[
              const SizedBox(height: 12),
              for (final a in _avisos)
                Card(
                  color: Colors.amber.shade100,
                  child: Padding(
                    padding: const EdgeInsets.all(12),
                    child: Text(a),
                  ),
                ),
            ],
            if (_error != null) ...[
              const SizedBox(height: 12),
              Card(
                color: Colors.red.shade100,
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Text(_error!),
                ),
              ),
            ],
            if (_resultado != null) _TarjetaResultado(_resultado!),
            const SizedBox(height: 16),
            const Text(
              'Ejemplos para probar',
              style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold),
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: ejemplosPredefinidos
                  .map(
                    (e) => ActionChip(
                      label: Text(e.$1),
                      onPressed: () => _cargarEjemplo(e.$2),
                    ),
                  )
                  .toList(),
            ),
            const SizedBox(height: 16),
            if (_ficha != null) _TarjetaFicha(_ficha!),
            const SizedBox(height: 16),
            const Text(
              'Funciones químicas',
              style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold),
            ),
            const Text(
              'La función es la familia del compuesto: antes de nombrar, '
              'hay que saber a cuál pertenece, porque cada una tiene sus '
              'propias reglas.',
            ),
            const SizedBox(height: 8),
            ...funciones.map(
              (f) => Card(
                child: ExpansionTile(
                  title: Text(f.nombre),
                  subtitle: Text('${f.patron}  ·  Ej.: ${f.ejemploTexto}'),
                  children: [
                    Padding(
                      padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(f.regla),
                          const SizedBox(height: 8),
                          FilledButton.tonalIcon(
                            onPressed: () => _cargarEjemplo(f.ejemplo),
                            icon: const Icon(Icons.play_arrow),
                            label: Text('Probar ${f.ejemploTexto}'),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 16),
            const Text(
              '118 elementos, del hidrógeno (H) al oganesón (Og). '
              'Los gases nobles no forman compuestos en condiciones '
              'normales: la app avisa, pero deja probar.',
              style: TextStyle(color: Colors.grey),
            ),
          ],
        ),
      ),
    );
  }
}

/// Diálogo con buscador para elegir un elemento por nombre, símbolo o Z.
class _DialogoElementos extends StatefulWidget {
  const _DialogoElementos();

  @override
  State<_DialogoElementos> createState() => _DialogoElementosState();
}

class _DialogoElementosState extends State<_DialogoElementos> {
  String _busqueda = '';

  @override
  Widget build(BuildContext context) {
    final q = _busqueda.trim().toLowerCase();
    final filtrados = elementos.where((e) {
      if (q.isEmpty) return true;
      return e.simbolo.toLowerCase().contains(q) ||
          e.nombre.toLowerCase().contains(q) ||
          '${e.numeroAtomico}'.contains(q) ||
          e.familia.toLowerCase().contains(q);
    }).toList();
    return AlertDialog(
      title: const Text('Elegir elemento'),
      content: SizedBox(
        width: double.maxFinite,
        height: 420,
        child: Column(
          children: [
            TextField(
              decoration: const InputDecoration(
                labelText: 'Buscar por nombre, símbolo o número',
                prefixIcon: Icon(Icons.search),
                border: OutlineInputBorder(),
              ),
              onChanged: (v) => setState(() => _busqueda = v),
            ),
            const SizedBox(height: 8),
            Expanded(
              child: ListView.builder(
                itemCount: filtrados.length,
                itemBuilder: (context, i) {
                  final e = filtrados[i];
                  return ListTile(
                    leading: CircleAvatar(child: Text(e.simbolo)),
                    title: Text('${e.nombre} (${e.simbolo})'),
                    subtitle: Text(
                      'Z ${e.numeroAtomico} · ${e.familia} · val. '
                      '${e.valencias.isEmpty ? '—' : e.valencias.join(', ')}',
                    ),
                    onTap: () => Navigator.of(context).pop(e),
                  );
                },
              ),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Cancelar'),
        ),
      ],
    );
  }
}

/// Tarjeta con el resultado: fórmula, tipo, nombres y explicación.
class _TarjetaResultado extends StatelessWidget {
  const _TarjetaResultado(this.r);

  final Resultado r;

  @override
  Widget build(BuildContext context) {
    return Card(
      color: Theme.of(context).colorScheme.primaryContainer,
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Center(
              child: Text(
                conSubindices(r.formula),
                style: const TextStyle(
                  fontSize: 32,
                  fontWeight: FontWeight.bold,
                ),
              ),
            ),
            Center(child: Chip(label: Text(r.tipo))),
            if (r.nombreComun != null)
              Center(
                child: Chip(
                  label: Text('Nombre común: ${r.nombreComun}'),
                  backgroundColor: Colors.amber.shade200,
                ),
              ),
            const SizedBox(height: 8),
            _FilaNombre('Tradicional', r.tradicional),
            _FilaNombre('Stock', r.stock),
            _FilaNombre('Sistemática', r.sistematica),
            const SizedBox(height: 12),
            const Text(
              '¿Por qué se llama así?',
              style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold),
            ),
            const SizedBox(height: 4),
            ...r.explicacion.map(
              (p) => Padding(
                padding: const EdgeInsets.only(bottom: 6),
                child: Text(p),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _FilaNombre extends StatelessWidget {
  const _FilaNombre(this.etiqueta, this.nombre);

  final String etiqueta;
  final String nombre;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 4),
      child: RichText(
        text: TextSpan(
          style: DefaultTextStyle.of(context).style.copyWith(fontSize: 15),
          children: [
            TextSpan(
              text: '$etiqueta: ',
              style: const TextStyle(fontWeight: FontWeight.bold),
            ),
            TextSpan(text: nombre),
          ],
        ),
      ),
    );
  }
}

/// Tarjeta con la ficha completa del elemento seleccionado.
class _TarjetaFicha extends StatelessWidget {
  const _TarjetaFicha(this.e);

  final Elemento e;

  @override
  Widget build(BuildContext context) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                CircleAvatar(
                  radius: 28,
                  child: Text(e.simbolo, style: const TextStyle(fontSize: 20)),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        '${e.nombre} (${e.simbolo})',
                        style: const TextStyle(
                          fontSize: 18,
                          fontWeight: FontWeight.bold,
                        ),
                      ),
                      Text('Ficha del elemento seleccionado'),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(height: 12),
            _FilaFicha('Número atómico (Z)', '${e.numeroAtomico}'),
            _FilaFicha('Masa atómica', '${e.masa} u'),
            _FilaFicha('Grupo', e.textoGrupo),
            _FilaFicha('Periodo', '${e.periodo}'),
            _FilaFicha('Familia', e.familia),
            _FilaFicha('Bloque', e.bloque),
            _FilaFicha('Tipo', e.esMetal ? 'metal' : 'no metal'),
            _FilaFicha('Estado a 25 °C', e.estado),
            _FilaFicha('Electronegatividad', '${e.electronegatividad}'),
            _FilaFicha(
              'Valencias habituales',
              e.valencias.isEmpty ? '— (gas noble)' : e.valencias.join(', '),
            ),
            _FilaFicha('Protones / electrones', '${e.numeroAtomico}'),
          ],
        ),
      ),
    );
  }
}

class _FilaFicha extends StatelessWidget {
  const _FilaFicha(this.etiqueta, this.valor);

  final String etiqueta;
  final String valor;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 4),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(etiqueta, style: const TextStyle(color: Colors.grey)),
          Text(valor, style: const TextStyle(fontWeight: FontWeight.bold)),
        ],
      ),
    );
  }
}

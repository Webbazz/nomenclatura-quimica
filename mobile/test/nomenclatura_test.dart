import 'package:nomenclatura_quimica/elementos.dart';
import 'package:nomenclatura_quimica/funciones.dart';
import 'package:nomenclatura_quimica/nomenclatura.dart';
import 'package:test/test.dart';

Resultado nombrarStr(List<(String, int)> partes) {
  final entradas = partes
      .map((p) => Entrada(buscar(p.$1)!, p.$2))
      .toList(growable: false);
  return nombrar(entradas);
}

void main() {
  group('tabla periódica', () {
    test('118 elementos únicos, Z 1-118, H primero y Og último', () {
      expect(elementos.length, 118);
      expect(elementos.map((e) => e.simbolo).toSet().length, 118);
      expect(
        elementos.map((e) => e.numeroAtomico).toList(),
        List.generate(118, (i) => i + 1),
      );
      expect(elementos.first.simbolo, 'H');
      expect(elementos.last.simbolo, 'Og');
    });

    test('ficha del hierro', () {
      final fe = buscar('Fe')!;
      expect(fe.numeroAtomico, 26);
      expect(fe.masa, closeTo(55.845, 0.01));
      expect(fe.grupo, 8);
      expect(fe.periodo, 4);
      expect(fe.familia, 'metal de transición');
      expect(fe.bloque, 'd');
      expect(fe.estado, 'sólido');
    });

    test('ficha del oganesón', () {
      final og = buscar('Og')!;
      expect(og.numeroAtomico, 118);
      expect(og.grupo, 18);
      expect(og.periodo, 7);
      expect(og.familia, 'gas noble');
    });
  });

  group('óxidos y sales binarias', () {
    test('FeO óxido ferroso', () {
      final r = nombrarStr([('Fe', 2), ('O', 2)]);
      expect(r.formula, 'FeO');
      expect(r.tradicional, 'óxido ferroso');
      expect(r.stock, 'óxido de hierro(II)');
    });

    test('Fe2O3 óxido férrico', () {
      final r = nombrarStr([('Fe', 3), ('O', 2)]);
      expect(r.formula, 'Fe2O3');
      expect(r.tradicional, 'óxido férrico');
      expect(r.stock, 'óxido de hierro(III)');
    });

    test('NaCl sal común', () {
      final r = nombrarStr([('Na', 1), ('Cl', 1)]);
      expect(r.formula, 'NaCl');
      expect(r.tradicional, 'cloruro de sodio');
      expect(r.nombreComun, 'sal común');
    });

    test('H2O agua', () {
      final r = nombrarStr([('H', 1), ('O', 2)]);
      expect(r.formula, 'H2O');
      expect(r.nombreComun, 'agua');
    });

    test('TiO2 dióxido de titanio', () {
      final r = nombrarStr([('Ti', 4), ('O', 2)]);
      expect(r.formula, 'TiO2');
      expect(r.stock, 'óxido de titanio(IV)');
      expect(r.sistematica, 'dióxido de titanio');
    });

    test('OsO4 óxido de osmio(VIII)', () {
      final r = nombrarStr([('Os', 8), ('O', 2)]);
      expect(r.formula, 'OsO4');
      expect(r.stock, 'óxido de osmio(VIII)');
    });

    test('PCl3 sal binaria no metálica', () {
      final r = nombrarStr([('P', 3), ('Cl', 1)]);
      expect(r.formula, 'PCl3');
      expect(r.tradicional, 'cloruro de fósforo');
    });

    test('CaS sulfuro (no sulfururo)', () {
      final r = nombrarStr([('Ca', 2), ('S', 2)]);
      expect(r.formula, 'CaS');
      expect(r.tradicional, 'sulfuro de calcio');
    });
  });

  group('hidruros con nombre propio', () {
    test('NH3 amoniaco', () {
      final r = nombrarStr([('H', 1), ('N', 3)]);
      expect(r.formula, 'NH3');
      expect(r.nombreComun, 'amoniaco');
    });

    test('CH4 metano', () {
      final r = nombrarStr([('H', 1), ('C', 4)]);
      expect(r.formula, 'CH4');
      expect(r.nombreComun, 'metano');
    });

    test('PH3 fosfina', () {
      final r = nombrarStr([('H', 1), ('P', 3)]);
      expect(r.formula, 'PH3');
      expect(r.nombreComun, 'fosfina');
    });
  });

  group('hidróxidos, oxoácidos y oxisales', () {
    test('Ca(OH)2 hidróxido de calcio', () {
      final r = nombrarStr([('Ca', 2), ('O', 2), ('H', 1)]);
      expect(r.formula, 'Ca(OH)2');
      expect(r.tradicional, 'hidróxido de calcio');
    });

    test('H2SO4 ácido sulfúrico', () {
      final r = nombrarStr([('H', 1), ('S', 6), ('O', 2)]);
      expect(r.formula, 'H2SO4');
      expect(r.tradicional, 'ácido sulfúrico');
    });

    test('HNO3 ácido nítrico', () {
      final r = nombrarStr([('H', 1), ('N', 5), ('O', 2)]);
      expect(r.formula, 'HNO3');
      expect(r.tradicional, 'ácido nítrico');
    });

    test('HClO ácido hipocloroso', () {
      final r = nombrarStr([('H', 1), ('Cl', 1), ('O', 2)]);
      expect(r.formula, 'HClO');
      expect(r.tradicional, 'ácido hipocloroso');
    });

    test('NaNO3 nitrato de sodio', () {
      final r = nombrarStr([('Na', 1), ('N', 5), ('O', 2)]);
      expect(r.formula, 'NaNO3');
      expect(r.tradicional, 'nitrato de sodio');
    });

    test('Ca3(PO4)2 fosfato de calcio', () {
      final r = nombrarStr([('Ca', 2), ('P', 5), ('O', 2)]);
      expect(r.formula, 'Ca3(PO4)2');
      expect(r.tradicional, 'fosfato de calcio');
    });

    test('KClO4 perclorato de potasio', () {
      final r = nombrarStr([('K', 1), ('Cl', 7), ('O', 2)]);
      expect(r.formula, 'KClO4');
      expect(r.tradicional, 'perclorato de potasio');
    });
  });

  group('sales ácidas', () {
    test('NaHCO3 bicarbonato de sodio', () {
      final r = nombrarStr([('Na', 1), ('H', 1), ('C', 4), ('O', 2)]);
      expect(r.formula, 'NaHCO3');
      expect(r.tradicional, 'hidrogenocarbonato de sodio');
      expect(r.nombreComun, 'bicarbonato de sodio');
    });

    test('KHSO4 hidrogenosulfato de potasio', () {
      final r = nombrarStr([('K', 1), ('H', 1), ('S', 6), ('O', 2)]);
      expect(r.formula, 'KHSO4');
      expect(r.tradicional, 'hidrogenosulfato de potasio');
    });

    test('NaH2PO4 dihidrogenofosfato de sodio', () {
      final r = nombrarStr([('Na', 1), ('H', 1), ('P', 5), ('O', 2)]);
      expect(r.formula, 'NaH2PO4');
      expect(r.tradicional, 'dihidrogenofosfato de sodio');
    });

    test('Ca(HCO3)2 hidrogenocarbonato de calcio', () {
      final r = nombrarStr([('Ca', 2), ('H', 1), ('C', 4), ('O', 2)]);
      expect(r.formula, 'Ca(HCO3)2');
      expect(r.tradicional, 'hidrogenocarbonato de calcio');
    });

    test('NaHS hidrogenosulfuro de sodio', () {
      final r = nombrarStr([('Na', 1), ('H', 1), ('S', 2)]);
      expect(r.formula, 'NaHS');
      expect(r.tradicional, 'hidrogenosulfuro de sodio');
    });
  });

  group('funciones', () {
    test('las 11 funciones están en la lista', () {
      expect(funciones.length, 11);
      expect(funciones.any((f) => f.nombre == 'Sal ácida'), isTrue);
      expect(funciones.any((f) => f.nombre == 'Óxido metálico'), isTrue);
      expect(funciones.any((f) => f.nombre == 'Ácido oxoácido'), isTrue);
      // Cada ejemplo de función se puede nombrar sin error.
      for (final f in funciones) {
        final entradas = f.ejemplo
            .map((e) => Entrada(buscar(e.simbolo)!, e.valencia))
            .toList();
        expect(
          () => nombrar(entradas),
          returnsNormally,
          reason: 'ejemplo de ${f.nombre}',
        );
      }
    });
  });
}

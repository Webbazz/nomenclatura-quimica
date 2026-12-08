# Nomenclatura Química — App para Android e iOS (Flutter)

Un solo código en Flutter para Android y iOS. Es el mismo motor de la
app de Rust (`../src/`), portado a Dart: elige 2, 3 o 4 elementos con su
valencia y te da la fórmula, el nombre (tradicional, Stock y sistemática)
y la explicación paso a paso.

## Qué incluye

- **118 elementos** (H a Og) con su ficha completa: número atómico, masa,
  grupo, periodo, familia, bloque, tipo, estado a 25 °C,
  electronegatividad y valencias habituales.
  `lib/elementos.dart` no se escribió a mano: lo genera
  `tools/generar_elementos.py` desde `../src/elementos.rs` (también trae
  la tabla de 34 oxoácidos).
- **Las 11 funciones químicas**: óxidos metálicos y no metálicos,
  hidruros metálicos y no metálicos, hidrácidos, oxoácidos, hidróxidos,
  sales binarias metálicas y no metálicas, oxisales y sales ácidas.
  Cada una con su patrón, su regla y un botón **Probar** que carga el
  ejemplo en la calculadora.
- **Sales ácidas** (2-4 elementos): NaHCO₃ bicarbonato de sodio,
  KHSO₄, NaH₂PO₄, Ca(HCO₃)₂ y NaHS.
- **Nombres comunes**: agua (H₂O), sal común (NaCl), bicarbonato de
  sodio, amoniaco (NH₃), metano (CH₄) y fosfina (PH₃).
- **Buscador** de elementos por nombre, símbolo, número atómico o
  familia, y **ficha** del elemento seleccionado.
- Ejemplos predefinidos: Fe 3 O 2, Na 1 Cl 1, H 1 S 6 O 2,
  Ca 2 O 2 H 1 y Na 1 H 1 C 4 O 2.

Identificadores: Android `applicationId` e iOS `bundle id`
`com.roman.nomenclaturaquimica`.

## Cómo correrla

Necesitas el SDK de Flutter instalado en tu PC o Mac
(https://docs.flutter.dev/get-started/install).

```bash
cd mobile
flutter pub get
flutter run
```

- **Android**: con un teléfono conectado por USB (con depuración USB
  activada) o con un emulador abierto, `flutter run` la instala y la
  abre. También: `flutter run -d chrome` para probarla en el navegador.
- **iOS**: solo en una **Mac con Xcode**. Con el simulador abierto:
  `flutter run`. En un iPhone físico hace falta una cuenta de
  desarrollador de Apple para firmar la app.
- **Pruebas de la lógica** (sin teléfono ni emulador):
  `flutter test` (o `dart test` con el SDK de Dart).

## Publicar en las tiendas

- **Google Play**: hace falta una cuenta de desarrollador de Google
  Play (pago único), firmar el APK/AAB de release
  (`flutter build appbundle`) y subirlo en Play Console.
- **App Store**: hace falta una cuenta del Apple Developer Program
  (suscripción anual) y una **Mac con Xcode** para compilar y subir
  (`flutter build ipa`).

## Qué se verificó en la VM (2026-12-07)

- `tools/generar_elementos.py`: **118 elementos únicos, Z 1–118 en
  orden**, H primero y Og último, y 34 oxoácidos con central y valencia
  válidos.
- `dart analyze` sobre `lib/nomenclatura.dart`, `lib/elementos.dart` y
  `lib/funciones.dart`: **sin errores ni advertencias** (Dart SDK
  3.14.2, instalado solo para verificar; Flutter no está en la VM).
- `dart test`: **27 de 27 pruebas pasan** (óxidos, sales, hidruros,
  hidróxidos, oxoácidos, oxisales, sales ácidas y las 11 funciones).
- Comparación directa Dart contra el Rust original en **27 casos**
  (fórmula, tradicional, Stock y nombre común): **27/27 coinciden
  exactamente**.

## Qué NO se pudo verificar aquí (queda pendiente en PC/Mac)

- `flutter pub get`, `flutter run` ni `flutter build`: **no hay
  Flutter SDK en esta VM**, solo el Dart SDK para la lógica.
- `lib/main.dart` (la interfaz) no se pudo analizar completa: sin el
  SDK de Flutter todos sus errores son del tipo "no existe
  `package:flutter`" (clases de Flutter no resueltas). Su sintaxis
  Dart es válida (`dart format` la deja formateada), pero la primera
  compilación real debe hacerse en PC con Flutter instalado.
- Los archivos `android/` e `ios/` se escribieron a mano con la
  estructura estándar de Flutter (AndroidManifest, build.gradle,
  MainActivity, Info.plist, AppDelegate, project.pbxproj, iconos).
  No se compilaron: en PC, si algo falta, `flutter create .` dentro
  de `mobile/` regenera las carpetas nativas sin tocar `lib/`.
- El icono es un placeholder sencillo (círculo blanco con "NQ" sobre
  teal). Se puede reemplazar por el icono final cuando quieras.

## Diferencia intencionada con el Rust

Los hidruros volátiles con nombre propio se escriben en la forma
convencional: **NH₃** (no H₃N), **CH₄** (no H₄C) y **PH₃** (no H₃P).
Todo lo demás es idéntico al Rust, comprobado caso por caso.

# Generador de Números Premios

## Aplicación para crear sorteos

Aplicación de escritorio en **Rust** (egui/eframe) para organizar sorteos:
extrae premios al azar de una numeración y los guarda en el Escritorio.

Binario **universal** (Apple Silicon + Intel), sin dependencias externas.

## Cómo funciona

1. **Primera vez**: indicas el **Número inicial** y el **Número final** del
   sorteo (p. ej. 1 y 1000). La app crea la numeración completa en el
   Escritorio (`numeracion.txt`), con ceros a la izquierda según la anchura
   del número final (1 → `0001`).
2. **Cantidad de premios a extraer**: cuántos premios quieres sacar. Si la
   dejas vacía, solo se crea/actualiza la lista principal sin extraer nada.
3. **Desordenar lista** (opcional): guarda la numeración restante en orden
   aleatorio.
4. **Desordenar premios** (opcional): los premios se guardan desordenados;
   si no, se ordenan de menor a mayor.
5. **Generar Listas**: la app extrae los premios al azar **sin repetición**,
   los quita de la numeración y muestra un resumen con la lista generada.
6. **Sacar más premios**: como la numeración se queda en el Escritorio,
   puedes abrir la app de nuevo y seguir extrayendo premios de la misma
   lista — cada extracción descarta los números ya premiados. Ya no se pide
   el inicio/fin del sorteo (la lista existe) ni la opción "Desordenar
   lista".

## Archivos generados (en el Escritorio)

| Archivo | Contenido |
|---|---|
| `numeracion.txt` | La numeración del sorteo **sin** los números ya premiados |
| `<cantidad>_premios_ordenado.txt` | Los premios extraídos, ordenados |
| `<cantidad>_premios_desordenado.txt` | Los premios extraídos, desordenados |

Si pides más premios de los que quedan en la numeración, la app avisa con
«No hay suficientes números en la numeración.» y no modifica nada.

## Instalación

1. Descarga el DMG de la sección [Releases](https://github.com/japr99/Numeros_y_premios/releases)
   y ábrelo.
2. Arrastra **Generador de Números Premios** a **Aplicaciones** (o a donde
   quieras).
3. La app está firmada ad-hoc; si macOS la bloquea la primera vez, clic
   derecho → **Abrir**, o `xattr -cr "/Applications/Generador de Numeros Premios.app"`.

## Interfaz

- El tema (claro/oscuro) sigue el sistema; el botón **Tema: …** fuerza día
  o noche solo durante la sesión.
- El botón **Letra: …** agranda toda la interfaz (normal → grande → extra
  grande) durante la sesión.

## Compilar desde el código

```sh
./build_app.sh   # binario universal + bundle .app + firma ad-hoc
./crear_dmg.sh   # DMG con acceso directo a Aplicaciones
cargo test       # tests de la lógica de extracción
```

---

JAPR 2027 - v1.1 · Port a Rust de la app original «Generador de Números
Premios» (Python/tkinter, JAPR 2023-v1.0), con el mismo comportamiento y
el diseño de las demás apps de la serie (ScaleTools, Cortar PDF 2027).

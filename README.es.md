<div align="center">

[English](README.md) | **Español**

<img src="assets/tagger.ico" alt="Icono de Tagger" width="72">

# Tagger

### Una etiqueta de texto flotante y nota adhesiva siempre visible para Windows

Escribe un recordatorio, tu tarea actual o tu objetivo de foco y mantenlo **fijo encima de todas las ventanas**: navegadores, editores, terminales y juegos en ventana. Transparente, se arrastra a donde quieras y se lee sobre cualquier fondo. Un solo `.exe` de ~690 KB, sin instalador ni dependencias.

![Rust](https://img.shields.io/badge/Rust-1.88-f74c00?style=for-the-badge&logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4?style=for-the-badge&logo=windows11&logoColor=white)
![Tamaño](https://img.shields.io/badge/ejecutable-~690%20KB-22c55e?style=for-the-badge)
![RAM](https://img.shields.io/badge/RAM-~7%20MB-eab308?style=for-the-badge)
![Portable](https://img.shields.io/badge/instalaci%C3%B3n-un%20solo%20.exe-06b6d4?style=for-the-badge)
![Licencia MIT](https://img.shields.io/badge/licencia-MIT-8b5cf6?style=for-the-badge)

<br>

<img src="docs/hero.png" alt="Etiqueta flotante Tagger para Windows: en reposo, con el cursor encima y el asa de arrastre, editando el texto y en modo compacto" width="900">

</div>

<br>

## Qué es Tagger

`Tagger` es una **nota siempre visible y mínima para Windows 10 y 11**: una pequeña etiqueta de texto flotante que colocas donde quieras en la pantalla. Úsala como **nota adhesiva que se queda encima**, como **recordatorio de foco** («Trabajo profundo · 90 min»), como **etiqueta de la tarea** mientras programas, como **línea de estado** en grabaciones de pantalla o como **texto superpuesto** en tus directos.

Está escrita en Rust con Win32 puro y lo dibuja todo ella misma: texto con suavizado, botones de [Heroicons](https://heroicons.com), degradados y resaltado al pasar el cursor. No roba el foco, no aparece en la barra de tareas ni en <kbd>Alt</kbd> + <kbd>Tab</kbd>, y recuerda tu texto, posición y estilo entre sesiones.

> **¿Buscas** una nota adhesiva que se quede encima de las demás ventanas? ¿Un texto transparente sobre el escritorio? ¿Un recordatorio flotante que se cierra desde la terminal? Es justo esto.

## Funciones

| | |
|---|---|
| **Siempre encima** | Se mantiene sobre las demás ventanas y reafirma su posición cada 2 segundos, aunque otra app también se ponga al frente. |
| **Se edita en el sitio** | Haz clic en el texto y escribe. <kbd>Enter</kbd> guarda, <kbd>Esc</kbd> cancela, <kbd>Ctrl</kbd> + <kbd>V</kbd> pega. |
| **Se ajusta al texto** | La etiqueta crece y encoge con lo que escribes, desde el centro, hasta 640 px. |
| **Modo compacto** | Oculta la fila de botones y deja solo el texto. Vuelve con <kbd>Ctrl</kbd> + <kbd>S</kbd>. |
| **7 degradados de color** | Naranja, cian, verde, morado, rosa, amarillo y blanco, legibles sobre fondos oscuros y claros. |
| **Hasta 10 fuentes** | Montserrat, Poppins, Bahnschrift, Segoe UI, Segoe UI Black, Inter Tight, Roboto, Space Mono, Georgia y Arial (las que tengas instaladas). |
| **Transparencia ajustable** | Atenúa el fondo del 100 % al 0 % y deja solo el texto con su contorno. |
| **Tamaño de letra ajustable** | De 12 a 48 px; la altura de la etiqueta se adapta. |
| **Se arrastra desde cualquier punto** | Al pasar el cursor aparece un asa de color y el cursor de mover. |
| **Lo recuerda todo** | Texto, posición, color, fuente, tamaño, opacidad y modo se restauran al abrirla. |
| **No roba el foco** | Hacer clic en ella no te saca de la app en la que estás trabajando. |
| **Ligera** | Ejecutable de ~690 KB, ~7 MB de RAM, sin servicios en segundo plano. |

## Uso

```bash
tagger          # abre la etiqueta
tagger off      # la cierra desde cualquier terminal (también: close, exit, stop)
```

### Botones

| Botón | Acción |
|:---:|---|
| ✎ / ✓ | **Editar** el texto; mientras editas pasa a **confirmar**. |
| 🗑 | **Borrar** el texto. |
| Paleta | **Elegir color** en la fila de degradados. |
| T | **Siguiente fuente**. |
| ◐ | **Opacidad**: 100 → 75 → 50 → 25 → 0 %. |
| Aa | **Tamaño de letra**: 16 → 20 → 24 → 32 → 40 px. |
| Ojo | **Ocultar el menú** (modo compacto). |
| ✕ | **Cerrar**. |

### Ratón y teclado

| Atajo | Acción |
|---|---|
| Rueda del ratón sobre la etiqueta | Opacidad del fondo ±10 %. |
| <kbd>Ctrl</kbd> + rueda | Tamaño de letra ±2 px (de 12 a 48). |
| <kbd>Ctrl</kbd> + <kbd>S</kbd> | Vuelve a mostrar el menú tras ocultarlo. |
| <kbd>Ctrl</kbd> + <kbd>X</kbd> | Cierra Tagger. |
| <kbd>Enter</kbd> / <kbd>Esc</kbd> | Guardar / cancelar al editar. |
| <kbd>←</kbd> <kbd>→</kbd> <kbd>Inicio</kbd> <kbd>Fin</kbd> <kbd>Supr</kbd> | Moverse y borrar al editar. |

<kbd>Ctrl</kbd> + <kbd>S</kbd> y <kbd>Ctrl</kbd> + <kbd>X</kbd> solo funcionan **con el cursor encima de la etiqueta**, así siguen siendo *Guardar* y *Cortar* en todas las demás apps. Cada etiqueta admite hasta 60 caracteres.

## Colores

<div align="center">
<img src="docs/colors.png" alt="Los siete degradados de color de Tagger sobre un escritorio oscuro y uno claro" width="900">
</div>

| Color | Degradado |
|---|---|
| Naranja *(por defecto)* | `#FDA850` → `#F97316` |
| Cian | `#67E8F9` → `#06B6D4` |
| Verde | `#86EFAC` → `#22C55E` |
| Morado | `#C084FC` → `#9333EA` |
| Rosa | `#F472B6` → `#E11D48` |
| Amarillo | `#FDE047` → `#EAB308` |
| Blanco | `#FFFFFF` → `#CBD5E1` |

## Fuentes

<div align="center">
<img src="docs/fonts.png" alt="Las fuentes que puede usar Tagger: Montserrat, Poppins, Bahnschrift, Segoe UI, Segoe UI Black, Inter Tight, Roboto, Space Mono, Georgia y Arial" width="560">
</div>

Bahnschrift, Segoe UI, Georgia y Arial vienen con Windows. Montserrat, Poppins, Inter Tight, Roboto y Space Mono se usan **si están instaladas** (son gratis en [Google Fonts](https://fonts.google.com)); las que falten se saltan. Añadir otra es una sola línea en [`src/fonts.rs`](src/fonts.rs).

## Transparencia

<div align="center">
<img src="docs/opacity.png" alt="La misma etiqueta con el fondo al 100, 50 y 0 por ciento sobre un fondo de rayas" width="900">
</div>

De izquierda a derecha: fondo al 100 %, 50 % y 0 %. El texto conserva su contorno oscuro, así que se lee incluso sin fondo. Una etiqueta muy transparente reaparece en parte al pasar el cursor, para que siempre puedas encontrarla y agarrarla.

## Se ajusta al texto

<div align="center">
<img src="docs/width.png" alt="El ancho de la etiqueta se adapta a textos cortos y largos" width="560">
</div>

## Instalación

**Ya compilado:** copia `tagger.exe` en cualquier carpeta de tu `PATH` y escribe `tagger` en cualquier terminal, o haz doble clic en él.

**Desde el código** (necesitas [Rust](https://rustup.rs) y las herramientas de compilación de C++ de Visual Studio):

```bash
cargo build --release
```

El binario queda en `target/release/tagger.exe`, con su icono incluido. Cierra Tagger antes de recompilar: Windows no sobrescribe un `.exe` que está en uso.

Los ajustes se guardan en `%LOCALAPPDATA%\Tagger\settings.conf`. Borra ese archivo para empezar de cero.

## Cómo funciona

Sin framework de interfaz: una ventana Win32 y un renderizador propio.

```
src/
├── main.rs        # Punto de entrada: `tagger` abre, `tagger off` cierra
├── window.rs      # Ventana por capas, ratón, teclado, edición, atajos, tamaño
├── renderer.rs    # Dibujo con suavizado: texto, cursor, botones, selector, asa
├── layout.rs      # Tamaños según el texto y la fuente, botones, zonas de clic
├── fonts.rs       # La lista de fuentes y cuáles están instaladas
├── palette.rs     # Los siete degradados de color
├── settings.rs    # Guarda y carga texto, posición y estilo
└── icons.rs       # Trazados SVG de Heroicons convertidos a vectores
examples/
├── gallery.rs     # Genera las imágenes de este README con el mismo renderizador
└── make_icon.rs   # Genera assets/tagger.ico
build.rs           # Incrusta el icono en tagger.exe
```

- **Ventana:** `WS_EX_LAYERED` con `UpdateLayeredWindow` para transparencia real por píxel, `WS_EX_NOACTIVATE` para no robar el foco (se quita solo mientras escribes) y `WS_EX_TOOLWINDOW` para no aparecer en la barra de tareas.
- **Dibujo:** [`tiny-skia`](https://crates.io/crates/tiny-skia) rasteriza con suavizado; [`ttf-parser`](https://crates.io/crates/ttf-parser) lee los contornos de las letras directamente de los archivos de fuente, incluidas las fuentes variables a peso 600.
- **Iconos:** [`svgtypes`](https://crates.io/crates/svgtypes) convierte los trazados SVG de Heroicons en curvas.
- **Atajos:** se registran con `RegisterHotKey` solo mientras el puntero está sobre la etiqueta y se liberan al salir.

### Regenerar las imágenes y el icono

```bash
cargo run --release --example gallery      # regenera docs/*.png
cargo run --release --example make_icon    # regenera assets/tagger.ico
```

## Preguntas frecuentes

**¿Cómo mantengo una nota siempre encima de las demás ventanas en Windows 10 u 11?**
Ejecuta `tagger`, haz clic en el texto y escribe. La etiqueta se queda encima de las ventanas normales hasta que la cierres.

**¿Hay una nota adhesiva transparente para el escritorio?**
Sí. Baja la opacidad al 0 % y en pantalla queda solo el texto con su contorno.

**¿Sirve como texto superpuesto para directos o grabaciones?**
Sí. Se dibuja sobre el escritorio como cualquier otra ventana, así que la captura de pantalla de OBS la recoge.

**¿Se controla desde la línea de comandos?**
Sí: `tagger` la abre y `tagger off` la cierra, desde PowerShell, `cmd` o Windows Terminal.

**¿Funciona sobre juegos a pantalla completa?**
Se queda encima de ventanas normales y sin bordes, pero **no** sobre juegos en pantalla completa exclusiva.

**¿Instala algo o se queda en segundo plano?**
No. Es un único `.exe` portable que solo funciona mientras la etiqueta está abierta.

## Limitaciones

- Solo Windows (usa la API Win32 directamente).
- Se queda encima de ventanas normales, pero no de juegos en pantalla completa exclusiva.
- Una etiqueta por instancia; abrirla dos veces no hace nada la segunda vez.
- Una sola línea de texto, hasta 60 caracteres.

## Licencia

Publicado bajo la [licencia MIT](LICENSE): libre para usar, copiar, modificar y distribuir siempre que se conserve el aviso de copyright.

## Créditos

Iconos de [Heroicons](https://heroicons.com), de Tailwind Labs, con licencia MIT. Proyecto hermano de [cron](https://github.com/userlg/cron), un cronómetro flotante con el mismo diseño.

<br>

## Palabras clave

`nota adhesiva` · `siempre visible` · `siempre encima` · `nota flotante` · `nota de escritorio` · `texto superpuesto` · `recordatorio` · `etiqueta de tarea` · `ventana transparente` · `widget de escritorio` · `overlay para directos` · `Windows 10` · `Windows 11` · `Win32` · `Rust` · `ligero` · `portable` · `productividad`

<sub>#notaadhesiva #siempreencima #overlay #notasdeescritorio #ventanaflotante #windows #windows11 #win32 #rust #rustlang #widget #productividad #foco #recordatorio #ligero #portable #codigoabierto #heroicons</sub>

# PROJECT CONTEXT: Tagger - Floating Desktop Text Label / Note Overlay in Rust

## 1. Visión General del Proyecto
- **Nombre Oficial**: **Tagger**
- **Propósito**: Aplicación de escritorio ultra-ligera, moderna y eficiente escrita en **Rust** para Windows 10/11.
- **Función Principal**: Etiqueta flotante (*Floating Always-On-Top Text Label / Sticker*) donde el usuario puede redactar/editar texto arbitrario en pantalla (recordatorio, tarea actual, nota de foco, status) que se mantiene siempre visible por encima de cualquier ventana, navegador o terminal.
- **Inspiración y Proyecto Base**: Arquitectura basada en `cron` (`D:\Projects\RUST\cron`), replicando su filosofía de cero frameworks pesados (sin Electron, sin WebViews), binario único nativo, portabilidad y bajo consumo de memoria/CPU.
- **Directorio Raíz**: `D:\Projects\RUST\Tagger`

## 2. Arquitectura Técnica de Referencia
- **Sistema de Ventanas Win32 (`windows-sys`)**:
  - `WS_EX_LAYERED`: Ventana por capas con `UpdateLayeredWindow` para transparencia real por píxel (alpha blending BGRA de 32 bits).
  - `WS_EX_TOPMOST`: Siempre al frente, con reaseguramiento periódico (`SetWindowPos(HWND_TOPMOST, ...)` cada 2 segundos).
  - `WS_EX_NOACTIVATE`: No roba el foco de la ventana activa al interactuar normalmente (arrastrar, cambiar temas).
  - `WS_EX_TOOLWINDOW`: Sin icono en la barra de tareas y oculta de la lista de `Alt + Tab`.
  - Subsystem `#![windows_subsystem = "windows"]` para evitar consolas negras emergentes.
- **Motor de Renderizado 2D (`tiny-skia` + `ttf-parser`)**:
  - Rasterización 2D acelerada por software con anti-aliasing impecable.
  - Carga directa de fuentes del sistema (lista en `src/fonts.rs`: Montserrat, Poppins, Bahnschrift, Segoe, Inter Tight, Roboto, Space Mono, Georgia, Arial; se omiten las no instaladas) y extracción vectorial de glyphs.
  - Soporte de renderizado vectorial de iconos.
  - Principios Apple HIG / Emil Kowalski: squircles redondeados, bordes especulares de 1px, translucidez acrílica y paletas de contraste calibradas.
- **Interacción y UX**:
  - Arrastre nativo fluido desde cualquier parte del cuerpo de la ventana (`WM_NCLBUTTONDOWN` con `HTCAPTION`).
  - Edición directa de texto: modo visualización y modo edición (cursor parpadeante, soporte de portapapeles con `Ctrl+V`, borrado con `Backspace`, confirmación con `Enter` / pérdida de foco).
  - Fila inferior de botones: editar, limpiar, paleta, fuente (cicla las instaladas), opacidad (100→75→50→25→0), tamaño de letra (16/20/24/32/40), ocultar menú, cerrar.
  - Rueda del ratón: opacidad del fondo ±10 %. Ctrl+rueda: tamaño de letra ±2 px (12–48).
  - Ancho dinámico: la etiqueta se ajusta al ancho del texto (crece/encoge desde su centro); la altura sigue al tamaño de letra.
  - Modo compacto (botón ocultar menú): solo el texto, todo el cuerpo arrastrable. Vuelve con Ctrl+S, que solo se registra mientras el cursor está encima para no robar "Guardar" a otras apps.
  - Ctrl+X cierra Tagger, también solo con el cursor encima (no roba "Cortar").
  - Hover: asa de color arriba, cursor de mover / texto / mano según zona, y el fondo reaparece al 40 % mínimo si está muy transparente.
  - Persistencia de texto y preferencias del usuario en `%LOCALAPPDATA%\Tagger\settings.conf` (formato `clave=valor`).
  - Instancia única controlada vía Mutex Win32 (`Local\KikeTagger`).
  - Control por CLI (`tagger off` para cierre remoto desde terminal).
- **Icono de la app**: `assets/tagger.ico` (etiqueta naranja con "T" cursiva Georgia Bold Italic sobre cuadrado oscuro), generado con `cargo run --example make_icon` e incrustado en `tagger.exe` por `build.rs` (`embed-resource`, solo en compilación, usa `rc.exe` del Windows SDK).

## 3. Estado Actual del Proyecto
- **Fase**: Fase 2 - Núcleo implementado; validación de uso en vivo.
- **Hitos Completados**:
  - [x] Fase 0: Análisis de requerimientos del video de OBS y auditoría de `cron`.
  - [x] Selección e instauración oficial del nombre **Tagger**.
  - [x] Fase 1: `Cargo.toml` optimizado y módulos `main`, `palette`, `settings`, `layout`, `icons`, `renderer`, `window`.
  - [x] Compilación release sin advertencias (~650 KB).
  - [x] Fuentes, opacidad, tamaño de letra, ancho dinámico, modo compacto con Ctrl+S y hover de arrastre (2026-11-17).
  - [x] Corrección de entrada de ratón, foco de teclado al editar, guardado de posición y lectura segura del portapapeles (2026-11-17).
- **Próximos Hitos**:
  1. Prueba en vivo: editar, pegar, cambiar paleta, arrastrar, `tagger off`.
  2. (Hecho 2026-12-15) README EN/ES con capturas generadas por `examples/gallery.rs` y licencia MIT.
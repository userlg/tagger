# PROJECT CONTEXT: Floating Desktop Label / Tagger Overlay in Rust

## 1. Visión General del Proyecto
- **Propósito**: Aplicación de escritorio ultra-ligera, moderna y eficiente escrita en **Rust** para Windows 10/11.
- **Función Principal**: Etiqueta flotante (*Floating Always-On-Top Text Label / Sticker*) donde el usuario puede redactar/editar un texto arbitrario en pantalla (recordatorio, tarea actual, nota de foco, status) que se mantiene siempre visible por encima de cualquier ventana, navegador o terminal.
- **Inspiración y Proyecto Base**: Arquitectura basada en `cron` (`D:\Projects\RUST\cron`), replicando su filosofía de cero frameworks pesados, binario único nativo, portabilidad y bajo consumo de memoria/CPU.

## 2. Arquitectura Técnica de Referencia (`cron`)
- **Sistema de Ventanas Win32**:
  - `WS_EX_LAYERED`: Ventana por capas con `UpdateLayeredWindow` para transparencia real por píxel (alpha blending BGRA de 32 bits).
  - `WS_EX_TOPMOST`: Siempre al frente, con reaseguramiento periódico (`SetWindowPos(HWND_TOPMOST, ...)` cada 2 segundos).
  - `WS_EX_NOACTIVATE`: No roba el foco de la ventana activa al hacer clic o interactuar.
  - `WS_EX_TOOLWINDOW`: Sin icono en la barra de tareas y oculta de la lista de `Alt + Tab`.
  - Subsystem `#![windows_subsystem = "windows"]` para evitar consolas negras emergentes.
- **Motor de Renderizado 2D**:
  - `tiny-skia`: Rasterización 2D acelerada por software con anti-aliasing impecable.
  - `ttf-parser`: Carga directa de fuentes del sistema (*Segoe UI Semibold*, *Arial*, etc.) y extracción vectorial de glyphs.
  - `svgtypes`: Renderizado vectorial de iconos.
- **Interacción y UX**:
  - Arrastre nativo fluido desde cualquier parte del cuerpo de la ventana (`WM_NCLBUTTONDOWN` con `HTCAPTION`).
  - Fila inferior de botones de control: selector de paleta de colores/gradientes, edición/reset, cierre.
  - Persistencia de preferencias del usuario en `%LOCALAPPDATA%`.
  - Instancia única controlada vía Mutex Win32 (`Local\...`).
  - Control por CLI (`<app> off` para cierre remoto desde terminal).

## 3. Estado Actual del Proyecto
- **Fase**: Fase 0 - Análisis de requerimientos del video de OBS y selección de identidad / naming.
- **Directorio de Trabajo**: `D:\Projects\RUST\App`
- **Próximos Hitos**:
  1. Aprobación del nombre oficial por parte del usuario.
  2. Inicialización del proyecto Cargo con estructura modular y dependencias modernas.
  3. Implementación del renderer con soporte para texto dinámico/editable.
  4. Controles interactivos y persistencia.

# AUDIT LOG: Registro Universal de Decisiones y Eventos

## [2026-12-15] - README con capturas, SEO y licencia MIT

- **README.md (EN) y README.es.md (ES)** con la misma estructura que `cron`: qué es, funciones, uso, atajos, colores, fuentes, transparencia, instalación, cómo funciona, FAQ, limitaciones y palabras clave orientadas a búsquedas ("sticky note always on top", "text overlay", "floating note").
- **Capturas**: `examples/gallery.rs` usa el renderer real (`#[path]` a los módulos de `src/`) sobre fondos de degradado sintéticos, sin el escritorio del usuario. Genera `docs/hero.png`, `colors.png`, `fonts.png`, `opacity.png` y `width.png`.
- **Fuentes no incluidas en Windows** (Montserrat, Poppins, Inter Tight, Roboto, Space Mono) se documentan como "si están instaladas".
- **LICENSE**: MIT, mismo titular que `cron`.

---
## [2026-11-17] - Icono de la aplicación

- **Diseño**: etiqueta naranja (degradado de la paleta por defecto) con agujero y una "T" cursiva marfil (#FFF3DF, Georgia Bold Italic) con sombra sutil, sobre cuadrado redondeado oscuro. A 16 px se omite el agujero para que la letra respire.
- **Consulta a Codex CLI** (`codex exec` solo lectura): recomendó serif cursiva caligráfica (Georgia Bold Italic por legibilidad frente a Segoe Script/Gabriola), marfil sobre naranja, letra al 45–55 % del alto de la etiqueta, centrada algo a la derecha, sin rotar, sombra sutil y quitar el agujero en tamaños pequeños. Se aplicó todo.
- **Generación**: `examples/make_icon.rs` dibuja con tiny-skia y escribe `assets/tagger.ico` con 7 tamaños (16–256) en PNG. Se ejecuta a mano solo si cambia el diseño.
- **Incrustación**: `build.rs` + `assets/tagger.rc` con `embed-resource` (dependencia solo de build). Si no hay compilador de recursos, la build sigue sin icono.
- **Verificación**: icono extraído del exe compilado; el binario pasa de ~647 KB a ~685 KB.

---
## [2026-11-17] - Atajo Ctrl+X e icono de ocultar

- **Ctrl+X cierra Tagger**. Igual que Ctrl+S, se registra solo con el cursor encima; global rompería "Cortar" en todas las apps. Los dos atajos se gestionan en `sync_hotkeys()`.
- **Icono de ocultar menú**: Heroicons "eye-slash" en lugar del chevron.
- **Verificación**: compila sin advertencias. Atajos pendientes de prueba manual.

---
## [2026-11-17] - Personalización: fuentes, opacidad, tamaño, ancho dinámico y modo compacto

- **Modo compacto**: botón "ocultar menú" deja solo el texto. Se restaura con Ctrl+S. **Decisión**: el atajo se registra solo con el cursor sobre la etiqueta; un Ctrl+S global rompería "Guardar" en todas las apps.
- **Hover de arrastre**: los tres puntos superiores pasan a un asa de color; cursor SIZEALL en zonas arrastrables, IBEAM en el texto, HAND en botones.
- **Fuentes**: `src/fonts.rs` con lista ordenada; el botón cicla entre las instaladas y se guarda por nombre (`font=`).
- **Opacidad**: solo del fondo (el texto siempre nítido); botón en pasos de 25 %, rueda en pasos de 10 %. Al pasar el cursor el fondo sube al 40 % mínimo para poder encontrarla.
- **Tamaño de letra**: botón cicla 16/20/24/32/40; Ctrl+rueda ±2 px entre 12 y 48. La altura de la etiqueta se escala con la letra.
- **Ancho dinámico**: la ventana mide el texto y se ajusta (mín. la fila de botones, o 72 px en compacto; máx. 640 px). Crece desde el centro. Solo se reduce la letra si se alcanza el máximo.
- **Verificación**: compila sin advertencias; arranque probado (6,9 MB RAM), cierre con `tagger off` y persistencia de ajustes OK. Interacción visual pendiente de prueba manual.

---
## [2026-11-17] - Fase 2: Revisión del contexto contra el código y correcciones

### 1. Discrepancias encontradas y resueltas
- **Coordenadas del ratón**: `WM_MOUSEMOVE` y `WM_LBUTTONDOWN` aplicaban `ScreenToClient` a coordenadas que ya son de cliente; todo clic caía en "arrastrar" y no se podía editar ni usar botones. Ahora se usan tal cual (igual que `cron`).
- **Foco de teclado**: con `WS_EX_NOACTIVATE` la ventana podía no recibir teclas. Se quita el estilo al entrar en edición y se restaura al salir.
- **Guardado de posición**: se escribía a disco en cada `WM_MOVE` (cada píxel del arrastre). Ahora se guarda una vez en `WM_EXITSIZEMOVE`.
- **Cursor de texto**: los caracteres sin glifo se saltaban y descuadraban el cursor. Ahora usan `.notdef`.
- **Portapapeles**: la búsqueda del cero final no tenía límite; se acota con `GlobalSize`.
- **Documentación**: el contexto decía `settings.json` y mutex `Local\TaggerSingleInstance`; el código usa `settings.conf` y `Local\KikeTagger`. Se alinea el documento con el código.

### 2. Tipografía
- **Decisión**: Montserrat variable a peso 600 (SemiBold), leída de `%LOCALAPPDATA%\Microsoft\Windows\Fonts`. Respaldo: Segoe UI Semibold.
- **Por qué no embebida**: mantiene el binario pequeño y evita redistribuir la fuente con su licencia OFL. Embeberla con `include_bytes!` sigue siendo una opción si se quiere el mismo aspecto en otros equipos.

### 3. Skills
- `modern-web-guidance` no aplica: Tagger es Win32 nativo sin HTML/CSS/JS. Se usó `rust-pro` para revisar unsafe/FFI.

---
## [2026-11-15] - Hito: Confirmación Oficial del Nombre "Tagger" y Transición a Fase 1

### 1. Decisión de Identidad
- **Nombre Seleccionado**: **Tagger**.
- **Justificación**: Representa con exactitud y concisión la función del producto: etiquetar, colocar *tags*, notas de foco o recordatorios visibles en cualquier espacio del escritorio mientras se trabaja.
- **Ruta de Trabajo Definitiva**: `D:\Projects\RUST\Tagger`.

### 2. Actualización de Contexto y Alcance Técnico
- **Transición de Fase**: Se cierra Fase 0 (Naming & Discovery) y se apertura **Fase 1 (Inicialización de Crate y Arquitectura Base)**.
- **Diferenciación Técnica vs. `cron`**:
  - Mientras `cron` renderiza números pre-renderizados en un loop de cronómetro de alta frecuencia, **Tagger** requiere:
    1. Renderizado de cadenas de texto arbitrarias (glifos dinámicos en tiempo de ejecución con `ttf-parser`).
    2. Manejo de estado de edición (`is_editing`, `cursor_pos`, `blink_timer`).
    3. Captura de eventos de teclado Win32 (`WM_CHAR`, `WM_KEYDOWN` para Backspace, Enter, Esc, Ctrl+V, flechas).
    4. Persistencia del contenido del tag en disco (`%LOCALAPPDATA%\Tagger\settings.json`) para restaurarlo en cada inicio.
- **Reglas Aplicadas**:
  - `optimizador-prompts-maestro`: Estructuración C-O-R-E para la fase de implementación.
  - `rust-performance-expert`: `Cargo.toml` con LTO agresivo, strip de símbolos, panic abort y bajo footprint en memoria (< 10 MB RAM).
  - `design-engineering-apple-hig`: Microinteracciones visuales fluidas, paletas con alto contraste y curvatura squircle.

---

## [2026-11-15] - Hito Inicial: Análisis de Video de Instrucciones y Auditoría de `cron`

### 1. Instrucciones del Usuario (Video OBS `d:\OBS\2026-11-15_11-39-48.mkv`)
- El usuario presentó el funcionamiento de `cron` (`D:\Projects\RUST\cron`), destacando sus virtudes:
  - Ventana flotante *always-on-top* por encima de navegadores, editores y terminales.
  - Fondo transparente (alpha per-pixel), sin bordes.
  - Arrastrable desde cualquier punto de la superficie.
  - Paleta de colores intercambiable y persistente.
  - Botones de acción integrados.
- Especificó que el nuevo proyecto en Rust tendrá la misma mecánica visual y de interacción, pero **en lugar de un cronómetro, será una etiqueta/sticker de texto** ("donde se puede escribir un texto y ya está").
- Solicitó consultar con Codex para generar una lista con los 10 mejores nombres estilo `Tagger`, `Label` o combinados/alternativas de alto impacto.

### 2. Auditoría Técnica de la Arquitectura de `cron`
- Verificamos `D:\Projects\RUST\cron`:
  - `Cargo.toml`: Dependencias limpias (`tiny-skia 0.11`, `ttf-parser 0.25`, `svgtypes 0.15`, `windows-sys 0.59`).
  - `window.rs`: Gestión Win32 con `WS_EX_LAYERED`, `WS_EX_TOPMOST`, `WS_EX_NOACTIVATE`, `WS_EX_TOOLWINDOW`, arrastre nativo vía `WM_NCLBUTTONDOWN (HTCAPTION)`.
  - `renderer.rs`: Renderizado 2D manual de glifos y bezier curves sin WebViews ni frameworks pesados (binario de ~650 KB).

### 3. Diagnóstico de Codex CLI
- Se ejecutó `codex doctor` y prueba de ejecución no interactiva.
- **Incidencia detectada**: El backend de ChatGPT (`chatgpt.com/backend-api/`) rechazó la conexión con `HTTP 403 Forbidden` a nivel Cloudflare desde la IP local (Ray ID: `a5af687739f27454-MIA`), impidiendo la respuesta de Codex CLI por bloqueo externo / CAPTCHA anti-bot de Cloudflare.
- **Acción tomada**: Siguiendo las directrices de seguridad (no evadir retos anti-bot), se documentó el estado y se procedió a aplicar la ingeniería de prompt y análisis experto en Rust para presentar las mejores propuestas de naming estructuradas.

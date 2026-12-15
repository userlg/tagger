<div align="center">

**English** | [Español](README.es.md)

<img src="assets/tagger.ico" alt="Tagger icon" width="72">

# Tagger

### A floating, always-on-top text label and sticky note overlay for Windows

Write a reminder, your current task or a focus goal and keep it **pinned above every window**: browsers, editors, terminals and games in windowed mode. Transparent, draggable and readable on any wallpaper. One ~690 KB `.exe`, no installer, no runtime.

![Rust](https://img.shields.io/badge/Rust-1.88-f74c00?style=for-the-badge&logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4?style=for-the-badge&logo=windows11&logoColor=white)
![Size](https://img.shields.io/badge/executable-~690%20KB-22c55e?style=for-the-badge)
![RAM](https://img.shields.io/badge/RAM-~7%20MB-eab308?style=for-the-badge)
![Portable](https://img.shields.io/badge/install-single%20.exe-06b6d4?style=for-the-badge)
![License MIT](https://img.shields.io/badge/license-MIT-8b5cf6?style=for-the-badge)

<br>

<img src="docs/hero.png" alt="Tagger floating label for Windows: at rest, hovered with the drag handle, editing text, and compact mode" width="900">

</div>

<br>

## What is Tagger?

`Tagger` is a **minimal always-on-top note for Windows 10 and 11**: a small floating text label you can place anywhere on your screen. Use it as a **sticky note that stays on top**, a **focus reminder** ("Deep work · 90 min"), a **task label** while you code, a **status line** for screen recordings, or an **on-screen text overlay** for streaming.

It is written in Rust with plain Win32 and draws everything itself: anti-aliased text, [Heroicons](https://heroicons.com) buttons, gradients and a hover highlight. It does not steal focus, does not show up in the taskbar or in <kbd>Alt</kbd> + <kbd>Tab</kbd>, and remembers your text, position and style between launches.

> **Looking for** a sticky note that stays on top of other windows? A transparent text overlay for your desktop? A floating reminder you can close from the terminal? That is exactly this.

## Features

| | |
|---|---|
| **Always on top** | Stays above other windows and re-asserts its position every 2 seconds, even if another app also goes topmost. |
| **Editable in place** | Click the text and type. <kbd>Enter</kbd> saves, <kbd>Esc</kbd> cancels, <kbd>Ctrl</kbd> + <kbd>V</kbd> pastes. |
| **Fits the text** | The label grows and shrinks with what you write, from the center, up to 640 px. |
| **Compact mode** | Hide the button row and keep only the text. Bring it back with <kbd>Ctrl</kbd> + <kbd>S</kbd>. |
| **7 color gradients** | Orange, cyan, green, purple, rose, yellow and white, each readable on dark and light backgrounds. |
| **Up to 10 fonts** | Cycle through Montserrat, Poppins, Bahnschrift, Segoe UI, Segoe UI Black, Inter Tight, Roboto, Space Mono, Georgia and Arial (the ones installed on your PC). |
| **Adjustable transparency** | Fade the background from 100 % to 0 % and keep only the outlined text. |
| **Adjustable text size** | From 12 to 48 px; the label height follows. |
| **Drag from anywhere** | Hovering shows a colored drag handle and a move cursor. |
| **Remembers everything** | Text, position, color, font, size, opacity and mode are restored on the next launch. |
| **Doesn't steal focus** | Clicking it won't pull you out of the app you are working in. |
| **Light** | ~690 KB executable, ~7 MB of RAM, no background services. |

## Usage

```bash
tagger          # open the label
tagger off      # close it from any terminal (also: close, exit, stop)
```

### Buttons

| Button | Action |
|:---:|---|
| ✎ / ✓ | **Edit** the text; while editing it becomes **confirm**. |
| 🗑 | **Clear** the text. |
| Palette | **Pick a color** from the gradient row. |
| T | **Next font**. |
| ◐ | **Opacity**: 100 → 75 → 50 → 25 → 0 %. |
| Aa | **Text size**: 16 → 20 → 24 → 32 → 40 px. |
| Eye | **Hide the menu** (compact mode). |
| ✕ | **Close**. |

### Mouse and keyboard

| Shortcut | Action |
|---|---|
| Mouse wheel over the label | Background opacity ±10 %. |
| <kbd>Ctrl</kbd> + mouse wheel | Text size ±2 px (12 to 48). |
| <kbd>Ctrl</kbd> + <kbd>S</kbd> | Show the menu again after hiding it. |
| <kbd>Ctrl</kbd> + <kbd>X</kbd> | Close Tagger. |
| <kbd>Enter</kbd> / <kbd>Esc</kbd> | Save / cancel while editing. |
| <kbd>←</kbd> <kbd>→</kbd> <kbd>Home</kbd> <kbd>End</kbd> <kbd>Delete</kbd> | Move and delete while editing. |

<kbd>Ctrl</kbd> + <kbd>S</kbd> and <kbd>Ctrl</kbd> + <kbd>X</kbd> only work **while the cursor is over the label**, so they keep meaning *Save* and *Cut* in every other app. Labels hold up to 60 characters.

## Colors

<div align="center">
<img src="docs/colors.png" alt="Tagger's seven color gradients on a dark and a light desktop" width="900">
</div>

| Color | Gradient |
|---|---|
| Orange *(default)* | `#FDA850` → `#F97316` |
| Cyan | `#67E8F9` → `#06B6D4` |
| Green | `#86EFAC` → `#22C55E` |
| Purple | `#C084FC` → `#9333EA` |
| Rose | `#F472B6` → `#E11D48` |
| Yellow | `#FDE047` → `#EAB308` |
| White | `#FFFFFF` → `#CBD5E1` |

## Fonts

<div align="center">
<img src="docs/fonts.png" alt="The fonts Tagger can use: Montserrat, Poppins, Bahnschrift, Segoe UI, Segoe UI Black, Inter Tight, Roboto, Space Mono, Georgia and Arial" width="560">
</div>

Bahnschrift, Segoe UI, Georgia and Arial ship with Windows. Montserrat, Poppins, Inter Tight, Roboto and Space Mono are used **if installed** (they are free on [Google Fonts](https://fonts.google.com)); fonts that are missing are skipped. Adding another one is a single line in [`src/fonts.rs`](src/fonts.rs).

## Transparency

<div align="center">
<img src="docs/opacity.png" alt="The same label at 100, 50 and 0 percent background opacity over a striped background" width="900">
</div>

From left to right: 100 %, 50 % and 0 % background. The text keeps its dark outline, so it stays readable even with no background at all. A very transparent label partially reappears while hovered, so you can always find and grab it.

## Fits the text

<div align="center">
<img src="docs/width.png" alt="The label width adapts to short and long text" width="560">
</div>

## Install

**Prebuilt:** copy `tagger.exe` into any folder on your `PATH`, then type `tagger` in any terminal, or just double-click it.

**From source** (needs [Rust](https://rustup.rs) and the Visual Studio C++ build tools):

```bash
cargo build --release
```

The binary ends up in `target/release/tagger.exe`, with its icon embedded. Close Tagger before rebuilding: Windows won't overwrite an `.exe` that is running.

Settings live in `%LOCALAPPDATA%\Tagger\settings.conf`. Delete that file to start fresh.

## How it works

No UI framework: a Win32 window and a custom renderer.

```
src/
├── main.rs        # Entry point: `tagger` opens, `tagger off` closes
├── window.rs      # Layered window, mouse, keyboard, editing, shortcuts, resizing
├── renderer.rs    # Anti-aliased drawing: text, cursor, buttons, picker, handle
├── layout.rs      # Sizes from the text and font, button positions, hit testing
├── fonts.rs       # The font list and which ones are installed
├── palette.rs     # The seven color gradients
├── settings.rs    # Saves and loads text, position and style
└── icons.rs       # Heroicons SVG paths converted to vectors
examples/
├── gallery.rs     # Generates this README's images with the same renderer
└── make_icon.rs   # Generates assets/tagger.ico
build.rs           # Embeds the icon into tagger.exe
```

- **Window:** `WS_EX_LAYERED` with `UpdateLayeredWindow` for real per-pixel transparency, `WS_EX_NOACTIVATE` so it never steals focus (lifted only while you type), and `WS_EX_TOOLWINDOW` to stay out of the taskbar.
- **Rendering:** [`tiny-skia`](https://crates.io/crates/tiny-skia) rasterizes with anti-aliasing; [`ttf-parser`](https://crates.io/crates/ttf-parser) reads glyph outlines straight from the font files, including variable fonts at weight 600.
- **Icons:** [`svgtypes`](https://crates.io/crates/svgtypes) parses the Heroicons SVG paths into curves.
- **Shortcuts:** registered with `RegisterHotKey` only while the pointer is over the label, and released when it leaves.

### Regenerating the images and the icon

```bash
cargo run --release --example gallery      # rebuilds docs/*.png
cargo run --release --example make_icon    # rebuilds assets/tagger.ico
```

## FAQ

**How do I keep a note always on top of other windows in Windows 10 or 11?**
Run `tagger`, click the text and type. The label stays above normal windows until you close it.

**Is there a transparent sticky note for the desktop?**
Yes. Turn the opacity down to 0 % and only the outlined text remains on screen.

**Can I use it as a text overlay for streaming or screen recording?**
Yes. It is drawn on the desktop like any other window, so OBS display capture picks it up.

**Can I control it from the command line?**
Yes: `tagger` opens it and `tagger off` closes it, from PowerShell, `cmd` or Windows Terminal.

**Does it work over full-screen games?**
It stays above normal and borderless windows, but **not** above exclusive full-screen games.

**Does it install anything or run in the background?**
No. It is a single portable `.exe` that only runs while its label is open.

## Limitations

- Windows only (it uses the Win32 API directly).
- Stays above normal windows, but not above exclusive full-screen games.
- One label per running instance; launching it twice does nothing the second time.
- Single line of text, up to 60 characters.

## License

Released under the [MIT license](LICENSE): free to use, copy, modify and distribute as long as the copyright notice is kept.

## Credits

Icons by [Heroicons](https://heroicons.com) from Tailwind Labs, MIT licensed. Sister project of [cron](https://github.com/userlg/cron), a floating stopwatch with the same design.

<br>

## Keywords

`sticky note` · `always on top` · `floating note` · `desktop note` · `text overlay` · `on-screen text` · `focus reminder` · `task label` · `transparent window` · `desktop widget` · `stream overlay` · `Windows 10` · `Windows 11` · `Win32` · `Rust` · `tiny-skia` · `lightweight` · `portable` · `productivity`

<sub>#stickynote #alwaysontop #overlay #desktopnotes #floatingwindow #windows #windows11 #win32 #rust #rustlang #desktopwidget #productivity #focus #reminder #lightweight #portable #opensource #heroicons</sub>

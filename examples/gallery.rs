//! Generates the README images in docs/ with the same renderer the app uses.
//! Run: `cargo run --release --example gallery`
//!
//! Backgrounds are synthetic gradients, so no real desktop ends up in the images.
//! Fonts not installed on the machine are skipped (see src/fonts.rs).

#![allow(dead_code)]

#[path = "../src/fonts.rs"]
mod fonts;
#[path = "../src/icons.rs"]
mod icons;
#[path = "../src/layout.rs"]
mod layout;
#[path = "../src/palette.rs"]
mod palette;
#[path = "../src/renderer.rs"]
mod renderer;

use tiny_skia::{Color, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, PixmapPaint, Point, Rect, SpreadMode, Transform};

use layout::{Button, Hit, Layout};
use palette::SCHEMES;
use renderer::{Frame, Renderer};

type Rgb = (u8, u8, u8);

/// Night sky, like a dark desktop.
const DARK: (Rgb, Rgb) = ((15, 23, 42), (49, 46, 129));
/// A bright desktop.
const LIGHT: (Rgb, Rgb) = ((241, 245, 249), (203, 213, 225));
/// Sunset, for the transparency demo.
const SUNSET: (Rgb, Rgb) = ((76, 29, 149), (251, 146, 60));

const SCALE: f32 = 2.0;
const FONT_SIZE: f32 = 20.0;
const GAP: i32 = 48;

fn main() {
    let renderer = Renderer::load("montserrat").expect("a font is installed");
    std::fs::create_dir_all("docs").expect("docs folder");

    hero(&renderer);
    colors(&renderer);
    fonts_row();
    opacity(&renderer);
    dynamic_width(&renderer);
    println!("Images written to docs/");
}

// ---- Shots ----

/// The four main states: at rest, hovered, editing and compact.
fn hero(renderer: &Renderer) {
    let resting = ("Ship v1.2 today", Frame { ..frame("Ship v1.2 today", 0) });
    let hovered = (
        "Deep work · 90 min",
        Frame { inside: true, hover: Some(Hit::Button(Button::Font)), ..frame("Deep work · 90 min", 0) },
    );
    let editing_text = "Reply to emails at 4 pm";
    let editing = (
        editing_text,
        Frame {
            is_editing: true,
            cursor_visible: true,
            cursor_pos: editing_text.chars().count(),
            inside: true,
            ..frame(editing_text, 0)
        },
    );

    let full: Vec<(Layout, Frame)> = [resting, hovered, editing]
        .into_iter()
        .map(|(text, state)| (layout_for(renderer, text, false, FONT_SIZE, state.is_editing), state))
        .collect();
    let compact = (layout_for(renderer, "Focus", true, 28.0, false), frame("Focus", 0));

    // 2×2 grid; every cell is as large as the largest label.
    let cell_w = full.iter().map(|(l, _)| l.width).max().unwrap_or(0).max(compact.0.width);
    let cell_h = full.iter().map(|(l, _)| l.height).max().unwrap_or(0).max(compact.0.height);
    let (width, height) = (cell_w * 2 + GAP * 3, cell_h * 2 + GAP * 3);
    let mut canvas = background(width as u32, height as u32, DARK);

    let cells = full.iter().map(|(l, f)| (l, f)).chain(std::iter::once((&compact.0, &compact.1)));
    for (index, (layout, state)) in cells.enumerate() {
        let (column, row) = (index as i32 % 2, index as i32 / 2);
        let x = GAP + column * (cell_w + GAP) + (cell_w - layout.width) / 2;
        let y = GAP + row * (cell_h + GAP) + (cell_h - layout.height) / 2;
        place(&mut canvas, renderer, layout, state, x, y);
    }
    canvas.save_png("docs/hero.png").expect("hero.png");
}

/// Every color scheme in compact mode, on a dark and a light desktop.
fn colors(renderer: &Renderer) {
    let labels: Vec<(Layout, Frame)> = SCHEMES
        .iter()
        .enumerate()
        .map(|(index, scheme)| {
            let text = capitalize(scheme.name);
            let layout = layout_for(renderer, &text, true, FONT_SIZE, false);
            (layout, frame_owned(text, index))
        })
        .collect();

    let gap = GAP / 2;
    let width = labels.iter().map(|(l, _)| l.width + gap).sum::<i32>() + gap;
    let row_height = labels.iter().map(|(l, _)| l.height).max().unwrap_or(0) + gap * 2;
    let mut canvas = Pixmap::new(width as u32, (row_height * 2) as u32).expect("canvas size");

    for (row, theme) in [DARK, LIGHT].into_iter().enumerate() {
        let band = background(width as u32, row_height as u32, theme);
        let top = row as i32 * row_height;
        canvas.draw_pixmap(0, top, band.as_ref(), &PixmapPaint::default(), Transform::identity(), None);

        let mut x = gap;
        for (layout, state) in &labels {
            place(&mut canvas, renderer, layout, state, x, top + (row_height - layout.height) / 2);
            x += layout.width + gap;
        }
    }
    canvas.save_png("docs/colors.png").expect("colors.png");
}

/// Each installed font, labelled with its own name.
fn fonts_row() {
    let first = Renderer::load("montserrat").expect("a font is installed");
    let mut renderers = Vec::new();
    let mut current = first;
    loop {
        let name = current.font_name();
        let mut next = Renderer::load(name).expect("font reloads");
        next.next_font();
        let wrapped = next.font_name() == renderers.first().map(|r: &Renderer| r.font_name()).unwrap_or("");
        renderers.push(current);
        if wrapped || renderers.len() >= 12 {
            break;
        }
        current = next;
    }

    let columns = 2;
    let labels: Vec<(Layout, Frame)> = renderers
        .iter()
        .enumerate()
        .map(|(index, r)| {
            let text = display_name(r.font_name());
            let layout = layout_for(r, &text, true, 24.0, false);
            (layout, frame_owned(text, index % SCHEMES.len()))
        })
        .collect();

    let cell_w = labels.iter().map(|(l, _)| l.width).max().unwrap_or(0);
    let cell_h = labels.iter().map(|(l, _)| l.height).max().unwrap_or(0);
    let rows = labels.len().div_ceil(columns) as i32;
    let gap = GAP / 2;
    let (width, height) = (cell_w * columns as i32 + gap * 3, cell_h * rows + gap * (rows + 1));
    let mut canvas = background(width as u32, height as u32, DARK);

    for (index, ((layout, state), r)) in labels.iter().zip(&renderers).enumerate() {
        let (column, row) = (index as i32 % columns as i32, index as i32 / columns as i32);
        let x = gap + column * (cell_w + gap) + (cell_w - layout.width) / 2;
        let y = gap + row * (cell_h + gap);
        place(&mut canvas, r, layout, state, x, y);
    }
    canvas.save_png("docs/fonts.png").expect("fonts.png");
}

/// The same label at 100 %, 50 % and 0 % background opacity over a busy background.
fn opacity(renderer: &Renderer) {
    let text = "Always on top";
    let layout = layout_for(renderer, text, true, 24.0, false);
    let levels = [100u8, 50, 0];

    let width = (layout.width + GAP) * levels.len() as i32 + GAP;
    let height = layout.height + GAP * 2;
    let mut canvas = background(width as u32, height as u32, SUNSET);
    stripes(&mut canvas);

    for (index, level) in levels.iter().enumerate() {
        let state = Frame { opacity: *level, ..frame(text, 0) };
        let x = GAP + index as i32 * (layout.width + GAP);
        place(&mut canvas, renderer, &layout, &state, x, GAP);
    }
    canvas.save_png("docs/opacity.png").expect("opacity.png");
}

/// The label grows and shrinks with its text.
fn dynamic_width(renderer: &Renderer) {
    let texts = ["Hi", "Stand-up at 10", "Call the bank before 3 pm"];
    let labels: Vec<(Layout, Frame)> =
        texts.iter().map(|t| (layout_for(renderer, t, true, FONT_SIZE, false), frame(t, 1))).collect();

    let widest = labels.iter().map(|(l, _)| l.width).max().unwrap_or(0);
    let gap = GAP / 2;
    let width = widest + GAP * 2;
    let height = labels.iter().map(|(l, _)| l.height + gap).sum::<i32>() + gap;
    let mut canvas = background(width as u32, height as u32, DARK);

    let mut y = gap;
    for (layout, state) in &labels {
        place(&mut canvas, renderer, layout, state, (width - layout.width) / 2, y);
        y += layout.height + gap;
    }
    canvas.save_png("docs/width.png").expect("width.png");
}

// ---- Helpers ----

/// Same sizing the app does in window.rs: measure the shown text, then lay out around it.
fn layout_for(renderer: &Renderer, text: &str, compact: bool, font_size: f32, editing: bool) -> Layout {
    let shown = renderer::shown_text(text, editing);
    let text_width = renderer.text_width(shown, font_size * SCALE);
    Layout::new(SCALE, compact, font_size, text_width)
}

fn frame(text: &str, scheme: usize) -> Frame<'_> {
    Frame {
        text,
        is_editing: false,
        cursor_pos: 0,
        cursor_visible: false,
        hover: None,
        inside: false,
        picker_open: false,
        scheme,
        opacity: 100,
    }
}

/// A frame that owns its text, for labels built in a loop.
fn frame_owned(text: String, scheme: usize) -> Frame<'static> {
    frame(Box::leak(text.into_boxed_str()), scheme)
}

fn place(canvas: &mut Pixmap, renderer: &Renderer, layout: &Layout, state: &Frame, x: i32, y: i32) {
    let overlay = renderer.draw(layout, state);
    canvas.draw_pixmap(x, y, overlay.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
}

fn background(width: u32, height: u32, (top, bottom): (Rgb, Rgb)) -> Pixmap {
    let mut pixmap = Pixmap::new(width, height).expect("canvas size");
    let stops = vec![
        GradientStop::new(0.0, Color::from_rgba8(top.0, top.1, top.2, 255)),
        GradientStop::new(1.0, Color::from_rgba8(bottom.0, bottom.1, bottom.2, 255)),
    ];
    let shader = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(width as f32, height as f32),
        stops,
        SpreadMode::Pad,
        Transform::identity(),
    )
    .expect("gradient");
    let paint = Paint { shader, ..Paint::default() };
    let area = Rect::from_xywh(0.0, 0.0, width as f32, height as f32).expect("canvas area");
    pixmap.fill_rect(area, &paint, Transform::identity(), None);
    pixmap
}

/// Soft diagonal stripes, so a see-through background is easy to notice.
fn stripes(canvas: &mut Pixmap) {
    let (width, height) = (canvas.width() as f32, canvas.height() as f32);
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(255, 255, 255, 40));
    paint.anti_alias = true;

    let band = 18.0;
    let mut x = -height;
    while x < width {
        let mut builder = PathBuilder::new();
        builder.move_to(x, height);
        builder.line_to(x + band, height);
        builder.line_to(x + band + height, 0.0);
        builder.line_to(x + height, 0.0);
        builder.close();
        if let Some(path) = builder.finish() {
            canvas.fill_path(&path, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None);
        }
        x += band * 3.0;
    }
}

fn capitalize(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// "segoe-black" → "Segoe Black".
fn display_name(name: &str) -> String {
    name.split('-').map(capitalize).collect::<Vec<_>>().join(" ")
}

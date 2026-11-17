use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder, Pixmap,
    Point, Shader, SpreadMode, Stroke, Transform, GradientStop,
};
use ttf_parser::{Face, GlyphId, OutlineBuilder, Tag};

use crate::fonts::{self, FontChoice};
use crate::icons::{Icons, VIEW_BOX};
use crate::layout::{Button, Chip, Hit, Layout};
use crate::palette::{ColorScheme, Rgb, SCHEMES};

const RED: Rgb = Rgb(248, 113, 113);
const GREEN: Rgb = Rgb(74, 222, 128);
const PLACEHOLDER: &str = "Haz clic para editar...";
/// Background alpha at 100 % opacity.
const BACKGROUND_ALPHA: f32 = 235.0;
const HOVER_MIN_OPACITY: u8 = 40;

pub struct Frame<'a> {
    pub text: &'a str,
    pub is_editing: bool,
    pub cursor_pos: usize,
    pub cursor_visible: bool,
    pub hover: Option<Hit>,
    pub inside: bool,
    pub picker_open: bool,
    pub scheme: usize,
    /// Background opacity, 0–100. The text always stays fully visible.
    pub opacity: u8,
}

/// What the label shows: the text, or a hint when it is empty and not being edited.
pub fn shown_text(text: &str, is_editing: bool) -> &str {
    match (text.is_empty(), is_editing) {
        (true, false) => PLACEHOLDER,
        _ => text,
    }
}

pub struct Renderer {
    fonts: Vec<FontChoice>,
    font_index: usize,
    /// Bytes of the current font only; other fonts are read when chosen.
    font: Vec<u8>,
    icons: Icons,
}

impl Renderer {
    /// Starts with the font named `preferred` if available, otherwise the first one found.
    pub fn load(preferred: &str) -> Option<Self> {
        let fonts = fonts::available();
        let first = fonts.iter().position(|font| font.name == preferred).unwrap_or(0);
        let mut renderer = Renderer {
            fonts,
            font_index: first,
            font: Vec::new(),
            icons: Icons::load(),
        };
        renderer.use_first_readable_font(first)?;
        Some(renderer)
    }

    pub fn font_name(&self) -> &'static str {
        self.fonts[self.font_index].name
    }

    /// Switches to the next installed font, wrapping around.
    pub fn next_font(&mut self) {
        let next = (self.font_index + 1) % self.fonts.len();
        self.use_first_readable_font(next);
    }

    /// Tries fonts from `start` onward and keeps the first one that parses.
    fn use_first_readable_font(&mut self, start: usize) -> Option<()> {
        for offset in 0..self.fonts.len() {
            let index = (start + offset) % self.fonts.len();
            let Ok(bytes) = std::fs::read(&self.fonts[index].path) else { continue };
            if Face::parse(&bytes, 0).is_ok() {
                self.font_index = index;
                self.font = bytes;
                return Some(());
            }
        }
        None
    }

    fn face(&self) -> Option<Face<'_>> {
        let mut face = Face::parse(&self.font, 0).ok()?;
        if let Some(weight) = self.fonts[self.font_index].weight {
            face.set_variation(Tag::from_bytes(b"wght"), weight);
        }
        Some(face)
    }

    /// Width of `text` at `font_px` (already DPI-scaled), used to size the window.
    pub fn text_width(&self, text: &str, font_px: f32) -> f32 {
        self.face()
            .map(|face| advance_width(&face, text, font_px))
            .unwrap_or(0.0)
    }

    pub fn draw(&self, layout: &Layout, frame: &Frame) -> Pixmap {
        let scheme = SCHEMES[frame.scheme];
        let mut pixmap = Pixmap::new(layout.width as u32, layout.height as u32).expect("window size valid");
        pixmap.fill(Color::from_rgba8(0, 0, 0, 1));

        // Glassmorphic background
        draw_background(&mut pixmap, layout, frame, &scheme);

        // Text & Cursor
        self.draw_text_and_cursor(&mut pixmap, layout, frame, &scheme);

        // Action chips / Palette picker
        if frame.picker_open {
            draw_picker(&mut pixmap, layout, frame);
        } else {
            for (button, chip) in &layout.chips {
                self.draw_chip(&mut pixmap, layout, *button, chip, frame, &scheme);
            }
        }

        pixmap
    }

    fn draw_text_and_cursor(&self, pixmap: &mut Pixmap, layout: &Layout, frame: &Frame, scheme: &ColorScheme) {
        let is_placeholder = frame.text.is_empty();
        let display_text = shown_text(frame.text, frame.is_editing);

        let tag_text = self.face().and_then(|face| TagText::new(face, layout, display_text));

        if let Some(text) = &tag_text {
            if let Some(path) = text.outline() {
                let text_opacity = if is_placeholder { 120 } else { 255 };
                draw_text_run(pixmap, layout, &path, text, scheme, text_opacity);
            }
        }

        // Draw cursor if editing
        if frame.is_editing && frame.cursor_visible {
            let cursor_x = if let Some(text) = &tag_text {
                text.cursor_x(frame.cursor_pos)
            } else {
                layout.width as f32 / 2.0
            };

            let cursor_h = layout.font_px;
            let cursor_y = layout.text_center_y - cursor_h / 2.0;
            let cursor_w = (2.0 * layout.scale).max(1.5);

            if let Some(cursor_rect) = rounded_rect(cursor_x, cursor_y, cursor_w, cursor_h, 1.0) {
                fill(pixmap, &cursor_rect, color(scheme.top, 255));
            }
        }
    }

    fn draw_chip(&self, pixmap: &mut Pixmap, layout: &Layout, button: Button, chip: &Chip, frame: &Frame, scheme: &ColorScheme) {
        let is_hovered = frame.hover == Some(Hit::Button(button));
        let radius = chip.size as f32 / 2.0;
        let (center_x, center_y) = (chip.x as f32 + radius, chip.y as f32 + radius);

        if let Some(circle) = PathBuilder::from_circle(center_x, center_y, radius) {
            let alpha = if is_hovered { 210 } else { 130 };
            fill(pixmap, &circle, Color::from_rgba8(20, 24, 33, alpha));

            if is_hovered {
                stroke(pixmap, &circle, Color::from_rgba8(255, 255, 255, 50), 1.0 * layout.scale);
            }
        }

        let (icon, accent) = match button {
            Button::Edit if frame.is_editing => (&self.icons.check, GREEN),
            Button::Edit => (&self.icons.edit, scheme.top),
            Button::Clear => (&self.icons.clear, scheme.top),
            Button::Palette => (&self.icons.swatch, scheme.top),
            Button::Font => (&self.icons.font, scheme.top),
            Button::Opacity => (&self.icons.opacity, scheme.top),
            Button::Size => (&self.icons.size, scheme.top),
            Button::Collapse => (&self.icons.collapse, scheme.top),
            Button::Close => (&self.icons.close, RED),
        };

        let ink = if is_hovered {
            color(accent, 255)
        } else if button == Button::Edit && frame.is_editing {
            color(GREEN, 240)
        } else {
            Color::from_rgba8(240, 243, 246, 210)
        };

        let icon_size = chip.size as f32 * 0.58;
        let factor = icon_size / VIEW_BOX;
        let placement = Transform::from_row(
            factor,
            0.0,
            0.0,
            factor,
            center_x - icon_size / 2.0,
            center_y - icon_size / 2.0,
        );
        if let Some(placed) = icon.clone().transform(placement) {
            stroke(pixmap, &placed, ink, (2.0 * factor).max(1.6));
        }
    }
}

struct Slot {
    glyph: GlyphId,
    x: f32,
    advance: f32,
}

struct TagText<'a> {
    face: Face<'a>,
    scale: f32,
    baseline: f32,
    top: f32,
    bottom: f32,
    slots: Vec<Slot>,
    start_x: f32,
}

impl<'a> TagText<'a> {
    fn new(face: Face<'a>, layout: &Layout, text: &str) -> Option<Self> {
        let upem = face.units_per_em() as f32;

        // The window already grows to fit the text; shrink only once it hits its maximum width.
        let mut target_font_size = layout.font_px;
        let max_text_width = layout.text_rect.width as f32;
        let natural_width = advance_width(&face, text, target_font_size);
        if natural_width > max_text_width {
            target_font_size *= (max_text_width / natural_width).max(0.65);
        }

        let scale = target_font_size / upem;
        let cap_h = face.capital_height().unwrap_or(1400) as f32 * scale;
        let baseline = layout.text_center_y + cap_h / 2.0;

        let mut pen = 0.0;
        let mut slots = Vec::new();
        // One slot per char (missing glyphs fall back to .notdef) so cursor indexes stay aligned.
        for ch in text.chars() {
            let glyph = face.glyph_index(ch).unwrap_or(GlyphId(0));
            let advance = face.glyph_hor_advance(glyph).unwrap_or(0) as f32 * scale;
            slots.push(Slot { glyph, x: pen, advance });
            pen += advance;
        }

        let start_x = (layout.width as f32 - pen) / 2.0;

        for slot in &mut slots {
            slot.x += start_x;
        }

        Some(TagText {
            face,
            scale,
            baseline,
            top: baseline - cap_h,
            bottom: baseline,
            slots,
            start_x,
        })
    }

    fn outline(&self) -> Option<Path> {
        let mut outline = GlyphPath {
            builder: PathBuilder::new(),
            scale: self.scale,
            baseline: self.baseline,
            pen: 0.0,
        };
        for slot in &self.slots {
            outline.pen = slot.x;
            self.face.outline_glyph(slot.glyph, &mut outline);
        }
        outline.builder.finish()
    }

    fn cursor_x(&self, char_index: usize) -> f32 {
        if self.slots.is_empty() {
            return self.start_x;
        }
        if char_index == 0 {
            return self.slots[0].x - 1.0;
        }
        if char_index >= self.slots.len() {
            let last = &self.slots[self.slots.len() - 1];
            return last.x + last.advance + 1.0;
        }
        self.slots[char_index].x - 1.0
    }
}

/// Sum of glyph advances; missing glyphs count as `.notdef`, matching how text is laid out.
fn advance_width(face: &Face, text: &str, font_size: f32) -> f32 {
    let scale = font_size / face.units_per_em() as f32;
    text.chars()
        .map(|ch| face.glyph_index(ch).unwrap_or(GlyphId(0)))
        .map(|glyph| face.glyph_hor_advance(glyph).unwrap_or(0) as f32 * scale)
        .sum()
}

struct GlyphPath {
    builder: PathBuilder,
    scale: f32,
    baseline: f32,
    pen: f32,
}

impl GlyphPath {
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.pen + x * self.scale, self.baseline - y * self.scale)
    }
}

impl OutlineBuilder for GlyphPath {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.point(x, y);
        self.builder.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.point(x, y);
        self.builder.line_to(x, y);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (x1, y1) = self.point(x1, y1);
        let (x, y) = self.point(x, y);
        self.builder.quad_to(x1, y1, x, y);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (x1, y1) = self.point(x1, y1);
        let (x2, y2) = self.point(x2, y2);
        let (x, y) = self.point(x, y);
        self.builder.cubic_to(x1, y1, x2, y2, x, y);
    }

    fn close(&mut self) {
        self.builder.close();
    }
}

fn draw_background(pixmap: &mut Pixmap, layout: &Layout, frame: &Frame, scheme: &ColorScheme) {
    let inset = 2.0 * layout.scale;
    let (w, h) = (layout.width as f32 - inset * 2.0, layout.height as f32 - inset * 2.0);
    let corner_radius = 18.0 * layout.scale;

    let Some(pill) = rounded_rect(inset, inset, w, h, corner_radius) else { return };

    // Dark glass surface. A very transparent label partially reappears on hover so it can still be found and grabbed.
    let opacity = if frame.inside { frame.opacity.max(HOVER_MIN_OPACITY) } else { frame.opacity };
    let opacity = opacity as f32 / 100.0;
    fill(pixmap, &pill, Color::from_rgba8(14, 16, 22, (BACKGROUND_ALPHA * opacity) as u8));

    // Outer border with subtle top specular highlight
    if frame.inside || frame.is_editing {
        let border_color = if frame.is_editing {
            color(scheme.top, 180)
        } else {
            color(scheme.top, 130)
        };
        stroke(pixmap, &pill, border_color, (1.5 * layout.scale).max(1.0));
    } else {
        stroke(pixmap, &pill, Color::from_rgba8(255, 255, 255, (30.0 * opacity) as u8), 1.0 * layout.scale);
    }

    draw_grip(pixmap, layout, frame, scheme);

    // Text box focus halo when editing
    if frame.is_editing {
        let r = &layout.text_rect;
        if let Some(text_box) = rounded_rect(
            r.x as f32,
            r.y as f32,
            r.width as f32,
            r.height as f32,
            8.0 * layout.scale,
        ) {
            fill(pixmap, &text_box, Color::from_rgba8(255, 255, 255, 12));
            stroke(pixmap, &text_box, color(scheme.top, 80), 1.0 * layout.scale);
        }
    }
}

/// Drag affordance at the top edge: three faint dots at rest, a colored
/// handle bar while hovered so it is obvious the label can be moved.
fn draw_grip(pixmap: &mut Pixmap, layout: &Layout, frame: &Frame, scheme: &ColorScheme) {
    let grip_y = 7.0 * layout.scale;
    let center_x = layout.width as f32 / 2.0;

    if frame.inside && !frame.is_editing {
        let (width, height) = (26.0 * layout.scale, 4.0 * layout.scale);
        if let Some(handle) = rounded_rect(center_x - width / 2.0, grip_y - height / 2.0, width, height, height / 2.0) {
            fill(pixmap, &handle, color(scheme.top, 230));
        }
        return;
    }

    let dot_r = 1.4 * layout.scale;
    for index in -1..=1 {
        let dot_x = center_x + index as f32 * 7.0 * layout.scale;
        if let Some(dot) = PathBuilder::from_circle(dot_x, grip_y, dot_r) {
            let alpha = (80.0 * frame.opacity as f32 / 100.0) as u8;
            fill(pixmap, &dot, Color::from_rgba8(255, 255, 255, alpha));
        }
    }
}

fn draw_text_run(
    pixmap: &mut Pixmap,
    layout: &Layout,
    path: &Path,
    text: &TagText,
    scheme: &ColorScheme,
    opacity: u8,
) {
    // Subtle dark halo outline for contrast against any wallpaper / background
    stroke(pixmap, path, Color::from_rgba8(0, 0, 0, (opacity as f32 * 0.85) as u8), 4.0 * layout.scale);

    // Gradient fill from scheme top to bottom
    if let Some(shader) = vertical_gradient(scheme, text.top, text.bottom, opacity) {
        let paint = Paint {
            shader,
            anti_alias: true,
            ..Paint::default()
        };
        pixmap.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn draw_picker(pixmap: &mut Pixmap, layout: &Layout, frame: &Frame) {
    let padding = 4.0 * layout.scale;
    let (first, last) = (layout.swatches[0], layout.swatches[SCHEMES.len() - 1]);
    let (left, top) = (first.x as f32 - padding, first.y as f32 - padding);
    let (width, height) = (
        (last.x + last.size - first.x) as f32 + padding * 2.0,
        first.size as f32 + padding * 2.0,
    );

    if let Some(backing) = rounded_rect(left, top, width, height, height / 2.0) {
        fill(pixmap, &backing, Color::from_rgba8(10, 12, 16, 210));
        stroke(pixmap, &backing, Color::from_rgba8(255, 255, 255, 30), 1.0 * layout.scale);
    }

    for (index, chip) in layout.swatches.iter().enumerate() {
        let radius = chip.size as f32 / 2.0;
        let (center_x, center_y) = (chip.x as f32 + radius, chip.y as f32 + radius);
        let Some(circle) = PathBuilder::from_circle(center_x, center_y, radius) else { continue };

        if let Some(shader) = vertical_gradient(&SCHEMES[index], chip.y as f32, (chip.y + chip.size) as f32, 255) {
            let paint = Paint {
                shader,
                anti_alias: true,
                ..Paint::default()
            };
            pixmap.fill_path(&circle, &paint, FillRule::Winding, Transform::identity(), None);
        }
        stroke(pixmap, &circle, Color::from_rgba8(0, 0, 0, 200), (1.0 * layout.scale).max(1.0));

        if index == frame.scheme {
            stroke(pixmap, &circle, Color::WHITE, 2.0 * layout.scale);
        } else if frame.hover == Some(Hit::Swatch(index)) {
            stroke(pixmap, &circle, Color::from_rgba8(255, 255, 255, 200), 1.5 * layout.scale);
        }
    }
}

fn rounded_rect(x: f32, y: f32, width: f32, height: f32, radius: f32) -> Option<Path> {
    let curve = 0.552_284_75 * radius;
    let (right, bottom) = (x + width, y + height);
    let mut builder = PathBuilder::new();

    builder.move_to(x + radius, y);
    builder.line_to(right - radius, y);
    builder.cubic_to(right - radius + curve, y, right, y + radius - curve, right, y + radius);
    builder.line_to(right, bottom - radius);
    builder.cubic_to(right, bottom - radius + curve, right - radius + curve, bottom, right - radius, bottom);
    builder.line_to(x + radius, bottom);
    builder.cubic_to(x + radius - curve, bottom, x, bottom - radius + curve, x, bottom - radius);
    builder.line_to(x, y + radius);
    builder.cubic_to(x, y + radius - curve, x + radius - curve, y, x + radius, y);
    builder.close();
    builder.finish()
}

fn vertical_gradient(scheme: &ColorScheme, top: f32, bottom: f32, alpha: u8) -> Option<Shader<'static>> {
    LinearGradient::new(
        Point::from_xy(0.0, top),
        Point::from_xy(0.0, bottom),
        vec![
            GradientStop::new(0.0, color(scheme.top, alpha)),
            GradientStop::new(1.0, color(scheme.bottom, alpha)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    )
}

fn fill(pixmap: &mut Pixmap, path: &Path, color: Color) {
    pixmap.fill_path(path, &solid(color), FillRule::Winding, Transform::identity(), None);
}

fn stroke(pixmap: &mut Pixmap, path: &Path, color: Color, width: f32) {
    let style = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(path, &solid(color), &style, Transform::identity(), None);
}

fn solid(color: Color) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    paint
}

fn color(rgb: Rgb, alpha: u8) -> Color {
    Color::from_rgba8(rgb.0, rgb.1, rgb.2, alpha)
}

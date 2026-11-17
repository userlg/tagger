//! Generates `assets/tagger.ico`: an orange tag with an italic "T" on a dark rounded square.
//! Run after changing the design: `cargo run --example make_icon`
//! The build script embeds the result into tagger.exe.
//!
//! The letter comes from Georgia Bold Italic, which ships with Windows. It is only read
//! here, at generation time; the finished icon does not depend on any installed font.

use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder, Pixmap, Point,
    SpreadMode, Stroke, Transform,
};
use ttf_parser::{Face, OutlineBuilder};

const LETTER_FONT: &str = r"C:\Windows\Fonts\georgiaz.ttf";
const LETTER: char = 'T';
/// Letter height as a share of the tag height (the tag spans y 68..188).
const LETTER_HEIGHT: f32 = 0.55 * 120.0;
/// Centered in the tag body, slightly right of center to balance the hole.
const LETTER_CENTER: (f32, f32) = (162.0, 128.0);
/// Below this size the hole would crowd the letter, so it is left out.
const SMALLEST_SIZE_WITH_HOLE: u32 = 24;

/// Sizes Windows picks from (Explorer, taskbar, Alt+Tab, high DPI).
const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];
/// The design is drawn on a 256×256 canvas and scaled to each size.
const CANVAS: f32 = 256.0;

/// RGBA.
type Rgba = (u8, u8, u8, u8);
const BACKGROUND: Rgba = (18, 21, 28, 255);
const BORDER: Rgba = (255, 255, 255, 28);
// Same orange as the default palette in src/palette.rs.
const TAG_TOP: Rgba = (253, 168, 80, 255);
const TAG_BOTTOM: Rgba = (249, 115, 22, 255);
/// Warm ivory: strong contrast on orange without the harshness of pure white.
const LETTER_COLOR: Rgba = (255, 243, 223, 255);
/// Subtle shadow that separates the letter from the gradient.
const LETTER_SHADOW: Rgba = (90, 35, 0, 90);

fn main() {
    let font = std::fs::read(LETTER_FONT).expect("Georgia Bold Italic is installed");
    let letter = letter_path(&font);
    let images: Vec<Vec<u8>> =
        SIZES.iter().map(|size| draw(*size, &letter).encode_png().expect("png encodes")).collect();
    let ico = build_ico(&images);
    std::fs::create_dir_all("assets").expect("create assets folder");
    std::fs::write("assets/tagger.ico", ico).expect("write icon");
    println!("assets/tagger.ico written ({} sizes)", SIZES.len());
}

fn draw(size: u32, letter: &Path) -> Pixmap {
    let mut pixmap = Pixmap::new(size, size).expect("icon size is valid");
    let scale = Transform::from_scale(size as f32 / CANVAS, size as f32 / CANVAS);

    let background = rounded_square(8.0, 240.0, 56.0);
    pixmap.fill_path(&background, &solid(BACKGROUND), FillRule::Winding, scale, None);
    pixmap.stroke_path(&background, &solid(BORDER), &stroke(4.0), scale, None);

    // Tag pointing left. Filling and stroking with the same paint rounds its corners.
    let tag = polygon(&[(40.0, 128.0), (96.0, 68.0), (210.0, 68.0), (210.0, 188.0), (96.0, 188.0)]);
    let gradient = LinearGradient::new(
        Point::from_xy(0.0, 68.0),
        Point::from_xy(0.0, 188.0),
        vec![GradientStop::new(0.0, color(TAG_TOP)), GradientStop::new(1.0, color(TAG_BOTTOM))],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .expect("gradient is valid");
    let tag_paint = Paint { shader: gradient, anti_alias: true, ..Paint::default() };
    pixmap.fill_path(&tag, &tag_paint, FillRule::Winding, scale, None);
    pixmap.stroke_path(&tag, &tag_paint, &stroke(20.0), scale, None);

    // The punched hole of a tag.
    if size >= SMALLEST_SIZE_WITH_HOLE {
        let hole = PathBuilder::from_circle(98.0, 128.0, 17.0).expect("circle is valid");
        pixmap.fill_path(&hole, &solid(BACKGROUND), FillRule::Winding, scale, None);
    }

    let shadow_offset = Transform::from_translate(0.0, 4.0).post_concat(scale);
    pixmap.fill_path(letter, &solid(LETTER_SHADOW), FillRule::Winding, shadow_offset, None);
    pixmap.fill_path(letter, &solid(LETTER_COLOR), FillRule::Winding, scale, None);

    pixmap
}

/// The letter outline, scaled to LETTER_HEIGHT and centered on LETTER_CENTER (canvas units).
fn letter_path(font: &[u8]) -> Path {
    let face = Face::parse(font, 0).expect("font parses");
    let glyph = face.glyph_index(LETTER).expect("font has the letter");

    let mut outline = Outline(PathBuilder::new());
    let bounds = face.outline_glyph(glyph, &mut outline).expect("letter has an outline");
    let path = outline.0.finish().expect("letter path is valid");

    // Font units grow upward; the canvas grows downward, hence the negative y scale.
    let factor = LETTER_HEIGHT / (bounds.y_max - bounds.y_min) as f32;
    let center_x = (bounds.x_min + bounds.x_max) as f32 / 2.0;
    let center_y = (bounds.y_min + bounds.y_max) as f32 / 2.0;
    let placement = Transform::from_row(
        factor,
        0.0,
        0.0,
        -factor,
        LETTER_CENTER.0 - center_x * factor,
        LETTER_CENTER.1 + center_y * factor,
    );
    path.transform(placement).expect("letter transforms")
}

/// Collects a glyph outline into a tiny-skia path, in font units.
struct Outline(PathBuilder);

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.quad_to(x1, y1, x, y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.cubic_to(x1, y1, x2, y2, x, y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

/// ICO container with PNG-compressed entries (supported since Windows Vista).
fn build_ico(images: &[Vec<u8>]) -> Vec<u8> {
    const HEADER_LEN: usize = 6;
    const ENTRY_LEN: usize = 16;

    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type: icon
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());

    let mut offset = HEADER_LEN + ENTRY_LEN * images.len();
    for (size, png) in SIZES.iter().zip(images) {
        // 256 is stored as 0 because the field is one byte.
        let side = if *size >= 256 { 0 } else { *size as u8 };
        out.extend_from_slice(&[side, side, 0, 0]); // width, height, palette, reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // color planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += png.len();
    }
    for png in images {
        out.extend_from_slice(png);
    }
    out
}

/// Same corner construction as `rounded_rect` in src/renderer.rs.
fn rounded_square(origin: f32, side: f32, radius: f32) -> Path {
    let curve = 0.552_284_75 * radius;
    let (x, y, far) = (origin, origin, origin + side);
    let mut builder = PathBuilder::new();
    builder.move_to(x + radius, y);
    builder.line_to(far - radius, y);
    builder.cubic_to(far - radius + curve, y, far, y + radius - curve, far, y + radius);
    builder.line_to(far, far - radius);
    builder.cubic_to(far, far - radius + curve, far - radius + curve, far, far - radius, far);
    builder.line_to(x + radius, far);
    builder.cubic_to(x + radius - curve, far, x, far - radius + curve, x, far - radius);
    builder.line_to(x, y + radius);
    builder.cubic_to(x, y + radius - curve, x + radius - curve, y, x + radius, y);
    builder.close();
    builder.finish().expect("rounded square is valid")
}

fn polygon(points: &[(f32, f32)]) -> Path {
    let mut builder = PathBuilder::new();
    builder.move_to(points[0].0, points[0].1);
    for (x, y) in &points[1..] {
        builder.line_to(*x, *y);
    }
    builder.close();
    builder.finish().expect("polygon is valid")
}

fn color((r, g, b, a): Rgba) -> Color {
    Color::from_rgba8(r, g, b, a)
}

fn solid(rgba: Rgba) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(color(rgba));
    paint.anti_alias = true;
    paint
}

fn stroke(width: f32) -> Stroke {
    Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() }
}

use svgtypes::{SimplePathSegment, SimplifyingPathParser};
use tiny_skia::{Path, PathBuilder};

const EDIT: &str = "M16.862 4.487l1.687-1.688a1.875 1.875 0 1 1 2.652 2.652L6.832 19.82a4.5 4.5 0 0 1-1.897 1.13l-2.685.8.8-2.685a4.5 4.5 0 0 1 1.13-1.897L16.863 4.487Z";
const CHECK: &str = "M4.5 12.75l6 6 9-13.5";
const CLEAR: &str = "M19 7l-.867 12.142A2 2 0 0 1 16.138 21H7.862a2 2 0 0 1-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v3M4 7h16";
const SWATCH: &str = "M4.098 19.902a3.75 3.75 0 0 0 5.304 0l6.401-6.402M6.75 21A3.75 3.75 0 0 1 3 17.25V4.125C3 3.504 3.504 3 4.125 3h5.25c.621 0 1.125.504 1.125 1.125v4.072M6.75 21a3.75 3.75 0 0 0 3.75-3.75V8.197M6.75 21h13.125c.621 0 1.125-.504 1.125-1.125v-5.25c0-.621-.504-1.125-1.125-1.125h-4.072M10.5 8.197l2.88-2.88c.438-.439 1.15-.439 1.59 0l3.712 3.713c.44.44.44 1.152 0 1.59l-2.879 2.88M6.75 17.25h.008v.008H6.75v-.008Z";
/// Letter T: switch font.
const FONT: &str = "M5 7V5h14v2M12 5v14M9 19h6";
/// Circle split in half: background transparency.
const OPACITY: &str = "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18ZM12 3v18M12 8h4.5M12 12h6M12 16h4.5";
/// Small and large A: text size.
const SIZE: &str = "M3 19l4-10 4 10M4.6 15h4.8M13 19l4.5-14 4.5 14M14.8 13.5h5.4";
/// Heroicons "eye-slash": hide the menu.
const COLLAPSE: &str = "M3.98 8.223A10.477 10.477 0 0 0 1.934 12C3.226 16.338 7.244 19.5 12 19.5c.993 0 1.953-.138 2.863-.395M6.228 6.228A10.451 10.451 0 0 1 12 4.5c4.756 0 8.773 3.162 10.065 7.498a10.522 10.522 0 0 1-4.293 5.774M6.228 6.228 3 3m3.228 3.228 3.65 3.65m7.894 7.894L21 21m-3.228-3.228-3.65-3.65m0 0a3 3 0 1 0-4.243-4.243m4.242 4.242L9.88 9.88";
const CLOSE: &str = "M6 18 18 6M6 6l12 12";

pub const VIEW_BOX: f32 = 24.0;

pub struct Icons {
    pub edit: Path,
    pub check: Path,
    pub clear: Path,
    pub swatch: Path,
    pub font: Path,
    pub opacity: Path,
    pub size: Path,
    pub collapse: Path,
    pub close: Path,
}

impl Icons {
    pub fn load() -> Self {
        Icons {
            edit: build(EDIT),
            check: build(CHECK),
            clear: build(CLEAR),
            swatch: build(SWATCH),
            font: build(FONT),
            opacity: build(OPACITY),
            size: build(SIZE),
            collapse: build(COLLAPSE),
            close: build(CLOSE),
        }
    }
}

fn build(data: &str) -> Path {
    let mut builder = PathBuilder::new();

    for segment in SimplifyingPathParser::from(data).flatten() {
        match segment {
            SimplePathSegment::MoveTo { x, y } => builder.move_to(x as f32, y as f32),
            SimplePathSegment::LineTo { x, y } => builder.line_to(x as f32, y as f32),
            SimplePathSegment::Quadratic { x1, y1, x, y } => {
                builder.quad_to(x1 as f32, y1 as f32, x as f32, y as f32)
            }
            SimplePathSegment::CurveTo { x1, y1, x2, y2, x, y } => {
                builder.cubic_to(x1 as f32, y1 as f32, x2 as f32, y2 as f32, x as f32, y as f32)
            }
            SimplePathSegment::ClosePath => builder.close(),
        }
    }

    builder.finish().expect("icon path data is valid")
}

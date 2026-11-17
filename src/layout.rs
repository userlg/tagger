use crate::palette::SCHEMES;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Edit,
    Clear,
    Palette,
    Font,
    Opacity,
    Size,
    Collapse,
    Close,
}

/// Order of the button row, left to right.
const BUTTON_ROW: [Button; 8] = [
    Button::Edit,
    Button::Clear,
    Button::Palette,
    Button::Font,
    Button::Opacity,
    Button::Size,
    Button::Collapse,
    Button::Close,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    TextArea,
    Button(Button),
    Swatch(usize),
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.width && py >= self.y && py < self.y + self.height
    }
}

#[derive(Clone, Copy)]
pub struct Chip {
    pub x: i32,
    pub y: i32,
    pub size: i32,
}

impl Chip {
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.size && py >= self.y && py < self.y + self.size
    }
}

pub struct Layout {
    pub scale: f32,
    /// Compact mode shows only the text; the button row is hidden.
    pub compact: bool,
    /// Text size in physical pixels (font size × DPI scale).
    pub font_px: f32,
    pub width: i32,
    pub height: i32,
    pub text_rect: Rect,
    pub text_center_y: f32,
    pub chips: Vec<(Button, Chip)>,
    pub swatches: [Chip; SCHEMES.len()],
}

impl Layout {
    /// `text_width` is the text measured at `font_size`, in physical pixels.
    /// The window grows or shrinks around it, between a minimum and a maximum width.
    pub fn new(scale: f32, compact: bool, font_size: f32, text_width: f32) -> Self {
        let px = |val: f32| (val * scale).round() as i32;
        let font_px = font_size * scale;

        let margin = px(16.0);
        let chip_size = px(26.0);
        let chip_gap = px(8.0);
        let row_len = BUTTON_ROW.len() as i32;
        let row_width = chip_size * row_len + chip_gap * (row_len - 1);

        // Full mode must fit the button row; compact mode only the text.
        let min_width = if compact { px(72.0) } else { row_width + margin * 2 };
        let max_width = px(640.0);
        let width = (text_width.ceil() as i32 + margin * 2 + px(8.0)).clamp(min_width, max_width);

        // Vertical rhythm scales with the font: at 20 px the text box is 44 px tall.
        let text_top = px(12.0);
        let text_height = (font_px * 2.2).round() as i32;
        let text_rect = Rect {
            x: margin,
            y: text_top,
            width: width - margin * 2,
            height: text_height,
        };
        let text_center_y = text_top as f32 + text_height as f32 / 2.0;

        let chip_top = text_top + text_height + px(4.0);
        // Compact keeps the text exactly where it was and only trims the button row.
        let height = if compact { text_top + text_height + px(6.0) } else { chip_top + chip_size + px(10.0) };

        let first_chip_x = (width - row_width) / 2;
        // Compact mode has no buttons: the menu comes back only with Ctrl+S.
        let chips = if compact {
            Vec::new()
        } else {
            BUTTON_ROW
                .iter()
                .enumerate()
                .map(|(index, button)| {
                    let chip = Chip {
                        x: first_chip_x + (chip_size + chip_gap) * index as i32,
                        y: chip_top,
                        size: chip_size,
                    };
                    (*button, chip)
                })
                .collect()
        };

        let swatch_size = px(20.0);
        let swatch_gap = px(8.0);
        let swatch_count = SCHEMES.len() as i32;
        let total_swatches_w = swatch_size * swatch_count + swatch_gap * (swatch_count - 1);
        let first_swatch_x = (width - total_swatches_w) / 2;
        let swatch_top = chip_top + (chip_size - swatch_size) / 2;

        let swatch = |index: usize| Chip {
            x: first_swatch_x + (swatch_size + swatch_gap) * index as i32,
            y: swatch_top,
            size: swatch_size,
        };

        Layout {
            scale,
            compact,
            font_px,
            width,
            height,
            text_rect,
            text_center_y,
            chips,
            swatches: std::array::from_fn(swatch),
        }
    }

    pub fn hit_at(&self, x: i32, y: i32, picker_open: bool) -> Option<Hit> {
        if picker_open {
            if let Some(idx) = self.swatches.iter().position(|chip| chip.contains(x, y)) {
                return Some(Hit::Swatch(idx));
            }
        } else {
            for (button, chip) in &self.chips {
                if chip.contains(x, y) {
                    return Some(Hit::Button(*button));
                }
            }
        }

        // In compact mode the text is not editable, so the whole body stays draggable.
        if !self.compact && self.text_rect.contains(x, y) {
            return Some(Hit::TextArea);
        }

        None
    }
}

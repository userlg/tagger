#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Clone, Copy)]
pub struct ColorScheme {
    pub name: &'static str,
    pub top: Rgb,
    pub bottom: Rgb,
}

pub const DEFAULT_SCHEME: usize = 0;

pub const SCHEMES: [ColorScheme; 7] = [
    ColorScheme { name: "orange", top: Rgb(253, 168, 80), bottom: Rgb(249, 115, 22) },
    ColorScheme { name: "cyan", top: Rgb(103, 232, 249), bottom: Rgb(6, 182, 212) },
    ColorScheme { name: "green", top: Rgb(134, 239, 172), bottom: Rgb(34, 197, 94) },
    ColorScheme { name: "purple", top: Rgb(192, 132, 252), bottom: Rgb(147, 51, 234) },
    ColorScheme { name: "rose", top: Rgb(244, 114, 182), bottom: Rgb(225, 29, 72) },
    ColorScheme { name: "yellow", top: Rgb(253, 224, 71), bottom: Rgb(234, 179, 8) },
    ColorScheme { name: "white", top: Rgb(255, 255, 255), bottom: Rgb(203, 213, 225) },
];

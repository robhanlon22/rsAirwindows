//! Window-local colors shared by full GPUI views and directly painted scenes.
use gpui::WindowAppearance;

/// Opaque sRGB colors as `0xRRGGBB`. Pick a palette for each frame. Signal
/// plots can use the same appearance while keeping their own color scales.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Palette {
    /// Light marks on dark surfaces. Includes vibrant dark windows.
    pub dark: bool,
    /// Main control surface.
    pub surface: u32,
    /// Navigation, scales and status areas.
    pub rail: u32,
    /// Text and control pointers.
    pub ink: u32,
    /// Explanatory text.
    pub secondary: u32,
    /// Status text and category labels.
    pub muted: u32,
    /// Separators between regions.
    pub line: u32,
    /// Unfilled control tracks.
    pub track: u32,
    /// Text fields and recessed tracks.
    pub well: u32,
    /// Raised controls.
    pub button: u32,
    /// Hover and keyboard navigation.
    pub hover: u32,
    /// Readouts and actions.
    pub accent: u32,
    /// Filled travel on dials and faders.
    pub fill: u32,
    /// Frequency controls.
    pub frequency: u32,
    /// Focus and text entry.
    pub focus: u32,
    /// Selected item or latched control.
    pub selected: u32,
    /// Text against the selected color.
    pub on_selected: u32,
    /// Invalid entries and errors.
    pub error: u32,
}

impl Palette {
    /// Blue square. Individual console desks.
    pub fn cobalt(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self {
                dark: true,
                surface: 0x191d26,
                rail: 0x12151c,
                ink: 0xf5f5f7,
                secondary: 0xdbe0e9,
                muted: 0xc2c9d5,
                line: 0x383e49,
                track: 0x747d8c,
                well: 0x0a0d13,
                button: 0x2c323e,
                hover: 0x2e3545,
                error: 0xffb4b6,
                accent: 0xaecbff,
                fill: 0x739efc,
                frequency: 0x81d4e5,
                focus: 0xd1e4ff,
                selected: 0x93b5ff,
                on_selected: 0x111825,
            },
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self {
                dark: false,
                surface: 0xf4f4f2,
                rail: 0xe5e6e7,
                ink: 0x191e26,
                secondary: 0x2b3442,
                muted: 0x394352,
                line: 0xc6cacf,
                track: 0x818895,
                well: 0xffffff,
                button: 0xe0e3e9,
                hover: 0xdce2ee,
                error: 0x861426,
                accent: 0x203988,
                fill: 0x3459c5,
                frequency: 0x084c68,
                focus: 0x10235d,
                selected: 0x334fae,
                on_selected: 0xffffff,
            },
        }
    }

    /// Plum stack. Browsing and editing a collection.
    pub fn plum(appearance: WindowAppearance) -> Self {
        let base = Self::cobalt(appearance);
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self {
                surface: 0x211d24,
                rail: 0x19161b,
                well: 0x100e13,
                line: 0x413943,
                button: 0x352e39,
                hover: 0x3c3040,
                track: 0x847786,
                accent: 0xf2b8da,
                fill: 0xdd87b9,
                frequency: 0xcdbbff,
                focus: 0xffddf1,
                selected: 0xe9a2cc,
                ..base
            },
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self {
                surface: 0xf7f4f4,
                rail: 0xebe6e9,
                ink: 0x241a25,
                line: 0xd1c8ce,
                button: 0xe9dfe6,
                hover: 0xebdde8,
                track: 0x8d808b,
                accent: 0x702354,
                fill: 0x9f437f,
                frequency: 0x4e368c,
                focus: 0x47163e,
                selected: 0x82346e,
                ..base
            },
        }
    }

    /// Jade ring. Meter labels, readings and transport.
    pub fn jade(appearance: WindowAppearance) -> Self {
        let base = Self::cobalt(appearance);
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self {
                surface: 0x172221,
                rail: 0x16201f,
                line: 0x384e49,
                track: 0x6a837d,
                button: 0x20352f,
                hover: 0x293b37,
                accent: 0x84dec1,
                fill: 0x57cba9,
                frequency: 0x88d2e8,
                focus: 0xc8fae8,
                selected: 0x86cfb7,
                on_selected: 0x0c3432,
                ..base
            },
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self {
                surface: 0xf0f5f2,
                rail: 0xe4ece8,
                ink: 0x142623,
                line: 0xb6c8c1,
                button: 0xdcece6,
                hover: 0xd8e9e3,
                track: 0x738780,
                accent: 0x004e44,
                fill: 0x087d6c,
                frequency: 0x084c68,
                focus: 0x073e39,
                selected: 0x075d52,
                ..base
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::WindowAppearance::{Dark, Light, VibrantDark, VibrantLight};

    fn contrast(a: u32, b: u32) -> f64 {
        fn luminance(rgb: u32) -> f64 {
            let [_, r, g, b] = rgb.to_be_bytes().map(|v| {
                let s = f64::from(v) / 255.;
                if s <= 0.04045 {
                    s / 12.92
                } else {
                    ((s + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        }
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn text_controls_and_selections_remain_legible() {
        for palette in [Palette::cobalt, Palette::plum, Palette::jade] {
            for (mode, vibrant, dark) in [(Dark, VibrantDark, true), (Light, VibrantLight, false)] {
                let p = palette(mode);
                assert_eq!(p.dark, dark);
                assert_eq!(palette(vibrant), p);
                for bg in [p.surface, p.rail, p.well, p.button, p.hover] {
                    for text in [
                        p.ink,
                        p.secondary,
                        p.muted,
                        p.accent,
                        p.frequency,
                        p.focus,
                        p.error,
                    ] {
                        assert!(contrast(text, bg) >= 7., "{text:06x} on {bg:06x}");
                    }
                }
                assert!(contrast(p.on_selected, p.selected) >= 7.);
                assert!(contrast(p.selected, p.rail) >= 3.);
                for mark in [p.track, p.fill] {
                    assert!(contrast(mark, p.surface) >= 3.);
                }
            }
        }
    }
}

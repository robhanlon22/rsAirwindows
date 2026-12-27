//! X11 plug-ins use their screen's theme. No desktop processes, global
//! callbacks or bus workers can survive the window that requested it.
use gpui::WindowAppearance;

pub(super) fn theme(name: &str) -> Option<WindowAppearance> {
    let name = name.trim();
    if name.is_empty() {
        None
    } else if name.to_ascii_lowercase().contains("dark") {
        Some(WindowAppearance::Dark)
    } else {
        Some(WindowAppearance::Light)
    }
}

// https://specifications.freedesktop.org/xsettings/latest/
// Names and strings are padded to 32 bits. The settings manager's byte
// order can differ from ours. A malformed record rejects the whole list.
pub(super) fn settings(mut data: &[u8]) -> Option<WindowAppearance> {
    fn word(data: &mut &[u8]) -> Option<[u8; 4]> {
        data.split_off(..4)?.try_into().ok()
    }
    fn string<'a>(data: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
        data.split_off(..n.checked_next_multiple_of(4)?)?.get(..n)
    }
    let little = match data.first()? {
        0 => true,
        1 => false,
        _ => return None,
    };
    let long = |bytes| {
        if little {
            u32::from_le_bytes(bytes)
        } else {
            u32::from_be_bytes(bytes)
        }
    };
    data = data.get(8..)?;
    let count = long(word(&mut data)?);
    let mut named = None;
    let mut prefer_dark = false;
    for _ in 0..count {
        let [kind, _, a, b] = word(&mut data)?;
        let len = if little {
            u16::from_le_bytes([a, b])
        } else {
            u16::from_be_bytes([a, b])
        };
        let key = string(&mut data, usize::from(len))?;
        data = data.get(4..)?; // last change serial
        match kind {
            0 => {
                let value = long(word(&mut data)?);
                if key == b"Gtk/ApplicationPreferDarkTheme" {
                    prefer_dark = value == 1;
                }
            }
            1 => {
                let len = long(word(&mut data)?) as usize;
                let value = string(&mut data, len)?;
                if key == b"Net/ThemeName" {
                    named = theme(std::str::from_utf8(value).ok()?);
                }
            }
            2 => data = data.get(8..)?,
            _ => return None,
        }
    }
    if prefer_dark {
        Some(WindowAppearance::Dark)
    } else {
        named
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes_and_incomplete_properties() {
        assert_eq!(theme("Adwaita:dark"), Some(WindowAppearance::Dark));
        assert_eq!(theme("BreezeLight"), Some(WindowAppearance::Light));
        let property =
            b"\0\0\0\0\0\0\0\0\x01\0\0\0\x01\0\x0d\0Net/ThemeName\0\0\0\0\0\0\0\x07\0\0\0Adwaita\0";
        assert_eq!(settings(property), Some(WindowAppearance::Light));
        for i in 0..property.len() {
            assert_eq!(settings(&property[..i]), None);
        }
        let big = b"\x01\0\0\0\0\0\0\0\0\0\0\x01\x01\0\0\x0dNet/ThemeName\0\0\0\0\0\0\0\0\0\0\x0aBreezeDark\0\0";
        assert_eq!(settings(big), Some(WindowAppearance::Dark));
    }
}

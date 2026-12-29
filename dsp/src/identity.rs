//! Native identifiers use only the effect's canonical name. Parameter labels,
//! ordering and display text never participate in the key.
use crate::descriptor::{Metadata, VENDOR};

// FNV-1a 64 over the bytes of Metadata::id(). Pin the algorithm and byte
// order here instead of relying on the compiler's choice of string hash.
const fn extend(mut hash: u64, bytes: &[u8]) -> u64 {
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    hash
}

pub(super) const fn key(name: &str) -> [u8; 8] {
    let bytes = name.as_bytes();
    assert!(!bytes.is_empty(), "a processor needs a name");
    let mut i = 0;
    while i < bytes.len() {
        assert!(
            bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-',
            "invalid effect name"
        );
        i += 1;
    }
    let namespace = extend(0xcbf2_9ce4_8422_2325, VENDOR.as_bytes());
    extend(extend(namespace, b"."), bytes).to_be_bytes()
}

const fn au_version(major: &str, minor: &str, patch: &str) -> u32 {
    match (
        u16::from_str_radix(major, 10),
        u8::from_str_radix(minor, 10),
        u8::from_str_radix(patch, 10),
    ) {
        (Ok(major), Ok(minor), Ok(patch)) => {
            let [hi, lo] = major.to_be_bytes();
            u32::from_be_bytes([hi, lo, minor, patch])
        }
        _ => panic!("workspace release does not fit an AU component version"),
    }
}

impl Metadata {
    /// The suite's Audio Component version, packed as 0xMMMMmmDD.
    pub const AU_VERSION: u32 = au_version(
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH"),
    );

    /// Set the native release from a plug-in crate's Cargo version. The
    /// release never changes class IDs, bundle identifiers or preset keys.
    ///
    /// # Panics
    /// Panics if the decimal components do not fit the AU version fields
    /// (16, 8 and 8 bits respectively).
    pub const fn with_version(mut self, major: &'static str, minor: &str, patch: &str) -> Self {
        self.version = major;
        self.au_version = au_version(major, minor, patch);
        self
    }

    /// Qualified effect ID, also used as the CLAP descriptor ID.
    pub fn id(&self) -> String {
        format!("{VENDOR}.{}", self.name)
    }

    /// AUv2 subtype, the last four base-36 digits of the binary key.
    pub const fn au_subtype(&self) -> [u8; 4] {
        subtype(u64::from_be_bytes(self.key))
    }

    /// AUv3 subtype. Hash the same identity with the suffix `.AUv3` so a
    /// host can list both the extension and the individual AUv2 component.
    pub const fn auv3_subtype(&self) -> [u8; 4] {
        subtype(extend(u64::from_be_bytes(self.key), b".AUv3"))
    }
}

const fn subtype(mut value: u64) -> [u8; 4] {
    const DIGITS: &[u8; 36] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut code = [0; 4];
    let mut i = code.len();
    while i > 0 {
        i -= 1;
        code[i] = DIGITS[(value % 36) as usize];
        value /= 36;
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_release_does_not_change_identity() {
        const EFFECT: Metadata = Metadata::mono("Example", &[]);
        const STAMPED: Metadata = EFFECT.with_version("513", "3", "4");
        assert_eq!(EFFECT.version, env!("CARGO_PKG_VERSION_MAJOR"));
        assert_eq!(EFFECT.au_version, Metadata::AU_VERSION);
        assert_eq!(STAMPED.version, "513");
        assert_eq!(STAMPED.au_version, 0x0201_0304);
        assert_eq!(STAMPED.id(), EFFECT.id());
        assert_eq!(STAMPED.key, EFFECT.key);
        assert_eq!(STAMPED.au_subtype(), EFFECT.au_subtype());
        assert_eq!(STAMPED.auv3_subtype(), EFFECT.auv3_subtype());
    }

    #[test]
    fn native_identity_is_stable() {
        const EXAMPLE: Metadata = Metadata::stereo("PurestGain", &[]);
        assert_eq!(EXAMPLE.id(), "rsAirwindows.PurestGain");
        assert_eq!(EXAMPLE.key, 0xa593_381b_5edf_5069_u64.to_be_bytes());
        assert_eq!(EXAMPLE.au_subtype(), *b"D9PL");
        assert_eq!(EXAMPLE.auv3_subtype(), *b"PHXO");
    }
}

//! The public half of the owner's update key. `brisk-release keygen` prints the line to paste
//! here. Until then Brisk has no key and never checks for updates.

pub const UPDATE_PUBLIC_KEY: Option<[u8; 32]> = None;

/// 64 hex characters to 32 bytes, at compile time (a bad key stops the build).
#[allow(dead_code)]
pub const fn hex32(s: &str) -> [u8; 32] {
    const fn nibble(c: u8) -> u8 {
        match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            b'A'..=b'F' => c - b'A' + 10,
            _ => panic!("update key: not a hex character"),
        }
    }
    let b = s.as_bytes();
    assert!(b.len() == 64, "update key: needs 64 hex characters");
    let mut out = [0u8; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = nibble(b[2 * i]) << 4 | nibble(b[2 * i + 1]);
        i += 1;
    }
    out
}

//! The executable of the overlay, read as a file: no test starts it, since it would open windows
//! on the desktop of whoever runs the tests.

use std::fs;

/// The subsystem of the Windows executable at `path`, read from its PE header.
fn subsystem(path: &str) -> u16 {
    let image = fs::read(path).unwrap();
    let word = |at: usize| u16::from_le_bytes([image[at], image[at + 1]]);
    let pe = usize::from(word(0x3c)) | usize::from(word(0x3e)) << 16;
    assert_eq!(&image[pe..pe + 4], b"PE\0\0");
    // after the signature, the file header (20 bytes), then the optional header, whose
    // subsystem is at 68 bytes
    word(pe + 4 + 20 + 68)
}

#[test]
fn the_overlay_opens_no_console_above_the_game() {
    const WINDOWS_GUI: u16 = 2;
    assert_eq!(subsystem(env!("CARGO_BIN_EXE_d2r-overlay")), WINDOWS_GUI);
}

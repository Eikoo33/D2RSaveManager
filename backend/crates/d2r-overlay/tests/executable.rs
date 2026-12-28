//! The executable of the overlay, read as a file: no test starts it, since it would open windows
//! on the desktop of whoever runs the tests.

use std::fs;

use d2r_test_tag::tag;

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

#[tag(integration)]
#[test]
fn the_overlay_opens_no_console_above_the_game() {
    const WINDOWS_GUI: u16 = 2;
    assert_eq!(subsystem(env!("CARGO_BIN_EXE_d2r-overlay")), WINDOWS_GUI);
}

/// Whether `image` holds the bytes `part`.
fn holds(image: &[u8], part: &[u8]) -> bool {
    image.windows(part.len()).any(|window| window == part)
}

/// The images of the Windows icon file at `path`, as an executable that embeds it holds them.
fn images_of(path: &str) -> Vec<Vec<u8>> {
    let icon = fs::read(path).unwrap();
    let dword = |at: usize| u32::from_le_bytes(icon[at..at + 4].try_into().unwrap()) as usize;
    let count = usize::from(u16::from_le_bytes([icon[4], icon[5]]));
    // after the header (6 bytes), one entry of 16 bytes per image: its size, then its place
    (0..count)
        .map(|index| 6 + 16 * index)
        .map(|entry| icon[dword(entry + 12)..][..dword(entry + 8)].to_vec())
        .collect()
}

#[tag(integration)]
#[test]
fn the_overlay_carries_the_icon_of_the_application() {
    let icon = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../d2r-server/icons/d2r-save-manager.ico"
    );
    let images = images_of(icon);
    let program = fs::read(env!("CARGO_BIN_EXE_d2r-overlay")).unwrap();
    let carried: Vec<bool> = images.iter().map(|image| holds(&program, image)).collect();
    assert_eq!(carried, [true; 6]);
}

//! The program's icon, for the tray.

use std::error::Error;
use std::io::Cursor;

use png::Decoder;
use tray_icon::Icon;

/// An image with four channels of 8 bits, as [`Icon::from_rgba`] takes it.
const IMAGE: &[u8] = include_bytes!("../../../assets/app.png");

/// Returns the program's icon.
///
/// # Errors
/// Why the image could not be read.
pub fn program_icon() -> Result<Icon, Box<dyn Error>> {
    let mut reader = Decoder::new(Cursor::new(IMAGE)).read_info()?;
    let size = reader
        .output_buffer_size()
        .ok_or("the image is too large")?;

    let mut pixels = vec![0; size];
    let image = reader.next_frame(&mut pixels)?;

    Ok(Icon::from_rgba(pixels, image.width, image.height)?)
}

#[cfg(test)]
mod tests;

//! ImageHash vertical dHash. Each bit records a strict increase in luminance
//! from one row to the next, scanning left to right and then top to bottom.

use perceptual_core::pixels::{gray_lanczos, pack_hex};

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    const SIZE: usize = 8;
    let gray = gray_lanczos(image, SIZE, SIZE + 1);
    let bits = gray[SIZE..]
        .iter()
        .zip(&gray)
        .map(|(below, above)| below > above);
    vec![pack_hex(bits)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_rising_edges_set_bits_in_row_order() {
        let mut pixels = [0u8; 8 * 9 * 3];
        for (x, y) in [(0, 1), (6, 3), (7, 8)] {
            let start = (y * 8 + x) * 3;
            pixels[start..start + 3].fill(255);
        }
        let image = crate::Rgb {
            width: 8,
            height: 9,
            pixels: &pixels,
        };
        assert_eq!(hash(&image), ["8000020000000001"]);
    }
}

//! The temperature as an icon. Digits out of straight strokes on whole pixels, so that they stay sharp at 16 px.

/// The strokes of each digit, as bits: top, upper right, lower right, bottom, lower left, upper left, middle.
const DIGITS: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];

type Colour = [u8; 3];

/// The same limits and colours as in the app: `--text`, `--warn` and `--crit` in `tokens.css`.
fn colour(temp_c: u32, light: bool) -> Colour {
    match (temp_c, light) {
        (..75, false) => [0xf4, 0xf5, 0xf8],
        (..75, true) => [0x16, 0x18, 0x1d],
        (75..90, false) => [0xf2, 0xb8, 0x4b],
        (75..90, true) => [0x8a, 0x5a, 0x00],
        (_, false) => [0xff, 0x6b, 0x64],
        (_, true) => [0xc6, 0x28, 0x28],
    }
}

/// Red, green, blue and opacity of `size` by `size` pixels. `light` is the colour of the taskbar.
pub fn draw(temp_c: u32, size: u32, light: bool) -> Vec<u8> {
    let digits: Vec<usize> =
        temp_c.min(999).to_string().bytes().map(|b| usize::from(b - b'0')).collect();
    let count = digits.len().max(2) as u32;
    let gap = (size / if count == 2 { 8 } else { 16 }).max(1);
    let width = (size - gap * (count - 1)) / count;
    let stroke = (size / 8).min(width / 3).max(1);
    // The middle stroke lies in the middle: both halves need the same height.
    let half = (size * 7 / 8 - stroke) / 2;
    let height = 2 * half + stroke;
    let used = width * digits.len() as u32 + gap * (digits.len() as u32 - 1);
    let (left, top) = ((size - used) / 2, (size - height) / 2);

    let mut pixels = vec![0; (size * size * 4) as usize];
    let [red, green, blue] = colour(temp_c, light);
    let mut fill = |x: u32, y: u32, wide: u32, high: u32| {
        for y in y..y + high {
            for x in x..x + wide {
                let at = ((y * size + x) * 4) as usize;
                pixels[at..at + 4].copy_from_slice(&[red, green, blue, 255]);
            }
        }
    };
    for (place, digit) in digits.into_iter().enumerate() {
        let x = left + place as u32 * (width + gap);
        let (right, middle, bottom) = (x + width - stroke, top + half, top + 2 * half);
        let strokes = [
            (x, top, width, stroke),
            (right, top, stroke, half + stroke),
            (right, middle, stroke, half + stroke),
            (x, bottom, width, stroke),
            (x, middle, stroke, half + stroke),
            (x, top, stroke, half + stroke),
            (x, middle, width, stroke),
        ];
        for (bit, (x, y, wide, high)) in strokes.into_iter().enumerate() {
            if DIGITS[digit] >> bit & 1 == 1 {
                fill(x, y, wide, high);
            }
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(temp_c: u32, size: u32) -> String {
        let row = |row: &[u8]| -> String {
            row.chunks(4).map(|p| if p[3] == 255 { '#' } else { '.' }).collect::<String>() + "\n"
        };
        draw(temp_c, size, false).chunks(size as usize * 4).map(row).collect()
    }

    #[test]
    fn two_digits_fill_the_smallest_icon() {
        let expected = "\
................
#######..##...##
#######..##...##
.....##..##...##
.....##..##...##
.....##..##...##
.....##..##...##
.....##..#######
.....##..#######
.....##.......##
.....##.......##
.....##.......##
.....##.......##
.....##.......##
.....##.......##
................
";
        // The first row tells how high it is.
        assert_eq!(picture(74, 16), expected, "\n{}", picture(74, 16));
    }

    #[test]
    fn every_number_fits_and_looks_different_at_every_scale() {
        for size in [16, 20, 24, 28, 32, 40, 48] {
            let all: std::collections::HashSet<_> = (0..130).map(|t| picture(t, size)).collect();
            assert_eq!(all.len(), 130, "{size}");
        }
        println!("{}\n{}", picture(58, 20), picture(100, 16));
    }

    #[test]
    fn warmer_when_hot_and_readable_on_both_taskbars() {
        for light in [false, true] {
            let [cool, warm, hot] = [74, 75, 90].map(|t| colour(t, light));
            assert!(cool != warm && warm != hot);
        }
        let bright = |c: Colour| c.iter().map(|v| u32::from(*v)).sum::<u32>();
        for temp in [40, 80, 95] {
            assert!(bright(colour(temp, false)) > 384 && bright(colour(temp, true)) < 384);
        }
    }
}

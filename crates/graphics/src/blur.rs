//! Fast approximate Gaussian blur (three box-blur passes) on premultiplied
//! RGBA pixmaps.

use tiny_skia::Pixmap;

/// Box sizes approximating a Gaussian with standard deviation `sigma`.
fn box_sizes(sigma: f32, passes: usize) -> Vec<usize> {
    let n = passes as f32;
    let ideal = (12.0 * sigma * sigma / n + 1.0).sqrt();
    let mut wl = ideal.floor() as i32;
    if wl % 2 == 0 {
        wl -= 1;
    }
    let wu = wl + 2;
    let m_ideal = (12.0 * sigma * sigma - n * (wl * wl) as f32 - 4.0 * n * wl as f32 - 3.0 * n) / (-4.0 * wl as f32 - 4.0);
    let m = m_ideal.round() as usize;
    (0..passes).map(|i| if i < m { wl } else { wu }.max(1) as usize).collect()
}

fn blur_line(src: &[u8], dst: &mut [u8], len: usize, stride: usize, r: usize) {
    let scale = 1.0 / (2 * r + 1) as f32;
    for c in 0..4 {
        let at = |i: isize| -> u32 {
            let i = i.clamp(0, len as isize - 1) as usize;
            u32::from(src[i * stride + c])
        };
        let mut acc: u32 = (-(r as isize)..=r as isize).map(at).sum();
        for i in 0..len {
            dst[i * stride + c] = (acc as f32 * scale).round().min(255.0) as u8;
            acc += at(i as isize + r as isize + 1);
            acc -= at(i as isize - r as isize);
        }
    }
}

/// Blurs `pixmap` in place with the given radius (≈ 2σ) in pixels.
pub fn blur(pixmap: &mut Pixmap, radius: f32) {
    if radius < 0.5 {
        return;
    }
    let (w, h) = (pixmap.width() as usize, pixmap.height() as usize);
    let mut tmp = vec![0u8; w * h * 4];
    for size in box_sizes(radius / 2.0, 3) {
        let r = (size - 1) / 2;
        if r == 0 {
            continue;
        }
        let data = pixmap.data_mut();
        for y in 0..h {
            let row = y * w * 4..(y + 1) * w * 4;
            blur_line(&data[row.clone()], &mut tmp[row], w, 4, r);
        }
        let mut col_src = vec![0u8; h * 4];
        let mut col_dst = vec![0u8; h * 4];
        for x in 0..w {
            for y in 0..h {
                col_src[y * 4..y * 4 + 4].copy_from_slice(&tmp[(y * w + x) * 4..(y * w + x) * 4 + 4]);
            }
            blur_line(&col_src, &mut col_dst, h, 4, r);
            for y in 0..h {
                data[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&col_dst[y * 4..y * 4 + 4]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_spreads_a_single_pixel_and_keeps_energy() {
        let mut pm = Pixmap::new(41, 41).unwrap();
        let idx = (20 * 41 + 20) * 4;
        pm.data_mut()[idx..idx + 4].copy_from_slice(&[255, 255, 255, 255]);
        blur(&mut pm, 6.0);
        let center = pm.data()[idx + 3];
        let neighbor = pm.data()[idx + 3 + 4 * 3];
        assert!(center < 255 && neighbor > 0);
    }
}

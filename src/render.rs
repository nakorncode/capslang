//! Pixels of the input source pill: a capsule with one segment per language and a sliding
//! highlight. Shapes are computed per pixel from signed distances, labels come from GDI text.

use std::ffi::c_void;
use std::iter::once;
use std::mem::{size_of, zeroed};
use std::ptr::{null_mut, write_bytes};

use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW, GdiFlush,
    SelectObject, SetBkMode, SetTextColor, ANTIALIASED_QUALITY, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, DT_CENTER, DT_NOPREFIX,
    DT_SINGLELINE, DT_VCENTER, FF_DONTCARE, FW_SEMIBOLD, OUT_DEFAULT_PRECIS, TRANSPARENT,
};

/// A rendered pill. `pixels` are premultiplied BGRA values as 0xAARRGGBB, top-down.
pub struct Picture {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u32>,
    /// The capsule inside the picture, excluding the shadow margin.
    pub pill: RECT,
}

/// Width of one language segment in DIP.
const SEGMENT: f32 = 36.0;
/// Space between the capsule edge and the segments, in DIP.
const PADDING: f32 = 2.0;
/// Height of the highlight in DIP.
const HIGHLIGHT_HEIGHT: f32 = 24.0;
/// Height of the capsule in DIP.
const CAPSULE_HEIGHT: f32 = 28.0;
/// Em height of the label font in DIP.
const FONT_HEIGHT: f32 = 13.0;
/// Blur of the drop shadow in DIP.
const SHADOW_BLUR: f32 = 8.0;
/// Downward offset of the drop shadow in DIP.
const SHADOW_OFFSET: f32 = 2.0;
/// Empty space around the capsule that holds the shadow, in DIP.
const SHADOW_MARGIN: f32 = 12.0;
/// Font face of the labels.
const FONT_FACE: &str = "Segoe UI";

/// Colours and alphas of one theme. Colours are 0..1 per channel.
struct Theme {
    capsule: [f32; 3],
    capsule_alpha: f32,
    border: [f32; 3],
    border_alpha: f32,
    highlight: [f32; 3],
    active: [f32; 3],
    inactive: [f32; 3],
    shadow_alpha: f32,
}

impl Theme {
    fn light() -> Theme {
        Theme {
            capsule: rgb(0xF7F7F7),
            capsule_alpha: 0.98,
            border: [0.0, 0.0, 0.0],
            border_alpha: 0.10,
            highlight: rgb(0x007AFF),
            active: rgb(0xFFFFFF),
            inactive: rgb(0x1C1C1E),
            shadow_alpha: 0.22,
        }
    }

    fn dark() -> Theme {
        Theme {
            capsule: rgb(0x2C2C2E),
            capsule_alpha: 0.98,
            border: [1.0, 1.0, 1.0],
            border_alpha: 0.14,
            highlight: rgb(0x0A84FF),
            active: rgb(0xFFFFFF),
            inactive: rgb(0xEBEBF0),
            shadow_alpha: 0.40,
        }
    }
}

/// Splits a 0xRRGGBB value into 0..1 channels.
fn rgb(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 0xFF) as f32 / 255.0,
        ((hex >> 8) & 0xFF) as f32 / 255.0,
        (hex & 0xFF) as f32 / 255.0,
    ]
}

/// Premultiplied colour as alpha, red, green, blue, each 0..1.
type Premul = [f32; 4];

/// Signed distance from a point to a rounded box with the given edges. The corner radius is half
/// the shorter side, so a wide box is a capsule. Negative inside, zero on the edge.
pub fn capsule_distance(x: f32, y: f32, left: f32, top: f32, right: f32, bottom: f32) -> f32 {
    let half_w = (right - left) * 0.5;
    let half_h = (bottom - top) * 0.5;
    let radius = half_w.min(half_h);
    let qx = (x - (left + right) * 0.5).abs() - (half_w - radius);
    let qy = (y - (top + bottom) * 0.5).abs() - (half_h - radius);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - radius
}

/// Anti-aliased fill coverage of a pixel whose centre is `distance` from the edge.
pub fn coverage(distance: f32) -> f32 {
    (0.5 - distance).clamp(0.0, 1.0)
}

/// Coverage of a band `width` wide just inside the edge.
pub fn ring_coverage(distance: f32, width: f32) -> f32 {
    coverage(distance) - coverage(distance + width)
}

/// Coverage of a soft shadow edge with standard deviation `sigma` (logistic approximation of the
/// Gaussian CDF).
pub fn shadow_coverage(distance: f32, sigma: f32) -> f32 {
    1.0 / (1.0 + (1.702 * distance / sigma).exp())
}

/// Premultiplied colour of `rgb` at `alpha`.
fn premul(rgb: [f32; 3], alpha: f32) -> Premul {
    [alpha, rgb[0] * alpha, rgb[1] * alpha, rgb[2] * alpha]
}

/// Porter-Duff "over" for premultiplied colours.
pub fn over(dst: Premul, src: Premul) -> Premul {
    let keep = 1.0 - src[0];
    std::array::from_fn(|i| src[i] + dst[i] * keep)
}

/// Linear blend of two colours, `t` = 0 gives `from` and `t` = 1 gives `to`.
pub fn mix(from: [f32; 3], to: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t)
}

/// Packs a premultiplied colour into 0xAARRGGBB with rounding.
pub fn pack(p: Premul) -> u32 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    (byte(p[0]) << 24) | (byte(p[1]) << 16) | (byte(p[2]) << 8) | byte(p[3])
}

/// Physical geometry of the pill for a number of languages at one scale.
struct Metrics {
    scale: f32,
    width: i32,
    height: i32,
    pill: RECT,
    pad: f32,
    seg: f32,
    cap_h: f32,
    hl_h: f32,
}

impl Metrics {
    fn new(count: usize, scale: f32) -> Metrics {
        let margin = (SHADOW_MARGIN * scale).round() as i32;
        let pill_w = ((2.0 * PADDING + count as f32 * SEGMENT) * scale).round() as i32;
        let pill_h = (CAPSULE_HEIGHT * scale).round() as i32;
        Metrics {
            scale,
            width: pill_w + 2 * margin,
            height: pill_h + 2 * margin,
            pill: RECT {
                left: margin,
                top: margin,
                right: margin + pill_w,
                bottom: margin + pill_h,
            },
            pad: PADDING * scale,
            seg: SEGMENT * scale,
            cap_h: CAPSULE_HEIGHT * scale,
            hl_h: HIGHLIGHT_HEIGHT * scale,
        }
    }

    /// Edges (left, top, right, bottom) of the highlight at `position` in segment units.
    fn highlight_box(&self, position: f32) -> [f32; 4] {
        let left = self.pill.left as f32 + self.pad + position * self.seg;
        let top = self.pill.top as f32 + (self.cap_h - self.hl_h) * 0.5;
        [left, top, left + self.seg, top + self.hl_h]
    }
}

/// Coverage of every label, one byte per picture pixel. Labels are drawn white on black with GDI
/// in a 32-bit section, and the green channel is the mask.
fn label_mask(labels: &[String], m: &Metrics) -> Vec<u8> {
    let count = (m.width * m.height) as usize;
    let mut mask = vec![0u8; count];
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: m.width,
            biHeight: -m.height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        };
        let mut bits: *mut c_void = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            DeleteDC(dc);
            return mask;
        }
        write_bytes(bits as *mut u8, 0, count * 4);
        let old_bitmap = SelectObject(dc, bitmap);
        let face: Vec<u16> = FONT_FACE.encode_utf16().chain(once(0)).collect();
        let font = CreateFontW(
            -(FONT_HEIGHT * m.scale).round() as i32,
            0,
            0,
            0,
            FW_SEMIBOLD as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            ANTIALIASED_QUALITY as u32,
            (DEFAULT_PITCH | FF_DONTCARE) as u32,
            face.as_ptr(),
        );
        let old_font = SelectObject(dc, font);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, 0x00FF_FFFF);
        for (i, label) in labels.iter().enumerate() {
            let left = m.pill.left as f32 + m.pad + i as f32 * m.seg;
            let mut rect = RECT {
                left: left.round() as i32,
                top: m.pill.top,
                right: (left + m.seg).round() as i32,
                bottom: m.pill.bottom,
            };
            let text: Vec<u16> = label.encode_utf16().collect();
            DrawTextW(
                dc,
                text.as_ptr(),
                text.len() as i32,
                &mut rect,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
            );
        }
        GdiFlush();
        let pixels = std::slice::from_raw_parts(bits as *const u32, count);
        for (out, &px) in mask.iter_mut().zip(pixels.iter()) {
            *out = ((px >> 8) & 0xFF) as u8;
        }
        SelectObject(dc, old_font);
        DeleteObject(font);
        SelectObject(dc, old_bitmap);
        DeleteObject(bitmap);
        DeleteDC(dc);
    }
    mask
}

/// Draws the pill with `labels` and the highlight at `highlight` segment units. `scale` is dpi/96.
pub fn render(labels: &[String], highlight: f32, dark: bool, scale: f32) -> Picture {
    let theme = if dark { Theme::dark() } else { Theme::light() };
    let m = Metrics::new(labels.len(), scale);
    let mask = label_mask(labels, &m);
    let [hl_left, hl_top, hl_right, hl_bottom] = m.highlight_box(highlight);
    let pill = m.pill;
    let (left, top) = (pill.left as f32, pill.top as f32);
    let (right, bottom) = (pill.right as f32, pill.bottom as f32);
    let shadow_offset = SHADOW_OFFSET * scale;
    let shadow_sigma = SHADOW_BLUR * 0.5 * scale;
    let mut pixels = Vec::with_capacity(mask.len());
    for y in 0..m.height {
        for x in 0..m.width {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let distance = capsule_distance(px, py, left, top, right, bottom);
            let shadow = capsule_distance(px, py - shadow_offset, left, top, right, bottom);
            let mut dst: Premul = [0.0; 4];
            let shadow_alpha = theme.shadow_alpha * shadow_coverage(shadow, shadow_sigma);
            dst = over(dst, premul([0.0; 3], shadow_alpha));
            dst = over(dst, premul(theme.capsule, theme.capsule_alpha * coverage(distance)));
            // One physical pixel of border, just inside the capsule edge.
            let border = ring_coverage(distance, 1.0) * theme.border_alpha;
            dst = over(dst, premul(theme.border, border));
            let highlight_distance =
                capsule_distance(px, py, hl_left, hl_top, hl_right, hl_bottom);
            let highlight_cover = coverage(highlight_distance);
            dst = over(dst, premul(theme.highlight, highlight_cover));
            let text_alpha = mask[(y * m.width + x) as usize] as f32 / 255.0;
            if text_alpha > 0.0 {
                let colour = mix(theme.inactive, theme.active, highlight_cover);
                dst = over(dst, premul(colour, text_alpha));
            }
            pixels.push(pack(dst));
        }
    }
    Picture {
        width: m.width,
        height: m.height,
        pixels,
        pill,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Writes the picture as a top-down 32-bit BMP, composited over an opaque background.
    fn write_bmp(path: &Path, picture: &Picture, background: [u8; 3]) {
        let size = (picture.pixels.len() * 4) as u32;
        let mut out = Vec::with_capacity(54 + size as usize);
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&(54 + size).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&picture.width.to_le_bytes());
        out.extend_from_slice(&(-picture.height).to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&[0u8; 16]);
        for &px in &picture.pixels {
            let inv = 1.0 - (px >> 24) as f32 / 255.0;
            let channel = |shift: u32, bg: u8| {
                (((px >> shift) & 0xFF) as f32 + bg as f32 * inv).round().min(255.0) as u8
            };
            out.push(channel(0, background[2]));
            out.push(channel(8, background[1]));
            out.push(channel(16, background[0]));
            out.push(255);
        }
        std::fs::write(path, out).expect("failed to write preview BMP");
    }

    #[test]
    fn render_capsule_distance_is_negative_inside() {
        assert!(capsule_distance(20.0, 14.0, 0.0, 0.0, 40.0, 28.0) < 0.0);
    }

    #[test]
    fn render_capsule_distance_is_zero_on_edge() {
        assert!(capsule_distance(0.0, 14.0, 0.0, 0.0, 40.0, 28.0).abs() < 1e-4);
    }

    #[test]
    fn render_capsule_distance_is_positive_outside() {
        assert!(capsule_distance(-3.0, 14.0, 0.0, 0.0, 40.0, 28.0) > 0.0);
    }

    #[test]
    fn render_capsule_end_is_round_so_box_corner_is_outside() {
        assert!(capsule_distance(0.5, 0.5, 0.0, 0.0, 40.0, 28.0) > 0.0);
    }

    #[test]
    fn render_coverage_is_one_inside_half_on_edge_zero_outside() {
        assert_eq!(coverage(-1.0), 1.0);
        assert!((coverage(0.0) - 0.5).abs() < 1e-6);
        assert_eq!(coverage(1.0), 0.0);
    }

    #[test]
    fn render_ring_is_zero_deep_inside_and_outside() {
        assert_eq!(ring_coverage(-5.0, 1.0), 0.0);
        assert_eq!(ring_coverage(5.0, 1.0), 0.0);
    }

    #[test]
    fn render_ring_is_full_one_pixel_band_at_edge() {
        assert_eq!(ring_coverage(-0.5, 1.0), 1.0);
    }

    #[test]
    fn render_shadow_is_half_on_edge_and_fades_outside() {
        assert!((shadow_coverage(0.0, 4.0) - 0.5).abs() < 1e-6);
        assert!(shadow_coverage(-4.0, 4.0) > 0.5);
        assert!(shadow_coverage(4.0, 4.0) < 0.5);
    }

    #[test]
    fn render_over_opaque_source_replaces_destination() {
        let dst = [1.0, 0.0, 0.0, 1.0];
        let src = [1.0, 0.0, 1.0, 0.0];
        assert_eq!(over(dst, src), src);
    }

    #[test]
    fn render_over_transparent_source_keeps_destination() {
        let dst = [1.0, 0.2, 0.4, 0.6];
        assert_eq!(over(dst, [0.0; 4]), dst);
    }

    #[test]
    fn render_over_half_black_on_white_is_grey() {
        let out = over([1.0, 1.0, 1.0, 1.0], premul([0.0; 3], 0.5));
        assert!((out[1] - 0.5).abs() < 1e-6);
        assert_eq!(out[0], 1.0);
    }

    #[test]
    fn render_mix_gives_ends_and_middle() {
        let from = [0.0, 0.0, 0.0];
        let to = [1.0, 1.0, 1.0];
        assert_eq!(mix(from, to, 0.0), from);
        assert_eq!(mix(from, to, 1.0), to);
        assert!((mix(from, to, 0.5)[2] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn render_pack_opaque_white_and_half_red() {
        assert_eq!(pack([1.0, 1.0, 1.0, 1.0]), 0xFFFF_FFFF);
        assert_eq!(pack([0.5, 0.5, 0.0, 0.0]), 0x8080_0000);
    }

    #[test]
    fn render_metrics_two_labels_at_one_scale() {
        let m = Metrics::new(2, 1.0);
        assert_eq!(m.pill.right - m.pill.left, 76);
        assert_eq!(m.pill.bottom - m.pill.top, 28);
        assert_eq!(m.width, 100);
        assert_eq!(m.height, 52);
    }

    #[test]
    fn render_metrics_scale_with_dpi() {
        let m = Metrics::new(2, 2.0);
        assert_eq!(m.pill.right - m.pill.left, 152);
        assert_eq!(m.pill.left, 24);
    }

    #[test]
    fn render_highlight_box_slides_by_segment() {
        let m = Metrics::new(2, 1.0);
        assert_eq!(m.highlight_box(0.0)[0], 14.0);
        assert_eq!(m.highlight_box(1.0)[0], 50.0);
        assert_eq!(m.highlight_box(0.5)[0], 32.0);
        assert_eq!(m.highlight_box(0.0)[2] - m.highlight_box(0.0)[0], 36.0);
    }

    #[test]
    #[ignore]
    fn render_preview_pictures() {
        let Ok(dir) = std::env::var("CAPSLANG_PREVIEW_DIR") else {
            return;
        };
        let labels = vec!["EN".to_string(), "TH".to_string()];
        let cases = [
            ("light-1.0", false, 1.0, [255, 255, 255]),
            ("dark-1.0", true, 1.0, [0x1E, 0x1E, 0x1E]),
            ("light-0.5", false, 0.5, [255, 255, 255]),
        ];
        for (name, dark, position, background) in cases {
            let picture = render(&labels, position, dark, 4.0);
            let path = Path::new(&dir).join(format!("pill-{name}.bmp"));
            write_bmp(&path, &picture, background);
        }
    }
}

//! The box behind the tooltip (Craftorio fork). Two looks, picked in the settings:
//! - `Style::Jade`, the default: the original Jade's default theme (`jade:dark`). Its sprite is a dark
//!   panel, 1 px outer line in the fill colour with cut corners, then a 1 px light border that fades from
//!   top to bottom, all drawn at the overlay's opacity (0.7 by default). Drawn here with fills, so the
//!   mod needs no texture.
//! - `Style::Game`: the game's own tooltip panel (ameliiom's look), from Kit.
//!
//! Both have their visible edge on the box's edge: the content starts `PAD` inside it.
use crate::kit::gui;
use crate::settings::Style;
use mod_api::GuiDraw;

/// Original Jade: the layout's padding is 3, inside the light border, and the outer line is 1 px
/// outside that border; so the content starts 4 px inside the visible edge.
pub const PAD: f32 = 4.0;
/// Jade's `overlay.alpha` default.
const ALPHA: u32 = 0xB3; // 0.7 * 255
/// `jade:tooltip/dark_background`: the fill, the border's top and bottom colours.
const FILL: u32 = 0x13_1313;
const LIGHT_TOP: u32 = 0x38_3838;
const LIGHT_BOTTOM: u32 = 0x24_2424;

const fn argb(rgb: u32) -> u32 {
    (ALPHA << 24) | rgb
}

/// The box's ops for a box of `w` × `h` box pixels at 0, 0.
pub fn frame(style: Style, w: f32, h: f32) -> Vec<GuiDraw> {
    match style {
        Style::Jade => jade_box(w.round() as i32, h.round() as i32),
        Style::Game => {
            let v = gui::VISIBLE;
            gui::panel([v, v, w - 2.0 * v, h - 2.0 * v], gui::PLAIN).to_vec()
        }
    }
}

fn fill(x0: i32, y0: i32, x1: i32, y1: i32, rgb: u32) -> GuiDraw {
    GuiDraw::Fill {
        x0,
        y0,
        x1,
        y1,
        color: argb(rgb),
    }
}

fn fade(x0: i32, y0: i32, x1: i32, y1: i32) -> GuiDraw {
    GuiDraw::FillGradient {
        x0,
        y0,
        x1,
        y1,
        top: argb(LIGHT_TOP),
        bottom: argb(LIGHT_BOTTOM),
    }
}

/// The original's dark box. No two parts overlap, so the opacity is the same everywhere.
fn jade_box(w: i32, h: i32) -> Vec<GuiDraw> {
    if w < 4 || h < 4 {
        return Vec::new();
    }
    vec![
        // The outer line, without its four corner pixels.
        fill(1, 0, w - 1, 1, FILL),
        fill(1, h - 1, w - 1, h, FILL),
        fill(0, 1, 1, h - 1, FILL),
        fill(w - 1, 1, w, h - 1, FILL),
        // The light border: its top, its bottom, and its sides fading between them.
        fill(1, 1, w - 1, 2, LIGHT_TOP),
        fill(1, h - 2, w - 1, h - 1, LIGHT_BOTTOM),
        fade(1, 2, 2, h - 2),
        fade(w - 2, 2, w - 1, h - 2),
        // The panel.
        fill(2, 2, w - 2, h - 2, FILL),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pixels each op covers, as (x, y) pairs.
    fn covered(ops: &[GuiDraw]) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for op in ops {
            let (x0, y0, x1, y1) = match op {
                GuiDraw::Fill { x0, y0, x1, y1, .. }
                | GuiDraw::FillGradient { x0, y0, x1, y1, .. } => (*x0, *y0, *x1, *y1),
                _ => panic!("only fills"),
            };
            for y in y0..y1 {
                for x in x0..x1 {
                    out.push((x, y));
                }
            }
        }
        out
    }

    #[test]
    fn the_original_box_covers_every_pixel_once_but_its_corners() {
        let (w, h) = (30, 20);
        let mut pixels = covered(&jade_box(w, h));
        let all = pixels.len();
        pixels.sort();
        pixels.dedup();
        assert_eq!(
            pixels.len(),
            all,
            "no pixel drawn twice: the opacity stays even"
        );
        assert_eq!(all as i32, w * h - 4);
        for corner in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
            assert!(!pixels.contains(&corner));
        }
    }

    #[test]
    fn the_original_box_is_see_through_as_jade_s() {
        for op in jade_box(10, 10) {
            if let GuiDraw::Fill { color, .. } = op {
                assert_eq!(color >> 24, 0xB3);
            }
        }
        assert!(jade_box(3, 10).is_empty());
    }
}

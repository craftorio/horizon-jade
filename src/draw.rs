//! Draws the tooltip: the box, the icon, the lines, the hearts, the item rows and the bar.
use crate::client::Tooltip;
use crate::kit::gui;
use crate::settings::{self as s, Position, Role};
use crate::text::number;
use mod_api::client::hud_layout::PoseOp;
#[allow(unused_imports)]
use mod_api::prelude::*;
use mod_api::{ClientHost, DrawContext, GuiDraw, ItemKey, Text};

/// Container contents shown at most: four rows of nine, as Jade's rows of nine (Craftorio fork:
/// was two rows). More items end in a "+N" cell.
const ITEMS_PER_ROW: usize = 9;
const MAX_ITEMS: usize = 4 * ITEMS_PER_ROW;

/// A trade row's cells, left to right in a left-to-right language: the costs' cells, the
/// arrow's and the result's.
fn trade_cells(costs: usize) -> (std::ops::Range<usize>, usize, usize) {
    (0..costs, costs, costs + 1)
}

/// The arrow between a trade's costs and its result: it points the way the row reads.
fn trade_arrow(rtl: bool) -> &'static str {
    if rtl { "←" } else { "→" }
}

/// The block icon's size: as tall as the title and the next line when there is one, as Jade's
/// 18 px icon beside two lines (Craftorio fork: was 16 and centred).
fn icon_size(lines: usize) -> f32 {
    if lines >= 2 { 18.0 } else { 16.0 }
}

/// How many of `len` container items get a cell, and how many are left for a last "+N" cell.
pub(crate) fn shown_items(len: usize) -> (usize, usize) {
    if len > MAX_ITEMS {
        (MAX_ITEMS - 1, len - (MAX_ITEMS - 1))
    } else {
        (len, 0)
    }
}

/// An item count as Jade shows it under an icon: 64, 1.2k.
fn count_text(count: i32) -> String {
    if count >= 1000 {
        format!("{}k", number(count as f32 / 1000.0))
    } else {
        count.to_string()
    }
}

impl Tooltip {
    pub fn draw(&self, host: &dyn ClientHost, draw: &mut dyn DrawContext) {
        const PAD: f32 = crate::frame::PAD;
        const LINE: f32 = 10.0;
        const ICON: f32 = 16.0;
        const CELL: f32 = 18.0;
        const BAR: f32 = 2.0;
        const MARGIN: f32 = 4.0;
        const BAR_BACK: u32 = 0xFF40_4040;
        const BAR_FILL: u32 = 0xFFFF_FFFF;
        // A trade's arrow gets a wider cell, so the counts beside the icons never touch it.
        const ARROW: f32 = 24.0;
        // A trade's icons stand a little apart, so a count never runs into the next icon.
        const TRADE: f32 = 22.0;
        let scale = s::scale(host);

        let icon = icon_size(self.lines.len());
        // Jade's gap between the icon and the lines: 3.
        let icon_room = if self.icon.is_some() { icon + 3.0 } else { 0.0 };
        // The harvest tools take room at the end of the name line.
        let tools = self.tools.as_ref().filter(|t| !t.items.is_empty());
        let tools_w = tools.map_or(0.0, |t| crate::harvest::tools_room(t.items.len()));
        let text_w = self
            .lines
            .iter()
            .enumerate()
            .map(|(i, (text, _))| draw.text_width(text) + if i == 0 { tools_w } else { 0.0 })
            .fold(0.0, f32::max);
        // Hearts: the HUD's rows of ten under the title, or one heart and the numbers for a
        // mob with more than two rows (`hearts_text`).
        let shape = self.hearts.map(|(_, max)| gui::heart_rows(max, 2));
        let hearts_text = self
            .hearts
            .filter(|_| matches!(shape, Some(None)))
            .map(|(h, m)| format!("{} / {}", number(h), number(m)));
        let hearts_w = match (shape, &hearts_text) {
            (Some(Some((n, _))), _) => n.min(10) as f32 * gui::ICON + 1.0,
            (_, Some(t)) => gui::ICON + 3.0 + draw.text_width(t),
            _ => 0.0,
        };
        let hearts_h = match shape {
            Some(Some((_, rows))) => rows as f32 * (gui::ICON + 2.0) + 1.0,
            Some(None) => LINE,
            None => 0.0,
        };
        let text_h = self.lines.len() as f32 * LINE - 1.0 + hearts_h;
        let content_h = text_h.max(if self.icon.is_some() { icon } else { 0.0 });
        let cells = self.items.len() + usize::from(self.more > 0);
        let rows = cells.div_ceil(ITEMS_PER_ROW);
        let items_w = cells.min(ITEMS_PER_ROW) as f32 * CELL;
        let items_h = rows as f32 * CELL;
        let items_room = if rows > 0 { items_h + 3.0 } else { 0.0 };
        let trades_w = self
            .trades
            .iter()
            .map(|t| (t.costs.len() + 1) as f32 * TRADE + ARROW)
            .fold(0.0, f32::max);
        let trades_room = if self.trades.is_empty() {
            0.0
        } else {
            self.trades.len() as f32 * CELL + 3.0
        };
        let bar_room = if self.bar.is_some() { BAR + 3.0 } else { 0.0 };
        let w = (icon_room + text_w.max(hearts_w))
            .max(items_w)
            .max(trades_w)
            + 2.0 * PAD;
        let h = content_h + items_room + trades_room + bar_room + 2.0 * PAD;

        let [screen_w, _] = draw.size();
        let x = match s::position(host) {
            Position::Center => ((screen_w - w * scale) / 2.0).round(),
            Position::Left => MARGIN,
            Position::Right => (screen_w - w * scale - MARGIN).round(),
        };
        let origin = [x, MARGIN];
        // Right-to-left languages mirror the box: icon on the right, lines right-aligned,
        // item rows and the bar filling from the right. `flip` maps an LTR box x to its place.
        let rtl = crate::kit::rtl::right_to_left(host);
        let flip = |x: f32, width: f32| if rtl { w - x - width } else { x };

        // The size setting goes through the GUI pose, which applies only inside one `gui_paint`
        // buffer: the frame, the lines and the bar go in one buffer, in box pixels, after a
        // `Push` that moves and scales them. Item icons can't go in a buffer (its `Item` op only
        // draws hotbar slots), so they are drawn on their own at scaled positions and sizes,
        // then a second buffer draws the stack counts over them.
        // The box: the original Jade's or the game's tooltip panel (`frame.rs`); its visible
        // edge is the box's edge.
        let mut paint = Painter::new(origin, scale);
        paint.ops.extend(crate::frame::frame(s::style(host), w, h));

        let text_x = PAD + icon_room;
        let text_y = PAD + ((content_h - text_h) / 2.0).round();
        // Line i's top: the title, then the hearts, then the rest.
        let line_y = |i: usize| text_y + i as f32 * LINE + if i > 0 { hearts_h } else { 0.0 };
        for (i, (text, role)) in self.lines.iter().enumerate() {
            let at = [flip(text_x, draw.text_width(text)), line_y(i)];
            paint.text(text, at, role.colour(), true);
        }
        if let Some((health, _)) = self.hearts {
            let top = text_y + LINE;
            match (shape, &hearts_text) {
                (Some(Some((n, rows))), _) => {
                    for row in 0..rows {
                        let count = (n - row * 10).min(10);
                        // Icon i from the row's reading start, so a mirrored row fills from the right.
                        let x = |i: usize| flip(text_x + i as f32 * gui::ICON, gui::ICON + 1.0);
                        let value = gui::halves(health) - 20 * row as i32;
                        let y = top + row as f32 * (gui::ICON + 2.0);
                        paint
                            .ops
                            .extend(gui::icon_row(gui::HEARTS, value, count, x, y));
                    }
                }
                (_, Some(t)) => {
                    let heart = [
                        flip(text_x, gui::ICON + 1.0),
                        top,
                        gui::ICON + 1.0,
                        gui::ICON + 1.0,
                    ];
                    paint
                        .ops
                        .push(gui::sprite(gui::HEARTS[0], heart, gui::PLAIN));
                    // The numbers one character at a time from the left: "18 / 20" keeps its
                    // order in Arabic (it read "20 / 18": seen in the game).
                    let tw = draw.text_width(t);
                    let mut x = flip(text_x + gui::ICON + 3.0, tw);
                    for ch in t.chars().map(String::from) {
                        paint.text(&ch, [x, top], Role::Bad.colour(), true);
                        x += draw.text_width(&ch);
                    }
                }
                _ => {}
            }
        }

        let items_y = PAD + content_h + 3.0;
        // Trades: one row each, cells from the left (from the right in a right-to-left language).
        let trades_y = PAD + content_h + items_room + 3.0;
        let trade_cell = |row: usize, slot: usize, arrow_slot: usize| {
            let x = PAD
                + slot as f32 * TRADE
                + 1.0
                + if slot > arrow_slot {
                    ARROW - TRADE
                } else {
                    0.0
                };
            let width = if slot == arrow_slot { ARROW } else { ICON };
            [flip(x, width), trades_y + row as f32 * CELL + 1.0]
        };
        let mut icons: Vec<([f32; 2], ItemKey, i32)> = Vec::new();
        let arrow = trade_arrow(rtl);
        let arrow_w = draw.text_width(arrow);
        for (row, t) in self.trades.iter().enumerate() {
            let (costs, arrow_slot, result_slot) = trade_cells(t.costs.len());
            for (slot, (key, count)) in costs.zip(&t.costs) {
                icons.push((trade_cell(row, slot, arrow_slot), *key, *count));
            }
            let [ax, ay] = trade_cell(row, arrow_slot, arrow_slot);
            let colour = if t.out { Role::Bad } else { Role::Info }.colour();
            paint.text(
                arrow,
                [ax + (ARROW - arrow_w) / 2.0, ay + 4.0],
                colour,
                true,
            );
            icons.push((
                trade_cell(row, result_slot, arrow_slot),
                t.result.0,
                t.result.1,
            ));
        }
        if self.more > 0 {
            // "+N" centred in the cell after the last item.
            let i = self.items.len();
            let label = format!("+{}", self.more);
            let lw = draw.text_width(&label);
            let cx = PAD + (i % ITEMS_PER_ROW) as f32 * CELL + (CELL - lw) / 2.0;
            let cy = items_y + (i / ITEMS_PER_ROW) as f32 * CELL + 5.0;
            paint.text(&label, [flip(cx, lw), cy], Role::Info.colour(), true);
        }
        if let Some(progress) = self.bar {
            let bar_y = items_y + items_room + trades_room;
            let bar_w = w - 2.0 * PAD;
            paint.fill([PAD, bar_y, bar_w, BAR], BAR_BACK);
            let fill_w = (bar_w * progress).round();
            paint.fill([flip(PAD, fill_w), bar_y, fill_w, BAR], BAR_FILL);
        }
        paint.finish(draw);

        // Icons: box pixels → screen pixels by hand.
        let on_screen = |[bx, by]: [f32; 2]| [origin[0] + bx * scale, origin[1] + by * scale];
        if let Some(stack) = &self.icon {
            let icon_y = PAD + ((content_h - icon) / 2.0).round();
            draw.item_stack(stack, on_screen([flip(PAD, icon), icon_y]), icon * scale);
        }
        if let Some(tools) = tools {
            crate::harvest::draw(
                draw,
                tools,
                |x, y, width| on_screen([flip(w - PAD - x, width), text_y + y]),
                scale,
            );
        }
        let cell = |i: usize| {
            let cx = PAD + (i % ITEMS_PER_ROW) as f32 * CELL + 1.0;
            let cy = items_y + (i / ITEMS_PER_ROW) as f32 * CELL + 1.0;
            [flip(cx, ICON), cy]
        };
        let icons: Vec<([f32; 2], ItemKey, i32)> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, (key, count))| (cell(i), *key, *count))
            .chain(icons)
            .collect();
        for (at, key, _) in &icons {
            draw.item(*key, on_screen(*at), ICON * scale);
        }
        // Counts over the icons, bottom-right as vanilla's.
        if icons.iter().any(|(_, _, count)| *count > 1) {
            let mut counts = Painter::new(origin, scale);
            for (at, _, count) in &icons {
                if *count > 1 {
                    let [cx, cy] = *at;
                    let label = count_text(*count);
                    let lw = draw.text_width(&label);
                    counts.text(&label, [cx + ICON + 1.0 - lw, cy + 9.0], 0xFFFF_FFFF, true);
                }
            }
            counts.finish(draw);
        }
    }
}

/// One `gui_paint` buffer drawn in box pixels: it opens with a pose that moves the box to
/// `origin` (screen pixels) and scales it, and closes the pose at the end.
pub(crate) struct Painter {
    ops: Vec<GuiDraw>,
}

impl Painter {
    pub(crate) fn new(origin: [f32; 2], scale: f32) -> Self {
        Self {
            ops: vec![GuiDraw::Push(vec![
                PoseOp::Translate(origin[0], origin[1]),
                PoseOp::Scale(scale, scale),
            ])],
        }
    }
    /// `[x, y, w, h]` → the op's sorted corners.
    fn corners([x, y, w, h]: [f32; 4]) -> [i32; 4] {
        let r = |v: f32| v.round() as i32;
        [r(x), r(y), r(x + w), r(y + h)]
    }
    fn fill(&mut self, rect: [f32; 4], color: u32) {
        let [x0, y0, x1, y1] = Self::corners(rect);
        self.ops.push(GuiDraw::Fill {
            x0,
            y0,
            x1,
            y1,
            color,
        });
    }
    pub(crate) fn text(&mut self, text: &str, [x, y]: [f32; 2], color: u32, shadow: bool) {
        self.ops.push(GuiDraw::Text {
            text: Text::literal(text),
            x: x.round() as i32,
            y: y.round() as i32,
            color,
            shadow,
        });
    }
    pub(crate) fn finish(mut self, draw: &mut dyn DrawContext) {
        self.ops.push(GuiDraw::Pop);
        // A refusal (text too deep) would only drop this frame's tooltip.
        let _ = draw.gui_paint(&self.ops);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_trade_row_reads_costs_arrow_result() {
        assert_eq!(trade_cells(1), (0..1, 1, 2));
        assert_eq!(trade_cells(2), (0..2, 2, 3));
        assert_eq!(trade_arrow(false), "→");
        assert_eq!(trade_arrow(true), "←");
    }

    #[test]
    fn the_icon_spans_the_name_and_the_next_line() {
        assert_eq!(icon_size(1), 16.0);
        assert_eq!(
            icon_size(2),
            18.0,
            "the icon spans the name and the mod's name"
        );
    }

    #[test]
    fn many_items_end_in_a_count_of_the_rest() {
        assert_eq!(shown_items(30), (30, 0));
        assert_eq!(shown_items(MAX_ITEMS), (MAX_ITEMS, 0));
        assert_eq!(shown_items(MAX_ITEMS + 5), (MAX_ITEMS - 1, 6));
    }

    #[test]
    fn counts_shorten_past_a_thousand() {
        assert_eq!(count_text(64), "64");
        assert_eq!(count_text(1234), "1.2k");
        assert_eq!(count_text(2000), "2k");
    }
}

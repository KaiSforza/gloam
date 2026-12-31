//! Drawing something taller than the room it has, cut off at the top and the bottom.

use gloam_middle::scroll::Clip;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// Draw a `w` by `h` widget at column `x` of a viewport, showing only the rows `clip` says
/// (see [`gloam_middle::scroll::Scroll::clip`]). `draw` paints the whole widget into the
/// buffer area it is given. Returns the part of the screen the visible rows are on, which
/// is what may be clicked.
pub fn draw_clipped(
    f: &mut Frame,
    viewport: Rect,
    x: u16,
    w: u16,
    h: u16,
    clip: Clip,
    draw: impl FnOnce(&mut Buffer, Rect),
) -> Rect {
    let y = viewport.y + clip.at as u16;
    let shown = Rect::new(x, y, w, clip.rows as u16);
    if clip.rows as u16 == h {
        draw(f.buffer_mut(), Rect::new(x, y, w, h));
        return shown;
    }
    // Whole into a scratch buffer, then the rows that show are copied over.
    let whole = Rect::new(0, 0, w, h);
    let mut scratch = Buffer::empty(whole);
    draw(&mut scratch, whole);
    let screen = f.buffer_mut();
    for dy in 0..clip.rows as u16 {
        for dx in 0..w {
            let to = (x + dx, y + dy);
            if screen.area.contains(to.into()) {
                screen[to] = scratch[(dx, clip.skip as u16 + dy)].clone();
            }
        }
    }
    shown
}

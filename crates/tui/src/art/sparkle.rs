//! The glints around a card as it is upgraded.

/// The glints, dimmest first; a spot walks along them as the flash goes on.
pub const GLINTS: [char; 4] = ['·', '+', '✦', '✧'];

/// Where the glints sit around a card, as (column, row) in thousandths of the pop-up
/// panel's width and height. Eight spots, one ring.
pub const SPOTS: [(u16, u16); 8] = [
    (120, 180),
    (300, 60),
    (700, 60),
    (880, 180),
    (900, 520),
    (860, 860),
    (140, 860),
    (100, 520),
];

/// The glint at `spot` this far (0 to 1000) into the flash: each spot lights a little
/// after the one before, rises to the brightest and dies away.
pub fn glint(spot: usize, progress: u32) -> Option<char> {
    let start = spot as u32 * 60;
    if progress < start || progress > start + 520 {
        return None;
    }
    let at = (progress - start) * (2 * GLINTS.len() as u32 - 2) / 520;
    let i = if at < GLINTS.len() as u32 {
        at
    } else {
        2 * (GLINTS.len() as u32 - 1) - at
    };
    Some(GLINTS[i as usize])
}

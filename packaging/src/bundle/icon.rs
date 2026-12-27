//! Cobalt square for the macOS app.
use airwindows_packaging::macos::{Artwork, Icon};
use std::io;

pub(super) const ICON: Icon = Icon {
    dark_background: 0x252b3d,
    draw,
};

fn draw(art: &mut Artwork<'_>) -> io::Result<()> {
    let [left, back, right, _] = Artwork::TOP;
    let foot = (left.0, left.1 + 19.);
    let far = (right.0, right.1 + 19.);
    art.face(0x5778cf, &[left, back, right, far, (32., 55.), foot])?;
    art.face(0x17295e, &[left, (32., 25.), (32., 29.5), foot])?;
    art.face(0x96bdeb, &[foot, (32., 29.5), far, (32., 55.)])?;
    art.face(0x2d45a3, &[left, (22.25, 27.), (22.25, 46.), foot])?;
    art.top(0x17295e)
}

#[test]
fn the_opening_meets_the_center_seam() -> io::Result<()> {
    ICON.check_alignment()
}

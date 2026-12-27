//! Dock artwork in a common 64-unit coordinate system.
use std::{
    fs,
    io::{self, Error},
    process::Command,
};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

mod catalog;

/// Product artwork and dark tile color. The drawing callback runs once per
/// icon resolution on a 64-unit square. Colors use opaque sRGB `0xRRGGBB`.
#[derive(Clone, Copy, Debug)]
pub struct Icon {
    /// The dark appearance of the tile behind the mark.
    pub dark_background: u32,
    /// Draw the product's silhouette, sides and rim, back to front.
    pub draw: fn(&mut Artwork<'_>) -> io::Result<()>,
}

const RIM: u32 = 0xfffef9;
const AXIS: f32 = 32.;
// Left, back, right and front. Both solids share one projection. The
// opening is scaled about the face center, preserving all four slopes.
const TOP: [(f32, f32); 4] = [(12.5, 18.), (AXIS, 9.), (51.5, 27.), (AXIS, 36.)];

impl Icon {
    // Let macOS pick the representation for each size. In particular, small
    // standard-resolution icons do not use the Retina PNG container layout.
    pub(super) fn icns(self) -> io::Result<Vec<u8>> {
        let dir = tempfile::tempdir()?;
        let set = dir.path().join("App.iconset");
        fs::create_dir(&set)?;
        for size in [16, 32, 128, 256, 512] {
            for (suffix, scale) in [("", 1), ("@2x", 2)] {
                let file = set.join(format!("icon_{size}x{size}{suffix}.png"));
                self.render(size * scale, true)?
                    .save_png(file)
                    .map_err(Error::other)?;
            }
        }
        super::run(
            Command::new("/usr/bin/iconutil")
                .current_dir(dir.path())
                .args(["-c", "icns", "App.iconset"]),
        )?;
        fs::read(dir.path().join("App.icns"))
    }

    fn render(self, size: u32, background: bool) -> io::Result<Pixmap> {
        let mut image =
            Pixmap::new(size, size).ok_or_else(|| Error::other("allocating app icon"))?;
        let scale = size as f32 / 64.;
        let mut art = Artwork {
            image: &mut image,
            transform: Transform::from_scale(scale, scale),
        };
        if background {
            art.tile()?;
        }
        (self.draw)(&mut art)?;
        Ok(image)
    }

    /// Check a family member's common 39 × 46 silhouette and aperture seam.
    /// This check is for product tests. Packaging also accepts custom icons.
    ///
    /// # Errors
    /// Returns an error if rendering fails or the edges are misaligned.
    pub fn check_alignment(self) -> io::Result<()> {
        let image = self.render(1024, false)?;
        let mut extent = (1024, 1024, 0, 0);
        for (index, pixel) in image.pixels().iter().enumerate() {
            if pixel.alpha() >= 128 {
                let (x, y) = (index % 1024, index / 1024);
                extent.0 = extent.0.min(x);
                extent.1 = extent.1.min(y);
                extent.2 = extent.2.max(x);
                extent.3 = extent.3.max(y);
            }
        }
        if extent != (200, 144, 823, 879) {
            return Err(Error::other(format!("unexpected icon bounds {extent:?}")));
        }
        for y in 280..450 {
            let at = |x| image.pixel(x, y);
            if at(509) != at(511) || at(511) == at(512) || at(512) != at(514) {
                return Err(Error::other(format!("off-center icon seam at row {y}")));
            }
        }
        Ok(())
    }
}

/// Fills product-supplied vector paths at each requested output resolution.
#[derive(Debug)]
pub struct Artwork<'a> {
    image: &'a mut Pixmap,
    transform: Transform,
}

fn polygon(path: &mut PathBuilder, points: &[(f32, f32)]) -> io::Result<()> {
    if points.len() < 3 {
        return Err(Error::other("expected three or more icon vertices"));
    }
    path.move_to(points[0].0, points[0].1);
    for &(x, y) in &points[1..] {
        path.line_to(x, y);
    }
    path.close();
    Ok(())
}

impl Artwork<'_> {
    /// Left, back, right and front corners of the shared rectangular projection.
    pub const TOP: [(f32, f32); 4] = TOP;

    fn fill(&mut self, rgb: u32, path: PathBuilder) -> io::Result<()> {
        let [_, r, g, b] = rgb.to_be_bytes();
        let mut paint = Paint::default();
        paint.set_color_rgba8(r, g, b, 255);
        let path = path
            .finish()
            .ok_or_else(|| Error::other("empty icon path"))?;
        self.image
            .fill_path(&path, &paint, FillRule::EvenOdd, self.transform, None);
        Ok(())
    }

    /// Fill a closed polygon with an opaque color.
    ///
    /// # Errors
    /// Returns an error for an invalid path or fewer than three vertices.
    pub fn face(&mut self, color: u32, points: &[(f32, f32)]) -> io::Result<()> {
        let mut path = PathBuilder::new();
        polygon(&mut path, points)?;
        self.fill(color, path)
    }

    fn tile(&mut self) -> io::Result<()> {
        let mut base = PathBuilder::new();
        base.move_to(18., 6.);
        base.line_to(46., 6.);
        base.cubic_to(54., 6., 58., 10., 58., 18.);
        base.line_to(58., 46.);
        base.cubic_to(58., 54., 54., 58., 46., 58.);
        base.line_to(18., 58.);
        base.cubic_to(10., 58., 6., 54., 6., 46.);
        base.line_to(6., 18.);
        base.cubic_to(6., 10., 10., 6., 18., 6.);
        base.close();
        self.fill(0xdeded8, base)
    }

    /// Finish a rectangular solid with the shared rim and left inner wall.
    /// The face underneath supplies the right edge of the opening.
    ///
    /// # Errors
    /// Returns an error if the path cannot be drawn.
    pub fn top(&mut self, shadow: u32) -> io::Result<()> {
        let mid = (TOP[1].1 + TOP[3].1) / 2.;
        let opening = TOP.map(|(x, y)| ((x + AXIS) / 2., (y + mid) / 2.));
        self.face(shadow, &[opening[0], opening[1], opening[3]])?;
        self.rim(&TOP, &opening)
    }

    /// Cut an opening out of a white rim using the even-odd fill rule.
    ///
    /// # Errors
    /// Returns an error if either polygon cannot be drawn.
    pub fn rim(&mut self, face: &[(f32, f32)], opening: &[(f32, f32)]) -> io::Result<()> {
        let mut path = PathBuilder::new();
        polygon(&mut path, face)?;
        polygon(&mut path, opening)?;
        self.fill(RIM, path)
    }
}

#[cfg(test)]
const SAMPLE: Icon = Icon {
    dark_background: 0x123456,
    draw: |art| art.face(0x123456, &[(10., 10.), (54., 10.), (54., 54.), (10., 54.)]),
};

#[test]
fn invalid_artwork_is_rejected() {
    assert!(SAMPLE.check_alignment().is_err());
    let empty = Icon {
        draw: |art| art.face(0, &[]),
        ..SAMPLE
    };
    assert!(empty.render(16, true).is_err());
}

#[test]
fn macos_recognizes_each_dock_and_finder_size() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    fs::write(dir.path().join("App.icns"), SAMPLE.icns()?)?;
    super::run(
        Command::new("/usr/bin/iconutil")
            .current_dir(dir.path())
            .args(["-c", "iconset", "App.icns"]),
    )?;
    for size in [16, 32, 128, 256, 512] {
        for (suffix, scale) in [("", 1), ("@2x", 2)] {
            let filename = format!("App.iconset/icon_{size}x{size}{suffix}.png");
            let image = Pixmap::load_png(dir.path().join(filename)).map_err(Error::other)?;
            let width = size * scale;
            assert_eq!((image.width(), image.height()), (width, width));
            assert_eq!(image.pixels()[0].alpha(), 0);
            assert_eq!(
                image.pixel(width / 2, width / 2).expect("center").alpha(),
                255
            );
        }
    }
    Ok(())
}

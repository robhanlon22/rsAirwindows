//! Dock artwork in a common 64-unit coordinate system.
use std::{
    fs,
    io::{self, Error},
    process::Command,
};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

mod catalog;

/// Choose the artwork explicitly when packaging an app.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum Icon {
    /// Blue square with an open center.
    Square,
    /// Stacked plum layers.
    Stack,
    /// Green ring.
    Ring,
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
        let mut art = Art {
            image: &mut image,
            transform: Transform::from_scale(scale, scale),
        };
        if background {
            art.tile()?;
        }
        match self {
            Self::Square => art.square()?,
            Self::Stack => art.stack()?,
            Self::Ring => art.ring()?,
        }
        Ok(image)
    }
}

struct Art<'a> {
    image: &'a mut Pixmap,
    transform: Transform,
}

fn polygon(path: &mut PathBuilder, points: &[(f32, f32)]) {
    path.move_to(points[0].0, points[0].1);
    for &(x, y) in &points[1..] {
        path.line_to(x, y);
    }
    path.close();
}

impl Art<'_> {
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

    fn face(&mut self, color: u32, points: &[(f32, f32)]) -> io::Result<()> {
        let mut path = PathBuilder::new();
        polygon(&mut path, points);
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

    fn top(&mut self, shadow: u32) -> io::Result<()> {
        let mid = (TOP[1].1 + TOP[3].1) / 2.;
        let opening = TOP.map(|(x, y)| ((x + AXIS) / 2., (y + mid) / 2.));
        // The face underneath supplies the right edge of the opening.
        self.face(shadow, &[opening[0], opening[1], opening[3]])?;
        let mut rim = PathBuilder::new();
        polygon(&mut rim, &TOP);
        polygon(&mut rim, &opening);
        self.fill(RIM, rim)
    }

    fn square(&mut self) -> io::Result<()> {
        let [left, back, right, _] = TOP;
        let foot = (left.0, left.1 + 19.);
        let far = (right.0, right.1 + 19.);
        self.face(0x5778cf, &[left, back, right, far, (AXIS, 55.), foot])?;
        self.face(0x17295e, &[left, (AXIS, 25.), (AXIS, 29.5), foot])?;
        self.face(0x96bdeb, &[foot, (AXIS, 29.5), far, (AXIS, 55.)])?;
        self.face(0x2d45a3, &[left, (22.25, 27.), (22.25, 46.), foot])?;
        self.top(0x17295e)
    }

    fn stack(&mut self) -> io::Result<()> {
        for level in (0..3).rev() {
            let face = TOP.map(|(x, y)| (x, y + level as f32 * 7.5));
            let [left, back, right, front] = face;
            let below = |(x, y)| (x, y + 4.);
            self.face(
                0xb15d98,
                &[left, back, right, below(right), below(front), below(left)],
            )?;
            self.face(0x7e3472, &[left, front, below(front), below(left)])?;
            if level > 0 {
                self.face(0xe6afca, &face)?;
            }
        }
        self.top(0x411b4c)
    }

    fn ring(&mut self) -> io::Result<()> {
        // A half-scale ellipse meets the outer ellipse's 120° point at
        // the same x. Split the base there so the side cannot leak light.
        let point = |y: f32, scale: f32, angle: i16| {
            let (sin, cos) = f32::from(angle).to_radians().sin_cos();
            (AXIS + 19.5 * scale * cos, y + 15. * scale * sin)
        };
        let mut body = PathBuilder::new();
        body.move_to(12.5, 40.);
        body.line_to(12.5, 24.);
        body.line_to(AXIS, 13.);
        body.line_to(51.5, 24.);
        body.line_to(51.5, 40.);
        body.close();
        self.fill(0x103c40, body)?;
        self.face(
            0x24978b,
            &[(AXIS, 16.), (43., 16.), (43., 32.), (AXIS, 32.)],
        )?;

        let mut floor = PathBuilder::new();
        floor.move_to(22.25, 36.);
        floor.line_to(AXIS, 32.);
        for angle in 0..=120 {
            let (x, y) = point(40., 1., angle);
            floor.line_to(x, y);
        }
        floor.close();
        self.fill(0x86cfb7, floor)?;
        let mut side = PathBuilder::new();
        side.move_to(12.5, 24.);
        side.line_to(22.25, 36.);
        for angle in 120..=180 {
            let (x, y) = point(40., 1., angle);
            side.line_to(x, y);
        }
        side.close();
        self.fill(0x096364, side)?;

        let mut rim = PathBuilder::new();
        for scale in [1., 0.5] {
            let (x, y) = point(24., scale, 0);
            rim.move_to(x, y);
            for angle in 1..360 {
                let (x, y) = point(24., scale, angle);
                rim.line_to(x, y);
            }
            rim.close();
        }
        self.fill(RIM, rim)
    }
}

#[test]
fn macos_recognizes_each_dock_and_finder_size() -> io::Result<()> {
    for icon in [Icon::Square, Icon::Stack, Icon::Ring] {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("App.icns"), icon.icns()?)?;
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
    }
    Ok(())
}

#[test]
fn the_faces_share_a_rim_and_all_three_seams_stay_centered() -> io::Result<()> {
    let square = Icon::Square.render(1024, false)?;
    let stack = Icon::Stack.render(1024, false)?;
    let ring = Icon::Ring.render(1024, false)?;
    let white =
        |p: &tiny_skia::PremultipliedColorU8| [p.red(), p.green(), p.blue()] == [255, 254, 249];
    assert!(
        square
            .pixels()
            .iter()
            .map(white)
            .eq(stack.pixels().iter().map(white))
    );
    for image in [&square, &stack, &ring] {
        // A shared 39 × 46 silhouette centered on a 64-unit tile.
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
        assert_eq!(extent, (200, 144, 823, 879));
        for y in 280..450 {
            let at = |x| image.pixel(x, y).expect("inside the opening");
            assert_eq!(at(509), at(511));
            assert_ne!(at(511), at(512));
            assert_eq!(at(512), at(514));
        }
    }
    Ok(())
}

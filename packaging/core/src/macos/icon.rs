//! Dock artwork in a common 64-unit coordinate system.
use std::{
    fs,
    io::{self, Error},
    process::Command,
};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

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
                self.render(size * scale)?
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

    fn render(self, size: u32) -> io::Result<Pixmap> {
        let mut image =
            Pixmap::new(size, size).ok_or_else(|| Error::other("allocating app icon"))?;
        let scale = size as f32 / 64.;
        let mut art = Art {
            image: &mut image,
            transform: Transform::from_scale(scale, scale),
        };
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
        art.fill(0xdeded8, base)?;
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

    fn square(&mut self) -> io::Result<()> {
        self.face(
            0x5778cf,
            &[
                (13., 18.2),
                (33., 10.),
                (52., 27.2),
                (52., 46.),
                (32., 55.),
                (13., 37.),
            ],
        )?;
        self.face(0x17295e, &[(13., 19.), (33., 10.), (33., 29.), (13., 37.)])?;
        self.face(0x96bdeb, &[(13., 37.), (33., 29.), (52., 46.), (32., 55.)])?;
        self.face(0x2d45a3, &[(13., 18.), (23., 28.), (23., 46.), (13., 37.)])?;
        let mut rim = PathBuilder::new();
        polygon(&mut rim, &[(13., 18.), (33., 9.), (52., 27.), (32., 36.)]);
        polygon(&mut rim, &[(33., 15.), (23., 19.), (33., 30.), (42., 26.)]);
        self.fill(RIM, rim)
    }

    fn stack(&mut self) -> io::Result<()> {
        for (y, height, surface) in [(34., 4., 0xe6afca), (26., 5., 0xe6afca), (18., 5., RIM)] {
            let top = [(13., y), (33., y - 9.), (52., y + 8.), (32., y + 17.)];
            let bottom = y + height;
            let left = (13., bottom);
            let front = (32., bottom + 17.);
            let right = (52., bottom + 8.);
            self.face(0xb15d98, &[top[0], top[1], top[2], right, front, left])?;
            self.face(0x7e3472, &[top[0], top[3], front, left])?;
            self.face(surface, &top)?;
        }
        self.face(0x411b4c, &[(23., 19.), (33., 15.), (42., 26.), (33., 29.)])?;
        self.face(0xb15d98, &[(33., 15.), (42., 26.), (33., 29.)])
    }

    fn ring(&mut self) -> io::Result<()> {
        let mut body = PathBuilder::new();
        body.move_to(12., 24.);
        body.cubic_to(12., 5., 52., 5., 52., 24.);
        body.line_to(52., 40.);
        body.line_to(12., 40.);
        body.close();
        self.fill(0x103c40, body)?;
        let mut floor = PathBuilder::new();
        floor.move_to(12., 40.);
        floor.line_to(32., 29.);
        floor.line_to(52., 40.);
        floor.cubic_to(52., 60., 12., 60., 12., 40.);
        floor.close();
        self.fill(0x86cfb7, floor)?;
        let mut side = PathBuilder::new();
        side.move_to(12., 24.);
        side.quad_to(12., 32., 23., 36.);
        side.line_to(23., 53.);
        side.quad_to(12., 50., 12., 40.);
        side.close();
        self.fill(0x096364, side)?;
        let mut rim = PathBuilder::new();
        rim.move_to(12., 24.);
        rim.cubic_to(12., 4., 52., 4., 52., 24.);
        rim.cubic_to(52., 44., 12., 44., 12., 24.);
        rim.close();
        rim.move_to(21., 24.);
        rim.cubic_to(21., 34., 43., 34., 43., 24.);
        rim.cubic_to(43., 14., 21., 14., 21., 24.);
        rim.close();
        self.fill(RIM, rim)?;
        let mut inside = PathBuilder::new();
        inside.move_to(32., 16.5);
        inside.cubic_to(46.65, 16.5, 46.65, 31.5, 32., 31.5);
        inside.close();
        self.fill(0x24978b, inside)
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

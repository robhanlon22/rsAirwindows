//! Build a GPUI scene without creating a second application or event loop.
//! All coordinates are logical until the scene is binned for the drawable.
use crate::gpui::{
    AtlasKey, AtlasTile, Bounds, ContentMask, DevicePixels, FontId, FontRun, FontWeight,
    LineLayout, MonochromeSprite, PaintedPath, PathBuilder, Pixels, PlatformAtlas,
    PlatformTextSystem, Quad, RenderGlyphParams, ScaledPixels, Scene, SpriteAnimationId,
    TransformationMatrix, font, point, px, rgb, size,
};
use std::{borrow::Cow, collections::HashMap};

#[derive(Clone, Copy, Debug, Default)]
/// A rectangle in logical units, measured from the top left.
pub struct Rect {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
}

impl Rect {
    /// Construct a rectangle from its origin and extent.
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// Test a point, excluding the right and bottom edges.
    pub fn contains(self, [x, y]: [f32; 2]) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }

    /// Center point.
    pub fn mid(self) -> [f32; 2] {
        [self.x + self.w / 2., self.y + self.h / 2.]
    }

    fn bounds(self) -> Bounds<Pixels> {
        Bounds::new(point(px(self.x), px(self.y)), size(px(self.w), px(self.h)))
    }
}

type Glyph = (Bounds<DevicePixels>, AtlasTile);

/// Text and glyph cache. Keep one per surface across frames.
pub struct Type {
    system: std::sync::Arc<dyn PlatformTextSystem>,
    faces: [FontId; 2],
    lines: HashMap<(u32, bool), HashMap<String, LineLayout>>,
    glyphs: HashMap<RenderGlyphParams, Option<Glyph>>,
    scale: f32,
}

impl Type {
    /// Load the regular and semibold system fonts, if available.
    pub fn new() -> Option<Self> {
        let system = airwindows_gpui::text_system();
        let mut family = font(".SystemUIFont");
        let regular = system.font_id(&family).ok()?;
        family.weight = FontWeight::SEMIBOLD;
        let strong = system.font_id(&family).ok()?;
        Some(Self {
            system,
            faces: [regular, strong],
            lines: HashMap::new(),
            glyphs: HashMap::new(),
            scale: 0.,
        })
    }

    fn line(&mut self, text: &str, height: f32, strong: bool) -> &LineLayout {
        let group = self.lines.entry((height.to_bits(), strong)).or_default();
        if !group.contains_key(text) {
            // Values change under automation. Keep the cache bounded.
            if group.len() >= 384 {
                group.clear();
            }
            let run = FontRun {
                len: text.len(),
                font_id: self.faces[usize::from(strong)],
            };
            group.insert(
                text.to_string(),
                self.system.layout_line(text, px(height), &[run]),
            );
        }
        &group[text]
    }
}

/// One GPUI frame. Coordinates are logical and colors are 0xRRGGBB.
pub struct Canvas<'a> {
    /// Control colors for this frame, including embedded desks.
    pub colors: crate::Palette,
    scene: Scene,
    offset: [f32; 2],
    mask: ContentMask<Pixels>,
    scale: f32,
    atlas: &'a dyn PlatformAtlas,
    text: &'a mut Type,
}

impl<'a> Canvas<'a> {
    /// Start a scene with a logical clip and physical pixels per logical unit.
    pub fn new(
        area: Rect,
        scale: f32,
        atlas: &'a dyn PlatformAtlas,
        text: &'a mut Type,
        colors: crate::Palette,
    ) -> Self {
        if text.scale != scale {
            atlas.remove_where(&mut |key| matches!(key, AtlasKey::Glyph(_)));
            text.scale = scale;
            text.glyphs.clear();
        }
        if atlas.take_glyphs_invalidated() {
            text.glyphs.clear();
        }
        Self {
            colors,
            scene: Scene::default(),
            offset: [0.; 2],
            mask: ContentMask {
                bounds: area.bounds(),
            },
            scale,
            atlas,
            text,
        }
    }

    // Keep text layout in desk units. Only rasterization uses the fitted scale.
    pub(crate) fn desk(&mut self, frame: Rect, zoom: f32, paint: impl FnOnce(&mut Self)) {
        let (mask, scale, offset) = (self.mask, self.scale, self.offset);
        self.mask.bounds = mask.bounds.intersect(&frame.bounds()).map(|v| v / zoom);
        self.scale *= zoom;
        self.offset = [frame.x / zoom, frame.y / zoom];
        paint(self);
        (self.mask, self.scale, self.offset) = (mask, scale, offset);
    }

    fn translated(&self, mut rect: Rect) -> Bounds<Pixels> {
        rect.x += self.offset[0];
        rect.y += self.offset[1];
        rect.bounds()
    }

    /// Finalize the draw list for the surface.
    pub fn finish(mut self) -> Scene {
        self.scene.finish();
        self.scene
    }

    /// Fill a rectangle.
    pub fn rect(&mut self, rect: Rect, color: u32) {
        self.tint(rect, color, 1.);
    }

    /// Fill a rectangle with opacity from zero to one.
    pub fn tint(&mut self, rect: Rect, color: u32, opacity: f32) {
        if rect.w <= 0. || rect.h <= 0. || opacity <= 0. {
            return;
        }
        let mut ink = rgb(color);
        ink.a = opacity;
        self.scene.insert_primitive(Quad {
            bounds: self.translated(rect).scale(self.scale),
            content_mask: self.mask.scale(self.scale),
            background: ink.into(),
            ..Quad::default()
        });
    }

    /// Restrict drawing to the intersection with the current clip.
    pub fn clip(&mut self, area: Rect, paint: impl FnOnce(&mut Self)) {
        let outer = self.mask;
        self.mask.bounds = outer.bounds.intersect(&self.translated(area));
        paint(self);
        self.mask = outer;
    }

    /// Draw a segment, snapping horizontal and vertical rules to pixels.
    pub fn line(&mut self, from: [f32; 2], to: [f32; 2], width: f32, color: u32) {
        if from[0] == to[0] || from[1] == to[1] {
            let rule = |a: f32, b: f32, offset: f32| {
                if a == b {
                    (
                        ((a + offset - width / 2.) * self.scale).round() / self.scale - offset,
                        (width * self.scale).round().max(1.) / self.scale,
                    )
                } else {
                    (a.min(b), (a - b).abs())
                }
            };
            let (x, w) = rule(from[0], to[0], self.offset[0]);
            let (y, h) = rule(from[1], to[1], self.offset[1]);
            self.rect(Rect::new(x, y, w, h), color);
        } else {
            self.stroke([from, to], width, color);
        }
    }

    /// Stroke a connected sequence of points.
    pub fn stroke(&mut self, points: impl IntoIterator<Item = [f32; 2]>, width: f32, color: u32) {
        let mut points = points.into_iter();
        let Some([x, y]) = points.next() else { return };
        let mut path = PathBuilder::stroke(px(width));
        path.move_to(point(px(x + self.offset[0]), px(y + self.offset[1])));
        for [x, y] in points {
            path.line_to(point(px(x + self.offset[0]), px(y + self.offset[1])));
        }
        if let Ok(path) = path.build() {
            self.scene.insert_primitive(PaintedPath::new(
                path,
                self.scale,
                self.mask,
                rgb(color).into(),
            ));
        }
    }

    /// Measure a label in logical units.
    pub fn width(&mut self, text: &str, height: f32, strong: bool) -> f32 {
        self.text.line(text, height, strong).width.into()
    }

    /// Draw a centered label, optionally in semibold.
    pub fn label(&mut self, text: &str, center: [f32; 2], height: f32, strong: bool, color: u32) {
        self.text.line(text, height, strong);
        let line = &self.text.lines[&(height.to_bits(), strong)][text];
        let x = self.offset[0] + center[0] - f32::from(line.width) / 2.;
        let y = self.offset[1] + center[1] + f32::from(line.ascent - line.descent) / 2.;
        let scale = self.scale;
        for run in &line.runs {
            for glyph in &run.glyphs {
                let params = RenderGlyphParams {
                    font_id: run.font_id,
                    glyph_id: glyph.id,
                    font_size: px(height),
                    subpixel_variant: point(0, 0),
                    scale_factor: scale,
                    is_emoji: false,
                    subpixel_rendering: false,
                    dilation: 0,
                };
                let cached = self.text.glyphs.entry(params.clone()).or_insert_with(|| {
                    let bounds = self.text.system.glyph_raster_bounds(&params).ok()?;
                    if bounds.size.width.0 == 0 || bounds.size.height.0 == 0 {
                        return None;
                    }
                    let tile = self
                        .atlas
                        .get_or_insert_with(AtlasKey::Glyph(params.clone()), &mut || {
                            let (size, bytes) =
                                self.text.system.rasterize_glyph(&params, bounds)?;
                            Ok(Some((size, Cow::Owned(bytes))))
                        })
                        .ok()??;
                    Some((bounds, tile))
                });
                let Some((raster, tile)) = *cached else {
                    continue;
                };
                let pos = |offset: f32, p: Pixels| {
                    ScaledPixels(((offset + f32::from(p)) * scale).round())
                };
                let origin = point(pos(x, glyph.position.x), pos(y, glyph.position.y));
                self.scene.insert_primitive(MonochromeSprite {
                    order: 0,
                    animation: SpriteAnimationId::NONE,
                    bounds: Bounds::new(
                        origin + raster.origin.map(Into::into),
                        tile.bounds.size.map(Into::into),
                    ),
                    content_mask: self.mask.scale(scale),
                    color: rgb(color).into(),
                    tile,
                    transformation: TransformationMatrix::unit(),
                });
            }
        }
    }
}

impl std::fmt::Debug for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Type")
            .field("scale", &self.scale)
            .field("glyphs", &self.glyphs.len())
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for Canvas<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Canvas")
            .field("scale", &self.scale)
            .field("offset", &self.offset)
            .finish_non_exhaustive()
    }
}

//! The same sections drive paint and hit testing. Moving a block changes
//! its rectangle, never its parameter IDs or keyboard traversal order.
mod plan;

use crate::canvas::Rect;
use airwindows_dsp::Metadata;
use airwindows_panel::Size;
use plan::{
    Block::{self, *},
    Plan,
};

pub(crate) const DISPLAY: usize = usize::MAX;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Control {
    pub area: Rect,
    pub id: usize,
    pub label: &'static str,
    pub lamp: Option<usize>,
    pub fader: bool,
    pub strip: bool,
}

#[derive(Debug)]
pub(crate) struct Section {
    pub title: &'static str,
    pub area: Rect,
}

#[derive(Debug)]
pub(crate) struct Layout {
    pub size: Size,
    pub zoom: f32,
    pub meter: Rect,
    pub marks: Vec<(f32, &'static str)>,
    pub controls: Vec<Control>,
    pub sections: Vec<Section>,
}

pub(crate) fn size(desc: &Metadata) -> Size {
    let (width, height) = match desc.name {
        "ConsoleX3" | "ConsoleX3Mono" => (982, 736),
        "ConsoleR" | "ConsoleRMono" => (878, 491),
        "ConsoleXChannel" | "ConsoleXBuss" | "ConsoleXPre" => (1217, 653),
        "ConsoleHChannel" | "ConsoleHPre" => (949, 736),
        "ConsoleHBuss" => (484, 639),
        "ConsoleX2Channel" | "ConsoleX2Pre" => (815, 736),
        "ConsoleX2Buss" => (552, 736),
        _ => unreachable!("only console editors request a layout"),
    };
    Size { width, height }
}

const TITLE: f32 = 28.;

impl Layout {
    pub(crate) fn new(desc: &Metadata) -> Self {
        Self::at(desc, size(desc))
    }

    pub(crate) fn at(desc: &Metadata, size: Size) -> Self {
        let name = desc.name;
        let plan = Plan::new(name, size);
        let mut desk = Self {
            size,
            zoom: 1.,
            meter: plan.meter,
            marks: Vec::new(),
            controls: Vec::new(),
            sections: Vec::new(),
        };
        if plan.blocks.is_empty() {
            return desk;
        }
        let columns = plan.columns as f32;
        let rows = (plan.blocks.len() / plan.columns) as f32;
        // X's strip extends two line widths below its nominal reservation.
        // Subtract that overlap before sizing the artwork so even the
        // shortest one-row layout has room for the fader and its readout.
        let overlap = (plan.meter.y + plan.meter.h - plan.field.y).max(0.);
        let (w, h) = (plan.field.w / columns, (plan.field.h - overlap) / rows);
        // Size the artwork to the *blocks* after reflow. Quantize the font
        // scale so dragging the corner doesn't rasterize every intermediate size.
        let nominal = (w * h).sqrt() / 206.;
        let zoom = nominal.max(nominal.sqrt()).min(w / 132.).min(h / 116.);
        desk.zoom = ((zoom * 16.).floor() / 16.).clamp(1. / 16., 4.);
        let scaled = |r: Rect| {
            Rect::new(
                r.x / desk.zoom,
                r.y / desk.zoom,
                r.w / desk.zoom,
                r.h / desk.zoom,
            )
        };
        let mut field = scaled(plan.field);
        desk.meter = scaled(plan.meter);
        let gap = (desk.meter.y + desk.meter.h + 4. - field.y).max(0.);
        field.y += gap;
        field.h -= gap;

        let (w, h) = (field.w / columns, field.h / rows);
        let mut group = |block: Block, title, ids: &[usize]| {
            let slot = plan
                .blocks
                .iter()
                .position(|&b| b == block)
                .expect("block in plan");
            let x = field.x + (slot % plan.columns) as f32 * w;
            let y = field.y + (slot / plan.columns) as f32 * h;
            let title = match (block, ids) {
                (Top, _) => "High tone",
                (Mid, _) => "Mid tone",
                (Low, _) => "Low tone",
                (_, [id]) => desc.params[*id].name,
                _ => title,
            };
            desk.sections.push(Section {
                title,
                area: Rect::new(x, y, w, h),
            });
            let body = Rect::new(x + 5., y + TITLE, w - 10., h - TITLE - 4.);
            let strip = block == Input && ids.len() >= 5;
            for (i, &id) in ids.iter().enumerate() {
                let label = if ids.len() == 1 {
                    ""
                } else if id == DISPLAY {
                    "Display"
                } else {
                    label_for(block, desc.params[id].name)
                };
                desk.controls.push(Control {
                    area: split(body, ids.len(), i, strip),
                    id,
                    label,
                    lamp: None,
                    fader: id == desc.params.len() - 1,
                    strip,
                });
            }
        };
        let last = desc.params.len() - 1;
        let pan = desc.params.iter().position(|p| p.name == "Pan");
        let single = [last];
        let pair = [pan.unwrap_or(last), last];
        let mut output: &[usize] = if pan.is_some() { &pair } else { &single };
        let lamps: &[(usize, usize)] = match name {
            "ConsoleX3" | "ConsoleX3Mono" => {
                group(
                    Input,
                    "Input",
                    &[12, 13, DISPLAY, 14, 15, 20][..5 + usize::from(pan.is_some())],
                );
                output = &single;
                group(High, "High", &[0, 4]);
                group(HighMid, "High Mid", &[1, 5]);
                group(LowMid, "Low Mid", &[2, 6]);
                group(Bass, "Bass", &[3, 7]);
                group(Dynamics, "Dynamics", &[8, 9, 10, 11]);
                group(Filters, "Filters", &[18, 16, 19, 17]);
                &[(12, 0), (8, 1), (15, 2), (last, 3)]
            }
            "ConsoleR" | "ConsoleRMono" => {
                group(
                    Input,
                    "Input",
                    if pan.is_some() {
                        &[2, 16, 0, 1]
                    } else {
                        &[2, 0, 1]
                    },
                );
                output = &single;
                group(High, "High", &[7, 8, 9]);
                group(HighMid, "Mid", &[10, 11, 12]);
                group(Bass, "Low", &[13, 14, 15]);
                group(Dynamics, "Dynamics", &[3, 4, 5, 6]);
                &[]
            }
            "ConsoleXChannel" | "ConsoleXBuss" | "ConsoleXPre" => {
                group(Air, "Air / Fire", &[2, 3]);
                group(Stone, "Stone", &[4, 5]);
                group(High, "Treble", &[23, 22, 24]);
                group(HighMid, "High Mid", &[26, 25, 27]);
                group(LowMid, "Low Mid", &[29, 28, 30]);
                group(Bass, "Bass", &[32, 31, 33]);
                group(FireComp, "Fire Comp", &[6, 8, 10, 12]);
                group(FireGate, "Fire Gate", &[14, 16, 18, 20]);
                group(StoneComp, "Stone Comp", &[7, 9, 11, 13]);
                group(StoneGate, "Stone Gate", &[15, 17, 19, 21]);
                group(Filters, "Filters", &[1, 0, 34]);
                &[(6, 0), (7, 1), (14, 2), (15, 3)]
            }
            "ConsoleHChannel" | "ConsoleHPre" => {
                group(Input, "Input", &[0, 1]);
                group(Top, "Tone", &[2]);
                group(Mid, "Tone", &[3]);
                group(Low, "Tone", &[4]);
                group(Blend, "Equalizer", &[5]);
                group(High, "Treble", &[7, 6, 8]);
                group(HighMid, "High Mid", &[10, 9, 11]);
                group(LowMid, "Low Mid", &[13, 12, 14]);
                group(Bass, "Bass", &[16, 15, 17]);
                group(Dynamics, "Dynamics", &[18, 19, 20, 21]);
                group(Filters, "Filters", &[23, 22]);
                &[(18, 0), (21, 1), (19, 2), (20, 3)]
            }
            "ConsoleX2Channel" | "ConsoleX2Pre" => {
                group(Input, "Input", &[0, 1]);
                group(High, "High", &[2, 6]);
                group(HighMid, "High Mid", &[3, 7]);
                group(LowMid, "Low Mid", &[4, 8]);
                group(Bass, "Bass", &[5, 9]);
                group(Dynamics, "Dynamics", &[10, 11, 12, 13]);
                group(Filters, "Filters", &[15, 14]);
                &[(10, 0), (13, 1), (11, 2), (12, 3)]
            }
            "ConsoleX2Buss" => {
                group(High, "High", &[0, 4]);
                group(HighMid, "High Mid", &[1, 5]);
                group(LowMid, "Low Mid", &[2, 6]);
                group(Bass, "Bass", &[3, 7]);
                group(Dynamics, "Buss", &[8]);
                &[(8, 0), (9, 1)]
            }
            "ConsoleHBuss" => {
                group(Top, "Tone", &[0]);
                group(Mid, "Tone", &[1]);
                group(Low, "Tone", &[2]);
                group(Filters, "Filters", &[5, 4]);
                group(Dynamics, "Buss", &[3]);
                &[(3, 0), (6, 1)]
            }
            _ => unreachable!(),
        };
        group(Output, "Output", output);
        for label in ["0", "-12", "6", "-6", "-24", "-36"] {
            if let Some(pos) = crate::units::parse(desc, last, label) {
                let pos = pos as f32;
                let span = crate::desk::fader_span(*desk.controls.last().expect("output fader"));
                if desk
                    .marks
                    .iter()
                    .all(|(y, _)| (y - pos).abs() * span >= 14.)
                {
                    desk.marks.push((pos, label));
                }
            }
        }
        for control in &mut desk.controls {
            control.lamp = lamps
                .iter()
                .find(|&&(id, _)| control.id == id)
                .map(|&(_, lamp)| lamp);
        }
        desk
    }

    pub(crate) fn hit(&self, point: [f32; 2]) -> Option<usize> {
        self.controls.iter().position(|c| c.area.contains(point))
    }
}

fn label_for(block: Block, name: &'static str) -> &'static str {
    match block {
        High | HighMid | LowMid | Bass => match name.rsplit(' ').next() {
            Some("Frequency" | "Freq") => "Freq",
            Some("Q") => "Q",
            Some("Crush") => "Crush",
            Some("Resonance") => "Res",
            _ => "Gain",
        },
        FireComp | FireGate | StoneComp | StoneGate => name.rsplit(' ').next().unwrap_or(name),
        _ => match name {
            "Expansion/Compression" => "Exp / Comp",
            "Channel/Bus" => "Mode",
            "Highpass Depth" => "HP depth",
            "Lowpass Depth" => "LP depth",
            "Operating Level" => "Level",
            other => other,
        },
    }
}

fn split(r: Rect, count: usize, i: usize, strip: bool) -> Rect {
    let aspect = r.w / r.h;
    let columns = if strip || count == 1 || aspect < 0.42 {
        1
    } else if count == 3 && r.h >= 130. && aspect < 1.62 {
        // One main EQ knob, with frequency and shape stacked beside it.
        let w = r.w * 0.52;
        return if i == 0 {
            Rect::new(r.x, r.y, w, r.h)
        } else {
            Rect::new(r.x + w, r.y + (i - 1) as f32 * r.h / 2., r.w - w, r.h / 2.)
        };
    } else if count == 4 && aspect <= 2.7 {
        2
    } else if count == 2 && aspect < 0.95 && r.h >= 156. {
        1
    } else {
        count
    };
    let w = r.w / columns as f32;
    let h = r.h / (count / columns) as f32;
    Rect::new(
        r.x + (i % columns) as f32 * w,
        r.y + (i / columns) as f32 * h,
        w,
        h,
    )
}
#[cfg(test)]
pub(crate) fn consoles() -> impl Iterator<Item = &'static Metadata> {
    airwindows_catalog::entries()
        .filter(|entry| entry.has_editor())
        .map(|e| e.metadata)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lamps_follow_the_same_stages_after_reflow() {
        for desc in consoles() {
            let expected: &[&str] = match desc.name {
                "ConsoleX3" | "ConsoleX3Mono" => &["Input", "Threshold", "Tape Drive", "Fader"],
                "ConsoleXChannel" | "ConsoleXPre" | "ConsoleXBuss" => &[
                    "Fire Compressor Threshold",
                    "Stone Compressor Threshold",
                    "Fire Gate Threshold",
                    "Stone Gate Threshold",
                ],
                "ConsoleHBuss" | "ConsoleX2Buss" => &["Threshold", "Pan"],
                "ConsoleHChannel" | "ConsoleHPre" | "ConsoleX2Channel" | "ConsoleX2Pre" => {
                    &["Threshold", "Gate", "Attack", "Release"]
                }
                "ConsoleR" | "ConsoleRMono" => &[],
                _ => unreachable!(),
            };
            for (width, height) in [(240, 1740), (870, 640), (1780, 204)] {
                let layout = Layout::at(desc, Size { width, height });
                let mut lamps = layout
                    .controls
                    .iter()
                    .filter_map(|c| c.lamp.map(|light| (light, desc.params[c.id].name)))
                    .collect::<Vec<_>>();
                lamps.sort_unstable();
                assert!(
                    lamps.into_iter().eq(expected.iter().copied().enumerate()),
                    "{}",
                    desc.name
                );
            }
        }
    }

    #[test]
    fn each_host_control_has_exactly_one_nonoverlapping_hit_target() {
        let mut count = 0;
        for desc in consoles() {
            count += 1;
            let natural = size(desc);
            for size in [
                natural,
                Size {
                    width: 64,
                    height: 64,
                },
                Size {
                    width: 64,
                    height: 16_384,
                },
                Size {
                    width: 16_384,
                    height: 64,
                },
                natural.fit(Size {
                    width: 0,
                    height: 0,
                }),
                natural.fit(Size {
                    width: 128,
                    height: u32::MAX,
                }),
                natural.fit(Size {
                    width: u32::MAX,
                    height: 96,
                }),
                Size {
                    width: 170,
                    height: 170,
                },
                Size {
                    width: 320,
                    height: 900,
                },
                Size {
                    width: 256,
                    height: 1720,
                },
                Size {
                    width: 618,
                    height: 375,
                },
                Size {
                    width: 1470,
                    height: 204,
                },
                Size {
                    width: 1120,
                    height: 98,
                },
                Size {
                    width: 4628,
                    height: 112,
                },
            ] {
                let layout = Layout::at(desc, size);
                if matches!(desc.name, "ConsoleX3" | "ConsoleX3Mono")
                    && size.width.min(size.height) < 170
                {
                    assert!(layout.controls.is_empty());
                    assert!(layout.sections.is_empty());
                    continue;
                }
                let mut ids = Vec::new();
                for (i, c) in layout.controls.iter().enumerate() {
                    assert!(
                        c.area.x >= 0.
                            && c.area.x + c.area.w <= layout.size.width as f32 / layout.zoom
                    );
                    assert!(
                        c.area.y >= 0.
                            && c.area.y + c.area.h <= layout.size.height as f32 / layout.zoom
                    );
                    assert!(
                        c.area.w > 30. && c.area.h > 12.,
                        "{} {size:?} {c:?}",
                        desc.name
                    );
                    assert!(c.area.y >= layout.meter.y + layout.meter.h);
                    if c.fader {
                        assert!(c.area.h >= 76., "{} {size:?} {c:?}", desc.name);
                    } else if !c.strip {
                        assert!(c.area.h >= 38., "{} {size:?} {c:?}", desc.name);
                    }
                    assert_eq!(layout.hit(c.area.mid()), Some(i));
                    for other in &layout.controls[..i] {
                        let a = c.area;
                        let b = other.area;
                        assert!(
                            a.x + a.w <= b.x + 0.01
                                || b.x + b.w <= a.x + 0.01
                                || a.y + a.h <= b.y + 0.01
                                || b.y + b.h <= a.y + 0.01,
                            "{} {:?}",
                            desc.name,
                            c
                        );
                    }
                    if c.id != DISPLAY {
                        ids.push(c.id);
                    }
                }
                ids.sort_unstable();
                assert_eq!(
                    ids,
                    (0..desc.params.len()).collect::<Vec<_>>(),
                    "{}",
                    desc.name
                );
                assert_eq!(desc.params[ids.len() - 1].name, "Fader");
            }
        }
        assert_eq!(count, 13);
    }
}

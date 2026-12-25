//! Desk geometry is shared by painting, pointer hit testing, keyboard
//! traversal and host resize negotiation. Indices are the existing host IDs.
use crate::canvas::Rect;
use airwindows_dsp::Metadata;
use airwindows_panel::Size;

pub(crate) const DISPLAY: usize = usize::MAX;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Control {
    pub area: Rect,
    pub id: usize,
    pub label: &'static str,
    pub lamp: Option<usize>,
    pub fader: bool,
}

#[derive(Debug)]
pub(crate) struct Section {
    pub title: &'static str,
    pub area: Rect,
    pub labels: Vec<(&'static str, [f32; 2])>,
    pub rows: usize,
}

#[derive(Debug)]
pub(crate) struct Layout {
    pub size: Size,
    pub meter: Rect,
    pub controls: Vec<Control>,
    pub sections: Vec<Section>,
    start: f32,
    rows: usize,
    pitch: f32,
    x: f32,
}

const MARGIN: f32 = 17.;
const HEAD: f32 = 58.;
const TITLE: f32 = 35.;

impl Layout {
    pub(crate) fn new(desc: &Metadata) -> Self {
        let name = desc.name;
        let (rows, pitch, meter) = match name {
            "ConsoleR" | "ConsoleRMono" => (3, 127., 0.),
            "ConsoleXChannel" | "ConsoleXBuss" | "ConsoleXPre" => (4, 115., 63.),
            "ConsoleHBuss" => (3, 121., 146.),
            _ => (4, 115., 146.),
        };
        let start = HEAD + if meter == 0. { 4. } else { meter + 24. };
        let mut desk = Self {
            size: Size {
                width: 0,
                height: (start + TITLE + rows as f32 * pitch + 13.) as u32,
            },
            controls: Vec::new(),
            sections: Vec::new(),
            meter: Rect::new(MARGIN, HEAD + 8., 0., meter),
            start,
            rows,
            pitch,
            x: 8.,
        };
        let mut lamps = Vec::new();
        let x3 = matches!(name, "ConsoleX3" | "ConsoleX3Mono");
        match name {
            "ConsoleX3" | "ConsoleX3Mono" => {
                desk.strip("Input", 162., &[12, 15, 14, 13], desc);
                desk.eq(324., &[[0, 4], [1, 5], [2, 6], [3, 7]], "High");
                desk.strip("Dynamics", 186., &[8, 9, 10, 11], desc);
                desk.strip("Filters", 160., &[18, 19, 16, 17], desc);
                lamps.extend([(12, 0), (8, 1), (15, 2), (desc.params.len() - 1, 3)]);
            }
            "ConsoleR" | "ConsoleRMono" => {
                desk.strip("Input", 168., &[3, 1, 2, 0], desc);
                desk.eq(392., &[[7, 8, 9], [10, 11, 12], [13, 14, 15]], "High");
                desk.strip("Dynamics", 168., &[4, 5, 6], desc);
            }
            "ConsoleXChannel" | "ConsoleXBuss" | "ConsoleXPre" => {
                desk.strip("Bands", 125., &[2, 3, 4, 5], desc);
                desk.eq(
                    356.,
                    &[[23, 22, 24], [26, 25, 27], [29, 28, 30], [32, 31, 33]],
                    "Treble",
                );
                for (band, title) in ["Fire", "Stone"].into_iter().enumerate() {
                    let cells =
                        [[6, 14], [8, 16], [10, 18], [12, 20]].map(|row| row.map(|i| i + band));
                    desk.grid(title, 230., &cells, &[], |i, j| {
                        [
                            ["Comp Thresh", "Gate Thresh"],
                            ["Comp Ratio", "Gate Ratio"],
                            ["Attack", "Sustain"],
                            ["Comp Rel", "Gate Rel"],
                        ][i][j]
                    });
                }
                desk.strip("Filters", 126., &[0, 1, 34], desc);
                lamps.extend([(6, 0), (7, 1), (14, 2), (15, 3)]);
            }
            "ConsoleHChannel" | "ConsoleHPre" => {
                desk.strip("Input", 136., &[0, 1, 23, 22], desc);
                desk.strip("Tone", 134., &[2, 3, 4, 5], desc);
                desk.eq(
                    376.,
                    &[[7, 6, 8], [10, 9, 11], [13, 12, 14], [16, 15, 17]],
                    "Crush",
                );
                desk.strip("Dynamics", 153., &[18, 19, 20, 21], desc);
                lamps.extend([(18, 0), (21, 1), (19, 2), (20, 3)]);
            }
            "ConsoleX2Channel" | "ConsoleX2Pre" => {
                desk.strip("Input", 161., &[0, 1, 15, 14], desc);
                desk.eq(342., &[[2, 6], [3, 7], [4, 8], [5, 9]], "High");
                desk.strip("Dynamics", 162., &[10, 11, 12, 13], desc);
                lamps.extend([(10, 0), (13, 1), (11, 2), (12, 3)]);
            }
            "ConsoleX2Buss" => {
                desk.eq(364., &[[0, 4], [1, 5], [2, 6], [3, 7]], "High");

                lamps.extend([(8, 0), (9, 1)]);
            }
            "ConsoleHBuss" => {
                desk.strip("Tone", 164., &[0, 1, 2], desc);
                desk.strip("Buss", 170., &[3, 5, 4], desc);
                lamps.extend([(3, 0), (6, 1)]);
            }
            _ => unreachable!("only the supported console families export the factory"),
        }
        desk.output(desc);
        for control in &mut desk.controls {
            control.lamp = lamps
                .iter()
                .find(|&&(id, _)| control.id == id)
                .map(|&(_, lamp)| lamp);
        }
        desk.size.width = (desk.x + 8.) as u32;
        desk.meter.w = desk.size.width as f32 - 2. * MARGIN;
        if x3 {
            desk.meter.w -= 138.;
            let m = desk.meter;
            desk.control(
                Rect::new(m.x + m.w + 14., m.y + 7., 124., m.h - 14.),
                DISPLAY,
                "Display",
            );
        }
        desk
    }

    fn control(&mut self, area: Rect, id: usize, label: &'static str) {
        self.controls.push(Control {
            area,
            id,
            label,
            lamp: None,
            fader: false,
        });
    }

    fn section(&mut self, title: &'static str, width: f32) -> Rect {
        let area = Rect::new(
            self.x,
            self.start,
            width,
            self.pitch * self.rows as f32 + TITLE,
        );
        self.sections.push(Section {
            title,
            area,
            labels: Vec::new(),
            rows: 1,
        });
        self.x += width;
        Rect::new(area.x + 7., area.y + TITLE, area.w - 14., area.h - TITLE)
    }

    fn strip(&mut self, title: &'static str, width: f32, ids: &[usize], desc: &Metadata) {
        let field = self.section(title, width);
        let h = (field.h / ids.len() as f32).min(self.pitch * 1.34);
        for (row, &id) in ids.iter().enumerate() {
            let label = match desc.params[id].name {
                "Expansion/Compression" => "Expand / Comp",
                "Channel/Bus" => "Mode",
                "Operating Level" => "Level",
                "Highpass Depth" | "Lowpass Depth" => "Depth",
                other => other,
            };
            self.control(
                Rect::new(field.x, field.y + h * row as f32, field.w, h),
                id,
                label,
            );
        }
    }

    fn eq<const N: usize>(&mut self, width: f32, ids: &[[usize; N]], kind: &'static str) {
        let rows: &[&str] = if ids.len() == 3 {
            &["High", "Mid", "Low"]
        } else {
            &["High", "High Mid", "Low Mid", "Bass"]
        };
        let third = match kind {
            "Crush" => "Crush",
            "Treble" => "Res",
            _ => "Q",
        };
        self.grid("Equalizer", width, ids, rows, |_, j| {
            ["Gain", "Freq", third][j]
        });
    }

    fn grid<const N: usize>(
        &mut self,
        title: &'static str,
        width: f32,
        ids: &[[usize; N]],
        rows: &[&'static str],
        label: impl Fn(usize, usize) -> &'static str,
    ) {
        let field = self.section(title, width);
        let gutter = if rows.is_empty() { 0. } else { 58. };
        let w = (field.w - gutter) / N as f32;
        for (i, choices) in ids.iter().enumerate() {
            let y = field.y + self.pitch * i as f32;
            let section = self.sections.last_mut().expect("just added");
            section.rows = ids.len();
            if let Some(row) = rows.get(i) {
                section
                    .labels
                    .push((row, [field.x + gutter / 2., y + self.pitch / 2. + 2.]));
            }
            for (j, &id) in choices.iter().enumerate() {
                self.control(
                    Rect::new(field.x + gutter + w * j as f32, y, w, self.pitch),
                    id,
                    label(i, j),
                );
            }
        }
    }

    fn output(&mut self, desc: &Metadata) {
        let combined = desc.name == "ConsoleX2Buss";
        let mut field = self.section(
            if combined { "Buss" } else { "Output" },
            if combined { 172. } else { 134. },
        );
        if combined {
            self.control(
                Rect::new(field.x, field.y, field.w, self.pitch),
                8,
                "Threshold",
            );
            field.y += self.pitch;
            field.h -= self.pitch;
        }
        if let Some(id) = desc.params.iter().position(|p| p.name == "Pan") {
            self.control(Rect::new(field.x, field.y, field.w, self.pitch), id, "Pan");
            field.y += self.pitch;
            field.h -= self.pitch;
        }
        let id = desc.params.len() - 1;
        self.controls.push(Control {
            area: field,
            id,
            label: "Fader",
            fader: true,
            lamp: None,
        });
    }

    pub(crate) fn hit(&self, point: [f32; 2]) -> Option<usize> {
        self.controls.iter().position(|c| c.area.contains(point))
    }
}

pub(crate) fn size(desc: &Metadata) -> Size {
    Layout::new(desc).size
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
    fn each_host_control_has_exactly_one_nonoverlapping_hit_target() {
        let mut count = 0;
        for desc in consoles() {
            count += 1;
            let layout = Layout::new(desc);
            let mut ids = Vec::new();
            for (i, c) in layout.controls.iter().enumerate() {
                assert!(c.area.x >= 0. && c.area.x + c.area.w <= layout.size.width as f32);
                assert!(c.area.y >= 0. && c.area.y + c.area.h <= layout.size.height as f32);
                assert!(c.area.w >= 70. && c.area.h >= 90.);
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
        assert_eq!(count, 13);
    }
}

//! Port of the default (untilted) PluginEditor::resized arrangements.
//! The original X chooses from the whole window. Later desks use the
//! remaining space *after* reserving their meter, including its width cap.
use crate::canvas::Rect;
use airwindows_panel::Size;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Block {
    High,
    HighMid,
    LowMid,
    Bass,
    Input,
    Dynamics,
    Filters,
    Output,
    Blend,
    Top,
    Mid,
    Low,
    Air,
    Stone,
    FireComp,
    FireGate,
    StoneComp,
    StoneGate,
}

use Block::*;

#[derive(Debug)]
pub(super) struct Plan {
    pub meter: Rect,
    pub field: Rect,
    pub columns: usize,
    pub blocks: &'static [Block],
}

impl Plan {
    pub(super) fn new(name: &str, size: Size) -> Self {
        let (w, h) = (size.width, size.height);
        let root = |side: u32| f64::from(side / 2).cbrt() as u32;
        let inset = |p: u32| Rect::new(p as f32, p as f32, (w - 2 * p) as f32, (h - 2 * p) as f32);
        let mut meter = Rect::default();
        let mut field;
        let columns;
        match name {
            "ConsoleXChannel" | "ConsoleXPre" | "ConsoleXBuss" => {
                // A parent scene may be much wider (or taller) than any
                // native plug-in window. Reserve room for the controls even
                // when the other dimension is only 64 logical units.
                let line = (root(w.max(h)) / 2).min(h / 14).min(w / 8);
                field = inset(line);
                let line = line as f32;
                meter = Rect::new(3. * line, 3. * line, w as f32 - 6. * line, 8. * line);
                field.y += meter.h;
                field.h -= meter.h;
                columns = twelve(w as f32 / h as f32, [0.18, 0.7, 1.2, 3., 5.]);
            }
            "ConsoleX3" | "ConsoleX3Mono" | "ConsoleR" | "ConsoleRMono" => {
                let line = (root(w.min(h)) - 1) as f32;
                field = inset((line * 1.618) as u32);
                if matches!(name, "ConsoleR" | "ConsoleRMono") {
                    columns = six(field.w / field.h, [0.24, 0.72, 2.2]);
                } else {
                    if field.w < 161.8 || field.h < 161.8 {
                        return Self {
                            meter: field,
                            field: Rect::default(),
                            columns: 0,
                            blocks: &[],
                        };
                    }
                    let height = (field.h * 0.381_966_1).min(field.w * 0.618).trunc();
                    meter = Rect::new(
                        field.x + line,
                        field.y + line,
                        field.w - 3. * line,
                        height - 3. * line,
                    );
                    field.y += height;
                    field.h -= height + line;
                    columns = eight(field.w / field.h, 1.);
                }
            }
            _ => {
                let line = root(w.max(h)) - 1;
                field = inset(line);
                let buss = matches!(name, "ConsoleHBuss" | "ConsoleX2Buss");
                let width = field.w + 2. - (line / 2) as f32;
                let fraction = if buss { 0.618_033_9 } else { 0.381_966_1 };
                let height = (field.h * fraction).min(width * 0.618_033_9).trunc();
                meter = Rect::new(field.x, field.y, width, height);
                field.y += height;
                field.h -= height;
                let aspect = field.w / field.h;
                columns = if buss {
                    six(aspect, [0.269, 1.078, 2.427])
                } else if matches!(name, "ConsoleHChannel" | "ConsoleHPre") {
                    twelve(aspect, [0.134, 0.539, 1.213, 2.157, 4.854])
                } else {
                    eight(aspect, 0.99)
                };
            }
        }
        Self {
            meter,
            field,
            columns,
            blocks: order(name, columns),
        }
    }
}

fn six(aspect: f32, limits: [f32; 3]) -> usize {
    [1, 2, 3, 6][limits.partition_point(|&limit| aspect >= limit)]
}

fn eight(aspect: f32, middle: f32) -> usize {
    [1, 2, 4, 8][[0.25, middle, 4.].partition_point(|&limit| aspect >= limit)]
}

fn twelve(aspect: f32, limits: [f32; 5]) -> usize {
    [1, 2, 3, 4, 6, 12][limits.partition_point(|&limit| aspect >= limit)]
}

// Reading order, left to right then top to bottom. The EQ bands reverse
// between a vertical strip and a horizontal bank on most desks.
fn order(name: &str, columns: usize) -> &'static [Block] {
    match name {
        "ConsoleX3" | "ConsoleX3Mono" => match columns {
            1 => &[
                High, HighMid, LowMid, Bass, Dynamics, Filters, Input, Output,
            ],
            2 => &[
                High, Dynamics, HighMid, Filters, LowMid, Input, Bass, Output,
            ],
            _ => &[
                Bass, LowMid, HighMid, High, Dynamics, Filters, Input, Output,
            ],
        },
        "ConsoleX2Channel" | "ConsoleX2Pre" => match columns {
            1 => &[
                High, HighMid, LowMid, Bass, Input, Filters, Dynamics, Output,
            ],
            2 => &[
                High, Input, HighMid, Filters, LowMid, Dynamics, Bass, Output,
            ],
            _ => &[
                Bass, LowMid, HighMid, High, Input, Filters, Dynamics, Output,
            ],
        },
        "ConsoleX2Buss" => match columns {
            1 => &[High, HighMid, LowMid, Bass, Dynamics, Output],
            2 => &[HighMid, High, Bass, LowMid, Dynamics, Output],
            3 => &[LowMid, HighMid, High, Bass, Dynamics, Output],
            _ => &[Bass, LowMid, HighMid, High, Dynamics, Output],
        },
        "ConsoleR" | "ConsoleRMono" => match columns {
            1 => &[High, HighMid, Bass, Dynamics, Input, Output],
            2 => &[High, Dynamics, HighMid, Input, Bass, Output],
            _ => &[Bass, HighMid, High, Dynamics, Input, Output],
        },
        "ConsoleHBuss" => match columns {
            1 => &[Top, Mid, Low, Filters, Dynamics, Output],
            2 => &[Mid, Top, Low, Filters, Dynamics, Output],
            _ => &[Low, Mid, Top, Filters, Dynamics, Output],
        },
        "ConsoleHChannel" | "ConsoleHPre" => match columns {
            1 => &[
                High, HighMid, LowMid, Bass, Input, Blend, Top, Mid, Low, Dynamics, Filters, Output,
            ],
            2 => &[
                HighMid, High, Bass, LowMid, Input, Blend, Mid, Top, Low, Filters, Dynamics, Output,
            ],
            3 => &[
                LowMid, HighMid, High, Bass, Input, Blend, Low, Mid, Top, Filters, Dynamics, Output,
            ],
            4 => &[
                Bass, LowMid, HighMid, High, Blend, Low, Mid, Top, Input, Filters, Dynamics, Output,
            ],
            6 => &[
                Input, Blend, Bass, LowMid, HighMid, High, Low, Mid, Top, Filters, Dynamics, Output,
            ],
            _ => &[
                Input, Low, Mid, Top, Blend, Bass, LowMid, HighMid, High, Filters, Dynamics, Output,
            ],
        },
        "ConsoleXChannel" | "ConsoleXPre" | "ConsoleXBuss" => match columns {
            2 => &[
                FireComp, High, Air, HighMid, FireGate, LowMid, StoneComp, Bass, Stone, Filters,
                StoneGate, Output,
            ],
            3 => &[
                High, StoneComp, FireComp, HighMid, Stone, Air, LowMid, StoneGate, FireGate, Bass,
                Filters, Output,
            ],
            4 => &[
                Bass, LowMid, HighMid, High, FireComp, Air, FireGate, Filters, StoneComp, Stone,
                StoneGate, Output,
            ],
            6 => &[
                StoneComp, Stone, StoneGate, FireComp, Air, FireGate, Bass, LowMid, HighMid, High,
                Filters, Output,
            ],
            _ => &[
                FireComp, Air, FireGate, StoneComp, Stone, StoneGate, Filters, High, HighMid,
                LowMid, Bass, Output,
            ],
        },
        _ => unreachable!("only console editors request a layout"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_width_at_each_upstream_breakpoint() {
        // Measured with the original resized() routines at zero panel tilt.
        // The two heights include both sides of the meter's width cap.
        let check = |name: &str, height, widths: &[(u32, usize)]| {
            for &(width, expected) in widths {
                let columns = |width| Plan::new(name, Size { width, height }).columns;
                assert!(columns(width - 1) < expected, "{name} {width} × {height}");
                assert_eq!(columns(width), expected, "{name} {width} × {height}");
            }
        };
        for name in ["ConsoleXChannel", "ConsoleXBuss", "ConsoleXPre"] {
            check(name, 960, &[(173, 2)]);
            check(name, 325, &[(228, 3), (390, 4), (975, 6), (1625, 12)]);
        }
        for name in ["ConsoleHChannel", "ConsoleHPre"] {
            check(name, 960, &[(130, 2), (396, 3), (723, 4), (1276, 6)]);
            check(name, 325, &[(954, 12)]);
        }
        for name in ["ConsoleHBuss", "ConsoleX2Buss"] {
            check(name, 960, &[(231, 2), (627, 3), (934, 6)]);
        }
        for name in ["ConsoleX2Channel", "ConsoleX2Pre"] {
            check(name, 960, &[(218, 2), (596, 4)]);
            check(name, 325, &[(788, 8)]);
        }
        for name in ["ConsoleX3", "ConsoleX3Mono"] {
            check(name, 960, &[(170, 1), (214, 2), (597, 4)]);
            check(name, 325, &[(772, 8)]);
        }
        for name in ["ConsoleR", "ConsoleRMono"] {
            check(name, 960, &[(237, 2), (697, 3)]);
            check(name, 325, &[(701, 6)]);
        }
    }

    #[test]
    fn vertical_strips_start_with_treble_and_horizontal_banks_with_bass() {
        for name in ["ConsoleX3", "ConsoleX2Channel", "ConsoleR", "ConsoleHPre"] {
            let tall = Plan::new(
                name,
                Size {
                    width: 186,
                    height: 1900,
                },
            );
            assert_eq!(tall.columns, 1);
            assert_eq!(tall.blocks.first(), Some(&High));
            let wide = Plan::new(
                name,
                Size {
                    width: 980,
                    height: 740,
                },
            );
            assert_eq!(wide.blocks.first(), Some(&Bass));
            for plan in [tall, wide] {
                assert_eq!(plan.blocks.last(), Some(&Output));
            }
        }
    }
}

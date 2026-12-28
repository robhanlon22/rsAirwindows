use crate::baseview::{Event, MouseButton, MouseEvent, WindowEvent};
use crate::{
    Console, Rect,
    desk::Desk,
    layout::{DISPLAY, consoles},
};
use airwindows_dsp::Metadata;
use airwindows_panel::{Edit, Feed, Panel, Size};
use keyboard_types::{Key, NamedKey};

fn desk(desc: &'static Metadata) -> Desk {
    Desk::new(panel(desc))
}

fn panel(desc: &'static Metadata) -> Panel {
    Panel {
        desc,
        reader: Feed::subscribe(None),
        value: Box::new(|i| desc.params[i].default),
    }
}

fn key(desk: &mut Desk, key: Key) {
    desk.event(
        &Event::Keyboard(keyboard_types::KeyboardEvent {
            key,
            state: keyboard_types::KeyState::Down,
            ..Default::default()
        }),
        1.,
    );
}

#[test]
fn embedded_tab_returns_to_the_parent_at_both_ends_of_every_desk() {
    use keyboard_types::{KeyState, KeyboardEvent, Modifiers};
    for desc in consoles() {
        let mut console = Console::new(panel(desc)).unwrap();
        let size = console.size();
        let rect = Rect::new(0., 0., size.width as f32, size.height as f32);
        let count = desc.params.len() + usize::from(desc.name.starts_with("ConsoleX3"));
        for modifiers in [Modifiers::empty(), Modifiers::SHIFT] {
            let tab = Event::Keyboard(KeyboardEvent {
                key: Key::Named(NamedKey::Tab),
                state: KeyState::Down,
                modifiers,
                ..Default::default()
            });
            for _ in 0..count {
                assert!(console.event(&tab, 1., rect), "{}", desc.name);
            }
            assert!(!console.event(&tab, 1., rect), "{}", desc.name);
            assert!(console.edits().is_empty());
        }
    }
}

fn move_to(desk: &mut Desk, [x, y]: [f32; 2]) {
    desk.event(
        &Event::Mouse(MouseEvent::CursorMoved {
            position: crate::baseview::dpi::PhysicalPosition::new(
                f64::from(x) * f64::from(desk.layout.zoom),
                f64::from(y) * f64::from(desk.layout.zoom),
            ),
            modifiers: Default::default(),
        }),
        1.,
    );
}

fn down(desk: &mut Desk) {
    desk.event(
        &Event::Mouse(MouseEvent::ButtonPressed {
            button: MouseButton::Left,
            modifiers: Default::default(),
        }),
        1.,
    );
}

#[test]
fn leaving_keyboard_inspection_hides_the_detail_even_when_focus_stays_put() {
    let mut desk = desk(consoles().find(|d| d.name == "ConsoleX3").unwrap());
    desk.resize(Size {
        width: 320,
        height: 720,
    });
    key(&mut desk, Key::Named(NamedKey::Tab));
    let focused = desk.pointer_state();
    assert!(desk.detail_visible());
    let meter = desk.layout.meter.mid();
    move_to(&mut desk, meter);
    assert_eq!(desk.active(), Some(0));
    assert!(!desk.detail_visible());
    assert_ne!(desk.pointer_state(), focused);
}

#[test]
fn steady_strips_settle_but_lamps_and_moving_write_heads_still_repaint() {
    use airwindows_panel::Reading;
    for desc in consoles() {
        let Some(feed) = airwindows_panel::Factory::stream(Some(crate::EDITOR), desc) else {
            continue;
        };
        let mut desk = desk(desc);
        desk.panel.reader = Feed::subscribe(Some(&feed));
        let strip = matches!(
            desc.name,
            "ConsoleXChannel" | "ConsoleXPre" | "ConsoleXBuss"
        );
        let quiet = Reading::default();
        feed.publish(quiet);
        assert!(desk.refresh(), "{}", desc.name);
        feed.publish(quiet);
        assert_eq!(desk.refresh(), !strip, "{}", desc.name);
        // The lamps can change independently of the strip. Only the last
        // reading in a burst supplies the lamp levels for the next paint.
        let lit = Reading {
            lights: [0.5; 4],
            ..quiet
        };
        feed.publish(lit);
        assert!(desk.refresh());
        feed.publish(quiet);
        feed.publish(lit);
        assert_eq!(desk.refresh(), !strip, "{}", desc.name);
        assert!(!desk.refresh());
    }
}

#[test]
fn gestures_have_one_begin_and_end_and_are_closed_on_focus_loss() {
    for desc in consoles() {
        let mut desk = desk(desc);
        let ctrl = desk.layout.controls[0];
        let [x, y] = ctrl.area.mid();
        move_to(&mut desk, [x, y]);
        down(&mut desk);
        move_to(&mut desk, [x, y - 40.]);
        move_to(&mut desk, [x, y + 40.]);
        desk.event(&Event::Window(WindowEvent::Unfocused), 1.);
        let edits = desk.edits();
        assert_eq!(edits.first(), Some(&Edit::Begin(ctrl.id)), "{}", desc.name);
        assert_eq!(edits.last(), Some(&Edit::End(ctrl.id)));
        assert!(
            edits[1..edits.len() - 1]
                .iter()
                .all(|e| matches!(e, Edit::Set(i,v) if *i==ctrl.id && (0.0..=1.0).contains(v)))
        );
    }
}

#[test]
fn typed_values_follow_the_host_parser_and_display_is_editor_local() {
    let mut d = desk(consoles().find(|e| e.name == "ConsoleX3").expect("X3"));
    key(&mut d, Key::Named(NamedKey::Tab));
    key(&mut d, Key::Character("72%".into()));
    key(&mut d, Key::Named(NamedKey::Enter));
    assert_eq!(
        d.edits(),
        [Edit::Begin(12), Edit::Set(12, 0.72), Edit::End(12)]
    );
    let p = d
        .layout
        .controls
        .iter()
        .find(|c| c.id == DISPLAY)
        .expect("display")
        .area
        .mid();
    move_to(&mut d, p);
    let hover = d.pointer_state();
    move_to(&mut d, [p[0], p[1] - 1.]);
    assert_eq!(d.pointer_state(), hover);
    down(&mut d);
    move_to(&mut d, [p[0], p[1] - 100.]);
    assert_ne!(d.pointer_state(), hover);
    d.cancel();
    assert!(d.blend > 0.5);
    assert!(d.edits().is_empty());
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires a Metal device and writes previews to the workspace target directory"]
fn render_consoles() {
    use crate::canvas::Type;
    use crate::gpui::{DevicePixels, size};
    use airwindows_panel::Reading;
    use gpui_platform_apple::metal_renderer::MetalRenderer;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/console-previews");
    std::fs::create_dir_all(&dir).expect("preview directory");
    let mut renderer = MetalRenderer::new_headless(Default::default()).expect("Metal");
    let mut fonts = Type::new().expect("text");
    for desc in consoles() {
        let mut d = desk(desc);
        for (suffix, scale) in [
            ("", 1.),
            ("-active", 1.),
            ("-light", 1.),
            ("-active@2x", 2.),
            ("-signal", 1.),
            ("-signal-light", 1.),
            ("-compact", 0.75),
            ("-wide", 1.),
            ("-portrait", 1.),
            ("-small", 1.),
            ("-detail", 1.),
            ("-meter", 1.),
        ] {
            if suffix == "-signal" {
                d = desk(desc);
                audio::populate(&mut d);
            }
            if suffix == "-active" {
                // Deterministic test columns to inspect all colour fields.
                for i in 0..(d.layout.meter.w * 0.78) as usize {
                    let x = i as f32;
                    let peak = [0., 0.7].map(|offset| {
                        (0.48
                            + 0.23 * (x / 33.).sin()
                            + 0.14 * ((x + offset) * 0.7).sin()
                            + 0.09 * (x / 7.).cos())
                        .abs()
                    });
                    d.meter.push(Reading {
                        peak,
                        rms: peak.map(|v| v * 0.8),
                        slew: peak.map(|v| (0.64 * v * (1. + 0.32 * (x / 13.).sin())).powi(2)),
                        zero: [48. + 70. * (1. + (x / 24.).sin()); 2],
                        lights: [0.7, 0.45, 0., 0.82],
                    });
                }
                d.lights = [0.7, 0.45, 0., 0.82];
            }

            let resized = match suffix {
                "-portrait" => Some((292, 940)),
                "-wide" => Some((1380, 274)),
                "-small" => Some((618, 375)),
                "-detail" => Some((320, 720)),
                "-meter" if matches!(desc.name, "ConsoleX3" | "ConsoleX3Mono") => Some((768, 142)),
                "-meter" => continue,
                _ => None,
            };
            if let Some((width, height)) = resized {
                d.resize(airwindows_panel::Size { width, height });
            }
            if suffix == "-detail" {
                let control = d.layout.controls[0];
                move_to(&mut d, control.area.mid());
            }
            let dims = d.layout.size;
            let appearance = if suffix.ends_with("-light") {
                crate::gpui::WindowAppearance::Light
            } else {
                crate::gpui::WindowAppearance::Dark
            };
            let scene = d.scene(
                scale,
                renderer.sprite_atlas().as_ref(),
                &mut fonts,
                appearance,
            );
            let pixels = |n: u32| DevicePixels((n as f32 * scale) as i32);
            let frame = renderer
                .render_scene_to_image(&scene, size(pixels(dims.width), pixels(dims.height)))
                .expect("draw");
            frame
                .save(dir.join(format!("{}{suffix}.png", desc.name)))
                .expect("save");
        }
    }
}

mod audio;

#[test]
fn only_catalog_consoles_open() {
    static SHORT: Metadata = Metadata::stereo("ConsoleX3", &[]);
    for entry in airwindows_catalog::entries() {
        assert_eq!(
            Console::new(panel(entry.metadata)).is_some(),
            entry.has_editor(),
            "{}",
            entry.metadata.name
        );
    }
    assert!(Console::new(panel(&SHORT)).is_none());
}

#[test]
fn embedded_gestures_match_standalone_in_portrait_and_landscape() {
    let down = Event::Mouse(MouseEvent::ButtonPressed {
        button: MouseButton::Left,
        modifiers: Default::default(),
    });
    let wheel = Event::Mouse(MouseEvent::WheelScrolled {
        delta: crate::baseview::ScrollDelta::Lines { x: 0., y: 1. },
        modifiers: Default::default(),
    });
    for desc in consoles() {
        for (width, height) in [(984, 412), (296, 937)] {
            let mut reference = desk(desc);
            let mut console = Console::new(panel(desc)).expect("console");
            let area = Rect::new(31., 27., width as f32, height as f32);
            reference.resize(Size { width, height });
            let zoom = reference.layout.zoom;
            let cursor = |x: f32, y: f32| {
                Event::Mouse(MouseEvent::CursorMoved {
                    position: crate::baseview::dpi::PhysicalPosition::new(
                        (f64::from(area.x) + f64::from(x) * f64::from(zoom)) * 1.5,
                        (f64::from(area.y) + f64::from(y) * f64::from(zoom)) * 1.5,
                    ),
                    modifiers: Default::default(),
                })
            };
            let [x, y] = reference.layout.controls[0].area.mid();
            assert!(!console.event(&cursor(-10., y), 1.5, area));
            assert!(!console.event(&down, 1.5, area));
            assert!(!console.event(&wheel, 1.5, area));
            let outside = console.pointer_state();
            assert!(console.event(&cursor(x, y), 1.5, area));
            let inside = console.pointer_state();
            assert_ne!(inside, outside);
            assert!(console.event(&cursor(x + 1., y), 1.5, area));
            assert_eq!(console.pointer_state(), inside);
            assert!(!console.event(&cursor(-10., y), 1.5, area));
            assert_eq!(console.pointer_state(), outside);
            move_to(&mut reference, [x, y]);
            assert!(console.event(&cursor(x, y), 1.5, area));
            for event in [&wheel, &down] {
                reference.event(event, 1.);
                assert!(console.event(event, 1.5, area));
            }
            for next in [y - 20., y + 20., -100.] {
                move_to(&mut reference, [x, next]);
                assert!(console.event(&cursor(x, next), 1.5, area));
            }
            reference.cancel();
            if width > height {
                let release = Event::Mouse(MouseEvent::ButtonReleased {
                    button: MouseButton::Left,
                    modifiers: Default::default(),
                });
                assert!(console.event(&release, 1.5, area));
                assert!(!console.event(&release, 1.5, area));
            } else {
                console.cancel();
            }
            assert_eq!(console.edits(), reference.edits(), "{}", desc.name);
            assert!(console.edits().is_empty());
            assert!(!console.event(&wheel, 1.5, area));
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires a Metal device"]
fn render_embedded_consoles() {
    use crate::{
        Canvas, Type,
        gpui::{DevicePixels, size},
    };
    use gpui_platform_apple::metal_renderer::MetalRenderer;

    let mut renderer = MetalRenderer::new_headless(Default::default()).expect("Metal");
    let mut fonts = Type::new().expect("text");
    for desc in consoles() {
        let console = Console::new(panel(desc)).expect("console");
        let dims = Size {
            width: 478,
            height: 380,
        };
        let (w, h) = (dims.width as f32, dims.height as f32);
        let root = Rect::new(0., 0., w + 160., h + 60.);
        let atlas = renderer.sprite_atlas();
        let mut canvas = Canvas::new(
            root,
            2.,
            atlas.as_ref(),
            &mut fonts,
            crate::Palette::cobalt(crate::gpui::WindowAppearance::Dark),
        );
        canvas.rect(root, 0x123456);
        // A clipped desk must reflow just like a standalone Retina surface.
        canvas.clip(Rect::new(130., 30., w - 10., h), |c| {
            console.paint(c, Rect::new(120., 30., w, h));
        });
        canvas.dial(Rect::new(5., 5., 90., 110.), "Freq", "440 Hz", 0.5, true);
        let frame = renderer
            .render_scene_to_image(
                &canvas.finish(),
                size(
                    DevicePixels((root.w * 2.) as i32),
                    DevicePixels((root.h * 2.) as i32),
                ),
            )
            .expect("embedded");
        let mut standalone = desk(desc);
        standalone.resize(dims);
        let scene = standalone.scene(
            2.,
            renderer.sprite_atlas().as_ref(),
            &mut fonts,
            crate::gpui::WindowAppearance::Dark,
        );
        let reference = renderer
            .render_scene_to_image(
                &scene,
                size(
                    DevicePixels(2 * dims.width as i32),
                    DevicePixels(2 * dims.height as i32),
                ),
            )
            .expect("standalone");
        let mut differences = 0;
        for (x, y, pixel) in reference.enumerate_pixels() {
            let actual = frame.get_pixel(x + 240, y + 60);
            if x < 20 {
                assert_eq!(actual, frame.get_pixel(0, 0));
            } else if actual != pixel {
                differences += 1;
            }
        }
        // Subpixel rounding of translated paths can change edge coverage.
        assert!(
            differences < 4 * dims.width * dims.height / 100,
            "{}: {differences} pixels",
            desc.name
        );
    }
}

#[test]
fn resizing_closes_an_edit_once_and_disables_hidden_controls() {
    for desc in consoles() {
        let mut desk = desk(desc);
        let ctrl = desk.layout.controls[0];
        let [x, y] = ctrl.area.mid();
        move_to(&mut desk, [x, y]);
        down(&mut desk);
        move_to(&mut desk, [x, y + 12.]);
        move_to(&mut desk, [x, y - 12.]);
        desk.resize(Size {
            width: 167,
            height: 960,
        });
        desk.resize(Size {
            width: 760,
            height: 169,
        });
        let edits = desk.edits();
        assert_eq!(edits.first(), Some(&Edit::Begin(ctrl.id)), "{}", desc.name);
        assert_eq!(edits.last(), Some(&Edit::End(ctrl.id)));
        assert_eq!(
            edits.iter().filter(|e| matches!(e, Edit::End(_))).count(),
            1
        );
        if desc.name.starts_with("ConsoleX3") {
            assert!(desk.layout.controls.is_empty());
            assert_eq!(desk.active(), None);
            key(&mut desk, Key::Named(NamedKey::Tab));
            key(&mut desk, Key::Named(NamedKey::ArrowUp));
            move_to(&mut desk, [120., 80.]);
            down(&mut desk);
            move_to(&mut desk, [120., 50.]);
            assert!(desk.edits().is_empty());
            desk.resize(Size {
                width: 760,
                height: 170,
            });
            assert_eq!(desk.layout.controls.len(), desc.params.len() + 1);
        }
        desk.cancel();
        assert!(desk.edits().is_empty());
    }
}

#[test]
fn native_host_probe_points_land_on_the_expected_controls_after_reflow() {
    for desc in consoles() {
        let mut d = desk(desc);
        d.resize(Size {
            width: 320,
            height: 720,
        });
        let hit = |x, y| {
            d.layout
                .hit([x / d.layout.zoom, y / d.layout.zoom])
                .map(|i| d.layout.controls[i].id)
        };
        assert_eq!(
            hit(291., 685.),
            Some(desc.params.len() - 1),
            "{}",
            desc.name
        );
        if desc.name == "ConsoleX2Pre" {
            assert_eq!(hit(46., 268.), Some(2));
        }
    }
}

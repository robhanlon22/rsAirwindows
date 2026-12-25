use crate::baseview::{Event, MouseButton, MouseEvent, WindowEvent};
use crate::{
    desk::Desk,
    layout::{DISPLAY, consoles},
};
use airwindows_dsp::Metadata;
use airwindows_panel::{Edit, Feed, Panel};
use keyboard_types::{Key, NamedKey};

fn desk(desc: &'static Metadata) -> Desk {
    Desk::new(Panel {
        desc,
        reader: Feed::subscribe(None),
        value: Box::new(|i| desc.params[i].default),
    })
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

fn move_to(desk: &mut Desk, [x, y]: [f32; 2]) {
    desk.event(
        &Event::Mouse(MouseEvent::CursorMoved {
            position: crate::baseview::dpi::PhysicalPosition::new(f64::from(x), f64::from(y)),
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
    key(&mut d, Key::Character("72".into()));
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
    down(&mut d);
    move_to(&mut d, [p[0], p[1] - 100.]);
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
        let dims = d.layout.size;
        for (suffix, scale) in [
            ("", 1.),
            ("-active", 1.),
            ("-active@2x", 2.),
            ("-signal", 1.),
            ("-compact", 0.75),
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

            let scene = d.scene(scale, renderer.sprite_atlas().as_ref(), &mut fonts);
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

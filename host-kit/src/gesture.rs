//! XTest input on an explicitly opted-in, private Xvfb display. A synthetic
//! high-level drag misses the real X11 pointer and keyboard focus transitions.
use super::Window;
use anyhow::{Result, ensure};
use std::{
    thread::sleep,
    time::{Duration, Instant},
};
use x11rb::{
    CURRENT_TIME,
    protocol::{
        xproto::{
            BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, ConnectionExt, InputFocus,
            MOTION_NOTIFY_EVENT,
        },
        xtest,
    },
};

fn wait_for(label: &str, mut ready: impl FnMut() -> Result<bool>) -> Result<()> {
    let start = Instant::now();
    while !ready()? {
        ensure!(
            start.elapsed() < Duration::from_secs(5),
            "X11 drag did not reach {label}"
        );
        sleep(Duration::from_millis(25));
    }
    Ok(())
}

impl Window {
    fn position(&self, point: (i16, i16), root: u32) -> Result<(i16, i16)> {
        let (x, y) = point;
        ensure!(
            x >= 0 && y >= 0 && (x as u16) < self.size.0 && (y as u16) < self.size.1,
            "point outside test parent"
        );
        let reply = self
            .connection
            .translate_coordinates(self.id, root, x, y)?
            .reply()?;
        ensure!(
            reply.same_screen && reply.child == self.id,
            "test parent obscured"
        );
        Ok((reply.dst_x, reply.dst_y))
    }

    fn press(
        &self,
        point: (i16, i16),
        pointer_root: bool,
        held: impl FnOnce(u32) -> Result<()>,
    ) -> Result<()> {
        ensure!(
            std::env::var("RSAIRWINDOWS_XVFB_DRAG").as_deref() == Ok("1"),
            "XTest requires explicit opt-in on a private Xvfb display"
        );
        let c = &self.connection;
        let root = c.get_geometry(self.id)?.reply()?.root;
        let (x, y) = self.position(point, root)?;
        let from = if pointer_root {
            u32::from(InputFocus::POINTER_ROOT)
        } else {
            self.id
        };
        c.set_input_focus(InputFocus::PARENT, from, CURRENT_TIME)?
            .check()?;
        // A new editor may open under the old pointer. Guarantee a motion
        // event before the press, even when repeating the same click.
        let origin = self.position((i16::from(point.0 == 0 && self.size.0 > 1), 0), root)?;
        let input = |event, button, x, y| -> Result<()> {
            xtest::fake_input(c, event, button, CURRENT_TIME, root, x, y, 0)?.check()?;
            Ok(())
        };
        input(MOTION_NOTIFY_EVENT, 0, origin.0, origin.1)?;
        input(MOTION_NOTIFY_EVENT, 0, x, y)?;
        input(BUTTON_PRESS_EVENT, 1, 0, 0)?;
        let result = held(root);
        input(BUTTON_RELEASE_EVENT, 1, 0, 0)?;
        result
    }

    /// Hold the first left click for 900 ms at a position relative to the parent.
    /// Only use on a private Xvfb display with RSAIRWINDOWS_XVFB_DRAG=1.
    ///
    /// # Errors
    /// Rejects missing opt-in, hidden or invalid targets and X11 errors.
    pub fn click(&self, point: (i16, i16)) -> Result<()> {
        self.press(point, false, |_| {
            sleep(Duration::from_millis(900));
            Ok(())
        })
    }

    /// Drag with a 900 ms hold after focus transfer. Coordinates are relative
    /// to the parent. Poll the host and return (event count, gesture ended).
    /// Pass 0 releases normally. On reopen, moving focus back to the parent
    /// must end the gesture before release. Run only on a private Xvfb display
    /// with RSAIRWINDOWS_XVFB_DRAG=1.
    ///
    /// # Errors
    /// Fails on missing opt-in, invalid targets, X11 errors, missing child
    /// focus or an incomplete host edit.
    pub fn drag(
        &self,
        start: (i16, i16),
        end: (i16, i16),
        pass: usize,
        mut poll: impl FnMut() -> (usize, bool),
    ) -> Result<()> {
        self.press(start, pass != 0, |root| {
            let c = &self.connection;
            let (x, y) = self.position(end, root)?;
            // LV2 adds an intermediate widget between host and editor.
            let mut child = self.id;
            while let [only] = c.query_tree(child)?.reply()?.children[..] {
                child = only;
            }
            ensure!(child != self.id, "missing editor");
            wait_for("child focus", || {
                Ok(c.get_input_focus()?.reply()?.focus == child)
            })?;
            sleep(Duration::from_millis(900));
            xtest::fake_input(c, MOTION_NOTIFY_EVENT, 0, CURRENT_TIME, root, x, y, 0)?.check()?;
            wait_for("first edit", || {
                let (count, ended) = poll();
                ensure!(!ended, "gesture ended before release or blur");
                Ok(count >= 2)
            })?;
            if pass != 0 {
                c.set_input_focus(InputFocus::PARENT, self.id, CURRENT_TIME)?
                    .check()?;
                wait_for("focus cancellation", || Ok(poll().1))?;
            }
            Ok(())
        })?;
        wait_for("gesture end", || Ok(poll().1))
    }
}

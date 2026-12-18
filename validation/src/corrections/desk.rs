//! The C++ renders retain each processor's original slew and gain curves.
//! Constrain the signed accumulator independently on each side.

use super::replace;
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(name, "Desk" | "Desk4" | "TransDesk" | "TubeDesk")
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    for side in ["L", "R"] {
        let suffix = if name == "Desk4" { side } else { "" };
        let delta = format!("slew{suffix} = inputSample{side} - lastSample{side};");
        replace(
            name,
            source,
            &delta,
            1,
            &format!(
                r"{{
            const double rail = fmax(1.0, 1.57079633 / gain);
            inputSample{side} = fmin(rail, fmax(-rail, inputSample{side}));
            {delta}
        }}"
            ),
        )?;
        let sum = format!(
            "inputSample{side} = (lastOutSample{side}*balanceA) + (lastSample{side}*balanceB) + slew{suffix};"
        );
        let update = format!(
            r"{{
            const double target = lastSample{side};
            const double center = lastOutSample{side} * balanceA + target * balanceB;
            const double excess = fabs(center) - fabs(target);
            const double step = fmax(fabs(slew{suffix}), fmax(excess / (128.0 * overallscale), excess - 1.57079633));
            const double radius = fmax(fabs(target) * (1.0 + 2.0 * balanceB), fabs(center) - step);
            inputSample{side} = fmin(radius, fmax(-radius, center + slew{suffix}));
        }}"
        );
        replace(name, source, &sum, 1, &update)?;

        if name == "Desk4" {
            let feed = format!("lastSlew{side} * combSample{side} * prevslew");
            replace(
                name,
                source,
                &format!("inputSample{side} -= ({feed});"),
                1,
                &format!(
                    r"{{
                const double delayed = lastSlew{side};
                const double edge = fabs(delayed) <= 2.0 ? delayed : copysign(4.0 - 4.0 / fabs(delayed), delayed);
                inputSample{side} -= edge * combSample{side} * prevslew;
            }}"
                ),
            )?;
        }
    }
    Ok(())
}

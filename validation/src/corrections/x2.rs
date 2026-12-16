//! Carry crossover integrators through automation in the C++ reference.
use super::{check_occurrences, cuts, unique_offset};
use std::{fmt::Write as _, io};

pub(super) fn applies(name: &str) -> bool {
    matches!(
        name,
        "X2Buss" | "ConsoleX2Pre" | "ConsoleX2Buss" | "ConsoleX2Channel"
    )
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    if !applies(name) {
        return Ok(());
    }
    // Each comparison process renders a single instance, precision and rate.
    // Derive both integrators from the previously applied poles.
    let marker = "lowC[biq_b2] = (1.0 - biqK / lowC[biq_reso] + biqK * biqK) * norm;";
    let end = unique_offset(name, source, marker)? + marker.len();
    let mut update = String::from(
        r"
        {
            static double oldK[9] = {}, oldR[9] = {};
            auto preserve = [&](double *section, int i) {
                const double k = tan(M_PI * section[biq_freq]);
                const double r = 1.0 / section[biq_reso];
                if (oldK[i] && (k != oldK[i] || r != oldR[i])) {
                    const double scale = 1.0 + oldK[i]*(oldR[i]+oldK[i]);
                    const double gain = 1.0 / (1.0 + k*(r+k));
                    auto convert = [&](double &z1, double &z2) {
                        const double low = scale * (z1-z2)/2.0;
                        const double band = scale * (z1+z2)/(2.0*oldK[i]) - oldR[i]*low;
                        z1 = gain * (k*band + (1.0+k*r)*low);
                        z2 = gain * (k*band + (k*r-1.0)*low);
                    };
                    convert(section[biq_sL1], section[biq_sL2]);
                    convert(section[biq_sR1], section[biq_sR2]);
                }
                oldK[i] = k;
                oldR[i] = r;
            };
        ",
    );
    for (i, band) in [
        "highA", "highB", "highC", "midA", "midB", "midC", "lowA", "lowB", "lowC",
    ]
    .into_iter()
    .enumerate()
    {
        check_occurrences(name, source, &format!("{band}[biq_b2] = "), 1)?;
        write!(update, "preserve({band}, {i}); ").expect("writing to a string cannot fail");
    }
    update.push('}');
    source.insert_str(end, &update);
    for band in ["high", "mid", "low"] {
        let marker = format!("{band}LIIR = ({band}LIIR*");
        let amount = format!("(1.0-{band}Coef)");
        let states = ['L', 'R']
            .into_iter()
            .map(|side| format!("{band}{side}IIR"));
        cuts::discharge(name, source, &marker, &amount, states)?;
    }
    Ok(())
}

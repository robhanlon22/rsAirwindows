//! Replay the upstream forward delay in the test host. Search its actual
//! samples for crossings independently of the Rust timestamp history.
use super::{check_occurrences, replace, source_changed, unique_offset};
use std::io;

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let (right, speed, amount) = match name {
        "GlitchShifter" => {
            replace(
                name,
                source,
                "double speed = ((1.0/12.0)*note)+trim;",
                1,
                "double speed = exp2(note/12.0)*(1+(trim<0 ? trim/2 : trim))-1;",
            )?;
            replace(name, source, "if (speed < 0) speed *= 0.5;", 1, "")?;
            ("positionR -= speed;", "speed", "feedback")
        }
        "TripleSpread" => ("positionR += speed;", "-speed", "0.0"),
        _ => return Ok(()),
    };
    let start = unique_offset(name, source, "if (lastwidth != width)")?;
    let end = unique_offset(name, source, "fourthtempL = thirdtempL;")?;
    let old = source
        .get(start..end)
        .ok_or_else(|| source_changed(name, "missing pitch reader"))?;
    for marker in ["positionL -= speed;", right, "tempL /= 2;", "tempR /= 2;"] {
        check_occurrences(name, old, marker, 1)?;
    }
    for side in ['L', 'R'] {
        let record =
            format!("p{side}[count+width] = p{side}[count] = (int)((inputSample{side}*8388352.0)");
        check_occurrences(name, old, &record, 1)?;
        check_occurrences(
            name,
            old,
            &format!("lasttemp{side}*feedback"),
            usize::from(name == "GlitchShifter"),
        )?;
        check_occurrences(
            name,
            old,
            &format!("position{side} = offset{side}[best]-sincezerocross{side};"),
            2,
        )?;
    }
    let reader = format!(
        "const double speeds[] = {{speed, {speed}}};\nconst double returnGain = {amount};\n{READER}"
    );
    source.replace_range(start..end, &reader);
    Ok(())
}

// Each reference process runs one case and constructs one instance.
// The upstream constructor initializes the first 131,074 entries.
const READER: &str = r"
        static int available = 0;
        if (available == 0 || lastwidth != width) {
            available = 0;
            sincezerocrossL = sincezerocrossR = -1;
            lastwidth = width;
        }
        available = std::min(width,available+1);
        const int length = 131074;
        gcount = (gcount+1)%length;
        auto crossed = [](int a, int b){ return a<0 ? b>=0 : a>0 && b<=0; };
        for (int side=0; side<2; ++side) {
            const double delta = speeds[side];
            auto *line = side ? pR : pL;
            auto ago = [&](int age){ return line[(gcount+length-age)%length]; };
            const int prior[] = {side ? lasttempR : lasttempL,
                                 side ? thirdtempR : thirdtempL,
                                 side ? fourthtempR : fourthtempL};
            int &since = side ? sincezerocrossR : sincezerocrossL;
            double &delay = side ? positionR : positionL;
            int &out = side ? tempR : tempL;
            constexpr double scale = 8388352.0;
            const double input = side ? inputSampleR : inputSampleL;
            line[gcount] = int(std::clamp(input*scale+prior[0]*returnGain,-2147483648.,2147483647.));
            delay -= delta;
            bool splice = delay < 0 || delay >= width;
            if (splice) {
                delay = fmod(delay,width);
                if (delay < 0) delay += width;
                const double margin = std::min(32*fabs(delta),width/4.0);
                const double stride = 1+delta;
                double best = INFINITY;
                int rank = 0;
                for (int age=0; since>=0 && age<available && rank<256; ++age) {
                    if (!crossed(ago(age+1),ago(age))) continue;
                    double cost = rank++ * bias;
                    double tap = age-(since+1)*stride;
                    if (tap < (delta>0 ? margin : 0) || tap >= width-(delta>0 ? 0 : margin)) continue;
                    for (int i=0; i<3; ++i) cost += fabs(double(ago(int(tap+(i+1)*stride+1)))-prior[i]);
                    if (cost < best) {
                        delay = tap;
                        best = cost;
                    }
                }
            }
            int base = int(delay);
            double f = delay-base;
            int64_t a = ago(base), b = ago(base+1), c = ago(base+2);
            int64_t sum = int64_t(a*(1-f))+b+int64_t(c*f)-((a-b)-(b-c))/50;
            double x = sum/2;
            if (fabs(x)>scale) x = copysign(2*scale-scale*scale/fabs(x),x);
            out = int(x);
            if (splice) out = (out+prior[0])/2;
            if (crossed(prior[0],out)) since=0;
            else if (since>=0 && ++since>=width) since=-1;
        }
        ";

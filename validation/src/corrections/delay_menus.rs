//! The comparison host keeps each C++ selector and evaluates its
//! original branches independently while a mode change is audible.
use super::unique_offset;
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(name, "Flipity" | "MoNoam" | "VoiceOfTheStarship")
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let (mode, start, end) = match name {
        "Flipity" => ("flipity", "double temp;", "*out1 = inputSampleL;"),
        "MoNoam" => ("processing", "double mid;", "//begin "),
        "VoiceOfTheStarship" => return starship(name, source),
        _ => return Ok(()),
    };
    let a = unique_offset(name, source, start)?;
    let b = unique_offset(name, source, end)?;
    let code = format!(
        r"const double rawL=inputSampleL,rawR=inputSampleR;
        static MenuFade transition;
        auto monitor=transition.render({mode},getSampleRate(),[&](int {mode})->MenuFade::Frame {{
            double inputSampleL=rawL, inputSampleR=rawR;
            {}
            return {{inputSampleL,inputSampleR}};
        }});
        inputSampleL=monitor[0];inputSampleR=monitor[1];
        ",
        &source[a..b]
    );
    source.replace_range(a..b, &code);
    Ok(())
}

fn starship(name: &str, source: &mut String) -> io::Result<()> {
    let a = unique_offset(name, source, "int lowcut = floor(B*16.9);")?;
    let b = unique_offset(name, source, "if (lastAlgorithm != lowcut)")?;
    let c = unique_offset(name, source, "double inputSampleL;")?;
    let d = unique_offset(name, source, "quadratic -= 1;")?;
    let flip = "filterflip = !filterflip;";
    let e = unique_offset(name, source, flip)?;
    // Each algorithm owns the walk and quadratic clock. Advance both
    // from a single pair of random numbers and one interleaving phase.
    let code = format!(
        r"struct Voice {{
            int position, quadratic, last;
            bool left, right;
            double al,bl,cl,ar,br,cr,l[11],r[11];
        }};
        static Voice voices[2]={{{{position,quadratic,lastAlgorithm,flipL,flipR}}}};
        static MenuFade mode;
        {}
        mode.prepare(int(floor(B*16.9)),44100.,voices);
        auto run=[&](int lowcut,Voice& state) -> MenuFade::Frame {{
            auto& [position,quadratic,lastAlgorithm,flipL,flipR,noiseAL,noiseBL,noiseCL,noiseAR,noiseBR,noiseCR,bL,bR]=state;
            double inputSampleL=0., inputSampleR=0.;
            {}
            {}
            return {{inputSampleL,inputSampleR}};
        }};
        auto result=run(mode.from,voices[0]);
        if(mode.from!=mode.to) result=mode.blend(result,run(mode.to,voices[1]));
        inputSampleL=result[0]; inputSampleR=result[1];
        filterflip=!filterflip;",
        &source[c..d],
        &source[b..c],
        &source[d..e]
    );
    source.replace_range(a..e + flip.len(), &code);
    Ok(())
}

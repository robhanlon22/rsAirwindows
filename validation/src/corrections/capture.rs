//! Fork the original capture code, including its held samples. Keep
//! saturation, dither and randomness outside the two running histories.
use super::{source_changed, unique_offset};
use std::io;

pub(super) fn applies(name: &str) -> bool {
    matches!(name, "BitGlitter" | "ElectroHat")
}

pub(super) fn apply(name: &str, source: &mut String) -> io::Result<()> {
    let (begin, end, before, after) = match name {
        "BitGlitter" => (
            "ataDrySampleL = inputSampleL;",
            "if (wet < 1.0)",
            r"static CapturePair<int,std::array<double,12>> heads;
            auto samples=heads.render(divvy,getSampleRate(),[&](int period,auto &state){
                auto& [positionAL,positionAR,positionBL,positionBR,
                    heldSampleAL,heldSampleAR,heldSampleBL,heldSampleBR,
                    ataLastSampleL,ataLastSampleR,lastOutputSampleL,lastOutputSampleR]=state;
                double rateA=1./period,rateB=1.61803398875/period;
                double inputSampleL=shapedL,inputSampleR=shapedR;
                double ataDrySampleL,ataDrySampleR,ataHalfwaySampleL,ataHalfwaySampleR;
            ",
            r"return std::array<double,2>{outputSampleL,outputSampleR};
            });
            double outputSampleL=samples[0], outputSampleR=samples[1];
            ",
        ),
        "ElectroHat" => (
            "if (flip) {",
            "if (wet !=1.0)",
            r"struct Pulse {
                int tick=3746926, previous=0;
                double last[2]={},stored[2]={};
                bool active=true;
            };
            using Pattern=std::array<double,9>;
            static CapturePair<Pattern,Pulse> voices;
            Pattern pattern={double(posA),double(posB),double(posC),double(posD),double(posE),
                double(posF),double(posG),double(deSyn),int(A*5.999)>=3 ? brighten : -1.};
            auto samples=voices.render(pattern,getSampleRate(),[&](const auto& p,Pulse &state){
                int posA=p[0],posB=p[1],posC=p[2],posD=p[3],posE=p[4],posF=p[5],posG=p[6],deSyn=p[7];
                auto& [tik,lok,last,stored,flip]=state;
                auto& [lastSampleL,lastSampleR]=last;
                auto& [storedSampleL,storedSampleR]=stored;
                double brighten=p[8]<0 ? C : p[8];
                double inputSampleL=shapedL,inputSampleR=shapedR;
            ",
            r"return std::array<double,2>{inputSampleL,inputSampleR};
            });
            inputSampleL=samples[0]; inputSampleR=samples[1];
            ",
        ),
        _ => return Ok(()),
    };
    let first = unique_offset(name, source, begin)?;
    let last = unique_offset(name, source, end)?;
    let original = source
        .get(first..last)
        .ok_or_else(|| source_changed(name, "capture order"))?;
    source.replace_range(
        first..last,
        &format!(
            "const double shapedL=inputSampleL, shapedR=inputSampleR;\n{before}{original}{after}"
        ),
    );
    Ok(())
}

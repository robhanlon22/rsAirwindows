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
// Keep the 65536-tick design window. C++ scans the recording directly.
const READER: &str = r"
        static ControlRamp motion[2],echo;
        static GainRamp bend[2];
        const double fb=echo.follow(returnGain,88);
        struct Cursor {
            int width=0, available=0, since=-1, prior[3]={};
            double delay=0., old=0., mix=1.;
        };
        static std::array<Cursor,2> heads[2];
        static MenuFade window;
        window.prepare(width,44100.,heads);
        constexpr int length=65536+13;
        static int history[2][length]={};
        gcount = (gcount+1)%length;
        auto crossed = [](int a, int b){ return a<0 ? b>=0 : a>0 && b<=0; };
        for (int side=0; side<2; ++side) {
            bend[side].retrace(speeds[side]);
            const double delta = bend[side].follow(speeds[side],88);
            const double travel=std::min(1.,fabs(speeds[side])*65536.);
            const double amount=motion[side].follow(travel*travel*(3.-2.*travel),88);
            auto *line=history[side];
            auto ago = [&](int age){ return line[(gcount+length-age)%length]; };
            constexpr double scale = 8388352.0;
            const double input = side ? inputSampleR : inputSampleL;
            const int previous=side ? lasttempR : lasttempL;
            line[gcount] = int(std::clamp(input*scale+previous*fb,-2147483648.,2147483647.));
            auto process=[&](int width,Cursor& head) {
                auto& [current,available,since,prior,delay,old,mix]=head;
                const bool entering=current!=width;
                if(entering) {
                    current=width;
                    available=0;
                    since=-1;
                    mix=1.;
                }
                available=std::min(width,available+1);
                const double before=delay;
                delay -= delta;
                const double epsilon=std::min(0.25*fabs(delta),width*double(std::numeric_limits<float>::epsilon()));
                if(fabs(delay)<=epsilon) delay=0.;
                if(fabs(delay-width)<=epsilon) delay=width;
                bool splice = delay < 0 || delay >= width;
                if (splice) {
                    delay = fmod(delay,width);
                    if (delay < 0) delay += width;
                    const double margin = std::min(fabs(delta)*32.,width/4.0);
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
                auto read=[&](double age) {
                    int base=int(age);
                    double f=age-base;
                    auto endpoint=[&](int i){
                        int64_t a=ago(i), b=ago(i+1), c=ago(i+2);
                        return a+b-((a-b)-(b-c))/50;
                    };
                    int64_t sum = int64_t(endpoint(base)*(1-f)+endpoint(base+1)*f);
                    double x = sum/2;
                    if (fabs(x)>scale) x = copysign(2*scale-scale*scale/fabs(x),x);
                    return int(x);
                };
                int out=read(delay);
                if(splice && entering) out=(out+prior[0])/2;
                else if(splice && mix>=1.) { old=before;mix=0.; }
                if(mix<1.) {
                    old=std::clamp(old-delta,0.,65536.);
                    mix+=std::max(1./32.,2.*fabs(delta)/width);
                    if(mix<1.) out=int(read(old)*(1.-mix)+out*mix);
                }
                if(amount<1.) out=int(read(0.)*(1.-amount)+out*amount);
                if (crossed(prior[0],out)) since=0;
                else if (since>=0 && ++since>=width) since=-1;
                prior[2]=prior[1];prior[1]=prior[0];prior[0]=out;
                return out;
            };
            int sample=process(window.from,heads[0][side]);
            if (window.from!=window.to) {
                int other=process(window.to,heads[1][side]);
                sample=int(sample*(1.-window.mix)+other*window.mix);
            }
            if(side) tempR=sample; else tempL=sample;
        }
        ";

// Keep the upstream feedback limiter and writes. Use the timestamps
// on the original array to look up the age of each moving read head.
pub(super) fn grain(source: &mut String) -> io::Result<()> {
    const NAME: &str = "PitchNasty";
    super::automation::smooth(
        NAME,
        source,
        "double drySampleL = inputSampleL;",
        &["speed", "feedback", "trim", "wet"],
    )?;
    replace(
        NAME,
        source,
        "static ControlRamp rampspeed;",
        1,
        "static GainRamp rampspeed;",
    )?;
    replace(
        NAME,
        source,
        "double speed = rampspeed.follow(",
        1,
        "rampspeed.retrace(targetspeed); double speed = rampspeed.follow(",
    )?;
    replace(
        NAME,
        source,
        "inputSampleL += (feedbackSampleL * feedback);",
        1,
        "static PitchFeedback loopL,loopR;
         feedbackSampleL=loopL.delayed(feedbackSampleL,getSampleRate());
         feedbackSampleR=loopR.delayed(feedbackSampleR,getSampleRate());
         inputSampleL += (feedbackSampleL * feedback);",
    )?;
    let start = unique_offset(NAME, source, "inCount++;")?;
    let end = unique_offset(
        NAME,
        source,
        "if (fabs(inputSampleL) < 1.18e-23) inputSampleL = 0.0;",
    )?;
    for step in [
        "outCount += speed;",
        "if (inCount > width) inCount -= width;",
        "int arrayWidth = floor(width);",
        "inputSampleR = (dR[inCount] * switchAmountR)",
    ] {
        check_occurrences(NAME, &source[start..end], step, 1)?;
    }
    source.replace_range(
        start..end,
        r"
        static TapFade grains;
        static double cycle[2]={};
        const double rate=getSampleRate();
        grains.select((1./261.6)/grindNote,0.,rate);
        if (grains.start) cycle[grains.b]=cycle[grains.a];
        auto splice=[&](int head) {
            double span=grains.x[head]*44100.;
            double &position=cycle[head];
            position+=(1.-speed)/(clock==1?span:grains.x[head]*rate);
            position-=floor(position);
            const double distance=position*span-1.;
            const double length=fmin(0.0015*44100.,0.4*span);
            const double x=fmax(0.,fmin(distance/length,1.));
            const double w=x*x*(3.-2.*x);
            auto read=[&](double *tape,double lag) {
                lag=fmax(0.,fmin(lag,floor(44100.*8./261.6)));
                double scale=(1./44100.)*rate;
                auto tap=[&](int k){
                    return TimedHistory::precise(k*scale,scale,[&](int age){
                        int i=(inCount+10000-age)%10000;
                        return clock-written[i]<valid ? tape[i] : 0.;
                    });
                };
                int age=int(lag);
                return tap(age)*(1.-(lag-age))+tap(age+1)*(lag-age);
            };
            auto output=[&](double *tape) {
                return read(tape,distance)*w+read(tape,distance+span)*(1.-w);
            };
            return std::make_pair(output(dL),output(dR));
        };
        auto frame=splice(grains.a);
        if (grains.a!=grains.b) {
            auto other=splice(grains.b);
            frame.first=frame.first*(1.-grains.mix)+other.first*grains.mix;
            frame.second=frame.second*(1.-grains.mix)+other.second*grains.mix;
        }
        inputSampleL=frame.first;
        inputSampleR=frame.second;
        inCount=(inCount+1)%10000;
        ",
    );
    Ok(())
}

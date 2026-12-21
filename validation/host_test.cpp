// Exercise the same host adapters as the generated batches without an upstream checkout.
#include "reference.hpp"
#include "AUEffectBase.h"
#include <cassert>

struct IndexedEffect : AUEffectBase {
    using AUEffectBase::AUEffectBase;

    ComponentResult GetParameterInfo(AudioUnitScope, AudioUnitParameterID,
                                     AudioUnitParameterInfo &info) {
        info.unit = kAudioUnitParameterUnit_Indexed;
        info.minValue = 1;
        info.maxValue = 5;
        return noErr;
    }
};

// Match the namespace used around each upstream source, including its
// constructor. A second reset must restart the process sequence.
namespace phase_probe {
    using reference_random::rand;
    struct Processor {
        int first = rand();
        int second = rand();
        int draw() { return rand(); }
    };
}

// A real future sample must give the same result as the padded edge.
// Compare whole input, control and dry histories at the same design tick.
static void checkDesignWindow(double rate, std::string_view name) {
    DesignClock padded(rate, name);
    ParallelCorrection<37> full = padded;
    auto render = [](auto &clock, int i) {
        double l=sin(i*.13), r=cos(i*.57), dl, dr;
        DesignClock::Settings p{};
        p[0]=i*.001;
        for(bool live=clock.capture(l,r,{r,l},p);live;live=clock.half && clock.tick(l,r))
            clock.wet.push_back({l+clock.controls[0],r-clock.controls[0]});
        clock.output(l,r,dl,dr);
        return std::array<double,4>{l,r,dl,dr};
    };
    if(padded.half) render(full,0);
    for(int i=0;i<512;++i) {
        auto expected=render(full,i+int(padded.half!=0));
        auto actual=render(padded,i);
        assert(expected==actual);
        assert(full.wet.size()==padded.wet.size());
        assert(full.controls==padded.controls);
    }
}

int main() {
    for(auto effect : {"Edge","GoldenSlew","ConsoleXChannel","Air"})
        for(double rate : {44100.,47952.048,48000.,88200.,96000.,192000.})
            checkDesignWindow(rate,effect);
    reference_random::reset();
    phase_probe::Processor probe;
    assert(probe.first == 16807);
    assert(probe.second == 282475249);
    assert(probe.draw() == 1622650073);
    reference_random::reset();
    assert(probe.draw() == probe.first);
    assert((referenceHeader<AudioEffectX, false>("LeftoMono", false) ==
            "AWREF1 vst64 corrected LeftoMono\n"));
    assert((referenceHeader<AudioEffectX, true>("RightoMono", true) ==
            "AWREF1 vst32 upstream RightoMono\n"));
    assert((referenceHeader<Stereo<IndexedEffect>, false>("BiquadStereo", false) ==
            "AWREF1 au corrected BiquadStereo\n"));

    // Some processors calculate coefficients before the host can set the rate.
    initialRate = 48000;
    AudioEffectX vst(nullptr, 0, 0);
    Fixture<Stereo<IndexedEffect>> au;
    assert(vst.getSampleRate() == 48000);
    assert(au.GetSampleRate() == 48000);

    // A normalized 0.375 maps to 2.5, which the AU rounds up to index 3.
    au.setParameter(0, 0.375f);
    assert(au.GetParameter(0) == 3);
    assert(au.getParameter(0) == 0.5f);
}

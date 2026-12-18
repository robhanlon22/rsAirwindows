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

int main() {
    ReferenceRandom noise;
    assert(noise.next() == 16807);
    assert(noise.next() == 282475249);
    assert(noise.next() == 1622650073);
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

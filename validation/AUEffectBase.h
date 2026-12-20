// Minimal test host for upstream AU-only kernels. No plug-in registration.
#pragma once
#include <algorithm>

using Float32 = float;
using Float64 = double;
using UInt32 = uint32_t;
using ComponentResult = int32_t;
using OSStatus = int32_t;
using Boolean = bool;
using AudioUnit = void*;
using AudioUnitScope = UInt32;
using AudioUnitPropertyID = UInt32;
using AudioUnitElement = UInt32;
using AudioUnitParameterID = UInt32;
using AudioUnitRenderActionFlags = UInt32;
using CFStringRef = const char*;
using CFArrayRef = void*;
#define CFSTR(s) (s)
inline CFArrayRef CFArrayCreate(void*, const void**, size_t, void*) { return nullptr; }
enum {
    noErr = 0, kAudioUnitScope_Global = 0,
    kAudioUnitErr_InvalidProperty, kAudioUnitErr_InvalidParameter,
    kAudioUnitParameterFlag_IsWritable, kAudioUnitParameterFlag_IsReadable,
    kAudioUnitParameterFlag_DisplayLogarithmic,
    kAudioUnitParameterUnit_Generic, kAudioUnitParameterUnit_Indexed,
    kAudioUnitParameterUnit_CustomUnit
};
struct AUChannelInfo { UInt32 inChannels, outChannels; };
struct AudioBufferList { struct { void* mData; } mBuffers[2]; };
struct AudioUnitParameterInfo {
    int unit;
    UInt32 flags;
    CFStringRef unitName;
    float minValue, maxValue, defaultValue;
};

#define COMPONENT_ENTRY(name)
struct AUBase {
    static void FillInParameterName(AudioUnitParameterInfo&, CFStringRef, bool) {}
};

struct AUEffectBase : AUBase {
    explicit AUEffectBase(AudioUnit) {}
    std::array<float, 64> values{};
    double sampleRate = initialRate;
    double GetSampleRate() const { return sampleRate; }
    void CreateElements() {}
    AUEffectBase *Globals() { return this; }
    void UseIndexedParameters(unsigned) {}
    void SetParameter(unsigned i, float value) { values.at(i) = value; }
    float GetParameter(unsigned i) const { return values.at(i); }
    ComponentResult Initialize() { return noErr; }
    ComponentResult Reset(unsigned, unsigned) { return noErr; }
    ComponentResult GetPropertyInfo(unsigned, unsigned, unsigned, unsigned&, Boolean&) { return noErr; }
    ComponentResult GetProperty(unsigned, unsigned, unsigned, void*) { return noErr; }
};

struct AUKernelBase {
    AUEffectBase *host;
    // One state per AU kernel even when the test host splits an edit
    // into single-frame calls on the two independent mono channels.
    BypassFade compressorSwitch, tapeSwitch;
    explicit AUKernelBase(AUEffectBase *host) : host(host) {}
    float GetParameter(unsigned i) const { return host->GetParameter(i); }
    double GetSampleRate() const { return host->GetSampleRate(); }
};

// The host sees a normalized parameter. The AU code reads the original range.
template<class T> struct Unit : T {
    Unit() : T(nullptr) {}
    AudioUnitParameterInfo info(unsigned index) {
        AudioUnitParameterInfo result{};
        if (this->GetParameterInfo(kAudioUnitScope_Global, index, result)) std::abort();
        return result;
    }
    float getParameter(unsigned index) {
        auto range = info(index);
        return (this->GetParameter(index) - range.minValue) / (range.maxValue - range.minValue);
    }
    void setParameter(unsigned index, float value) {
        auto range = info(index);
        // AudioUnitParameterValue is Float32, including for indexed controls.
        float raw = range.minValue + value * (double(range.maxValue) - range.minValue);
        if (range.unit == kAudioUnitParameterUnit_Indexed) raw = std::floor(raw + 0.5);
        this->SetParameter(index, raw);
    }
    static void roundInputs(double **input, unsigned frames) {
        for (unsigned ch = 0; ch < 2; ++ch)
            for (unsigned i = 0; i < frames; ++i) input[ch][i] = float(input[ch][i]);
    }
};

template<class T, class K, class Sample=float> struct DualMono : Unit<T> {
    K left, right;
    DualMono(std::nullptr_t) : left(this), right(this) {
        for (auto kernel : {&left, &right}) {
            kernel->Reset();
            if constexpr (requires { kernel->fpd; }) kernel->fpd = 123456789;
            if constexpr (requires { kernel->fpdL; }) kernel->fpdL = 123456789;
        }
    }
    void processDoubleReplacing(double **in, double **out, unsigned frames) {
        for (unsigned ch = 0; ch < 2; ++ch) {
            std::vector<Sample> input(in[ch], in[ch] + frames), output(frames);
            bool silence = false;
            (ch ? right : left).Process(input.data(), output.data(), frames, 1, silence);
            std::copy(output.begin(), output.end(), out[ch]);
        }
    }
};

template<class T> struct Stereo : Unit<T> {
    Stereo(std::nullptr_t) { this->Reset(0, 0); }
    void processDoubleReplacing(double **in, double **out, unsigned frames) {
        std::vector<float> left(in[0], in[0] + frames), right(in[1], in[1] + frames);
        std::vector<float> outL(frames), outR(frames);
        AudioBufferList input{{{left.data()}, {right.data()}}};
        AudioBufferList output{{{outL.data()}, {outR.data()}}};
        AudioUnitRenderActionFlags flags = 0;
        this->ProcessBufferLists(flags, input, output, frames);
        std::copy(outL.begin(), outL.end(), out[0]);
        std::copy(outR.begin(), outR.end(), out[1]);
    }
};

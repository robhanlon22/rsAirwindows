// Rack owns modules, controls and cables through its C++ API.
// The selected Rust processor and polyphonic bank live behind Core.
#include <rack.hpp>
#include <array>
#include <atomic>
#include <mutex>

using namespace rack;
namespace
{
constexpr unsigned Channels = 16, Slots = 37;
static_assert(engine::PORT_MAX_CHANNELS == Channels);

struct Core;
struct PortFrame
{
    uint32_t channels;
    float volts[Channels];
};
struct Frame
{
    PortFrame inputs[2], cv[Slots];
    float knobs[Slots], atten[Slots];
    float inputGain, outputGain;
    PortFrame outputs[2];
};
static_assert(sizeof(Frame) == 3092 && offsetof(Frame, outputs) == 2956);

extern "C"
{
    uint32_t rsaw_count();
    uint32_t rsaw_params(uint32_t);
    float rsaw_default(uint32_t, uint32_t);
    size_t rsaw_text(uint32_t, uint32_t, uint32_t, float, char *, size_t);
    float rsaw_parse(uint32_t, uint32_t, const char *);
    Core *rsaw_new(uint32_t);
    void rsaw_free(Core *);
    bool rsaw_prepare(const Core *, uint32_t, uint32_t, float);
    void rsaw_step(const Core *, Frame *);
}

enum Field
{
    Slug,
    Label,
    Readout
};
std::string text(unsigned id, Field field, unsigned slot = 0, float value = 0)
{
    char buf[256] = {};
    auto n = rsaw_text(id, field, slot, value, buf, sizeof(buf));
    if (n < sizeof(buf))
        return buf;
    std::vector<char> large(n + 1);
    rsaw_text(id, field, slot, value, large.data(), large.size());
    return large.data();
}

struct Spec
{
    const unsigned id, count;
    const std::string slug;
    std::vector<std::string> labels;
    explicit Spec(unsigned index) : id(index), count(rsaw_params(index)), slug(text(index, Slug))
    {
        for (unsigned i = 0; i < count; ++i)
            labels.push_back(text(id, Label, i));
    }

    // Effect parameters keep descriptor order. Modulation and trims follow.
    unsigned depth(unsigned i) const { return count + i; }
    unsigned level(unsigned side) const { return count * 2 + side; }
};

struct Value : engine::ParamQuantity
{
    unsigned index = 0;
    std::string getDisplayValueString() override
    {
        return text(index, Readout, paramId, getValue());
    }
    void setDisplayValueString(std::string input) override
    {
        float value = rsaw_parse(index, paramId, input.c_str());
        if (value >= 0)
            setValue(value);
    }
};

struct Effect : engine::Module
{
    const Spec &spec;
    Core *core;
    Frame frame{};
    std::atomic<unsigned> mode{0}, block{4};
    std::atomic<float> rate{0.f};
    std::atomic<bool> ready{true};
    std::mutex preparation;

    explicit Effect(const Spec &s) : spec(s), core(rsaw_new(s.id))
    {
        config(2 * s.count + 2, s.count + 2, 2, 0);
        for (int ch = 0; ch < 2; ++ch)
        {
            configInput(ch, ch ? "Right" : "Left / mono");
            configOutput(ch, ch ? "Right" : "Left");
            configBypass(ch, ch);
            auto trim = configParam(s.level(ch), 0, 1, 1, ch ? "Output" : "Input", "%", 0, 100);
            trim->randomizeEnabled = false;
        }
        for (unsigned i = 0; i < s.count; ++i)
        {
            auto &name = s.labels[i];
            auto knob = configParam<Value>(i, 0, 1, rsaw_default(s.id, i), name);
            knob->index = s.id;
            knob->smoothEnabled = true;
            auto depth = configParam(s.depth(i), -1, 1, 0, name + " CV depth", "%", 0, 100);
            depth->randomizeEnabled = false;
            configInput(2 + i, name + " CV");
        }
    }

    ~Effect() override { rsaw_free(core); }

    // Rate changes and context-menu edits may originate on different threads.
    // Read their latest settings under the control-side lock. process() uses
    // only the last complete bank published by the Rust engine.
    void prepare()
    {
        std::lock_guard<std::mutex> guard(preparation);
        ready = rsaw_prepare(core, mode.load(), block.load(), rate.load());
    }
    void onSampleRateChange(const SampleRateChangeEvent &e) override
    {
        rate = e.sampleRate;
        prepare();
    }
    void onReset(const ResetEvent &e) override
    {
        engine::Module::onReset(e);
        mode = 0;
        block = 4;
        prepare();
    }
    void process(const ProcessArgs &) override
    {
        for (unsigned i = 0; i < spec.count + 2; ++i)
        {
            auto &port = i < 2 ? frame.inputs[i] : frame.cv[i - 2];
            port.channels = inputs[i].getChannels();
            inputs[i].readVoltages(port.volts);
        }
        for (unsigned i = 0; i < spec.count; ++i)
        {
            frame.knobs[i] = params[i].getValue();
            frame.atten[i] = params[spec.depth(i)].getValue();
        }
        frame.inputGain = params[spec.level(0)].getValue();
        frame.outputGain = params[spec.level(1)].getValue();
        rsaw_step(core, &frame);
        for (unsigned ch = 0; ch < 2; ++ch)
        {
            outputs[ch].setChannels(frame.outputs[ch].channels);
            outputs[ch].writeVoltages(frame.outputs[ch].volts);
        }
    }

    json_t *dataToJson() override
    {
        return json_pack("{s:i,s:i}", "routing", int(mode.load()), "blockSize", int(block.load()));
    }
    void dataFromJson(json_t *data) override
    {
        auto routing = json_integer_value(json_object_get(data, "routing"));
        auto size = json_integer_value(json_object_get(data, "blockSize"));
        mode = routing >= 0 && routing <= 5 ? routing : 0;
        block = size >= 4 && size <= 64 && (size & (size - 1)) == 0 ? size : 4;
        prepare();
    }
};

#include "panel.hpp"

struct ModelEntry : plugin::Model
{
    Spec spec;
    explicit ModelEntry(unsigned id) : spec(id) { slug = spec.slug; }
    engine::Module *createModule() override
    {
        auto fx = new Effect(spec);
        fx->model = this;
        return fx;
    }
    app::ModuleWidget *createModuleWidget(engine::Module *module) override
    {
        // Rack's module browser requests a preview with no audio instance.
        auto panel = new Face(spec, static_cast<Effect *>(module));
        panel->setModel(this);
        return panel;
    }
};
} // namespace

void init(Plugin *plugin)
{
    for (unsigned i = 0; i < rsaw_count(); ++i)
        plugin->addModel(new ModelEntry(i));
}

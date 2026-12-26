// Exercise the installed ABI of the staged binary using only the Rack SDK.
#ifdef NDEBUG
#undef NDEBUG
#endif
#include <rack.hpp>
#include <cassert>
#include <cstdio>
#include <dlfcn.h>
#include <memory>
#include <set>

using namespace rack;
using Unit = std::unique_ptr<engine::Module>;

static void check(plugin::Model *model)
{
    Unit m(model->createModule());
    assert(m && m->model == model);
    assert(m->inputs.size() >= 2 && m->inputs.size() <= 39 && m->outputs.size() == 2);
    unsigned n = m->inputs.size() - 2;
    assert(m->params.size() == 2 * n + 2);
    for (unsigned i = 0; i < n; ++i)
    {
        auto q = m->paramQuantities[i];
        assert(!q->name.empty() && m->inputInfos[i + 2]->name == q->name + " CV");
        assert(m->params[i].getValue() == q->defaultValue);
        assert(m->paramQuantities[i + n]->minValue == -1 && m->params[i + n].getValue() == 0);
    }
    assert(m->params[2 * n].getValue() == 1 && m->params[2 * n + 1].getValue() == 1);
    for (auto &port : m->outputs)
        port.channels = 1;
    for (auto &port : m->inputs)
        port.channels = 1;
    m->onSampleRateChange({48000, 1.f / 48000});
    for (int i = 0; i < 128; ++i)
    {
        m->inputs[0].setVoltage(i < 64 ? 1.25f : -1.f);
        m->inputs[1].setVoltage(-0.5f);
        m->process({48000, 1.f / 48000, i});
        for (auto &port : m->outputs)
            assert(port.getChannels() == 1 && std::isfinite(port.getVoltage()));
    }
    m->processBypass({48000, 1.f / 48000, 128});
    for (unsigned i = 0; i < 2; ++i)
        assert(m->outputs[i].getVoltage() == m->inputs[i].getVoltage());
}

static void polyphony(plugin::Model *model)
{
    Unit m(model->createModule());
    assert(m->paramQuantities[0]->name == "Bit Shift");
    for (auto &port : m->outputs)
        port.channels = 1;
    m->inputs[0].channels = 16;
    for (int channel = 0; channel < 16; ++channel)
        m->inputs[0].setVoltage(.25f * (channel + 1), channel);
    for (int block : {4, 8, 16, 32, 64})
    {
        auto state = json_pack("{s:i,s:i}", "routing", 1, "blockSize", block);
        m->dataFromJson(state);
        auto saved = m->dataToJson();
        assert(json_equal(saved, state));
        json_decref(saved);
        json_decref(state);
        for (float rate : {44100.f, 47952.05f, 48000.f, 96000.f, 192000.f})
        {
            m->onSampleRateChange({rate, 1 / rate});
            for (int t = 0; t < block * 2; ++t)
            {
                m->process({rate, 1 / rate, t});
                for (auto &port : m->outputs)
                {
                    assert(port.getChannels() == 16);
                    for (int c = 0; c < 16; ++c)
                    {
                        float expected = t < block - 1 ? 0.f : .25f * (c + 1);
                        assert(std::abs(port.getVoltage(c) - expected) < 2e-6f);
                    }
                }
            }
        }
    }
    // A +/-0.2 V cable shifts the exponent by one whole bit. Every other
    // channel moves in the opposite direction, on both sides of the normal.
    m->inputs[2].channels = 16;
    for (int c = 0; c < 16; ++c)
        m->inputs[2].setVoltage(c % 2 ? -.2f : .2f, c);
    m->params[2].setValue(.5f);
    m->params[3].setValue(.25f);
    for (float depth : {-1.f, 1.f})
    {
        m->params[1].setValue(depth);
        m->onSampleRateChange({48000.f, 1.f / 48000});
        for (int t = 0; t < 256; ++t)
            m->process({48000.f, 1.f / 48000, t});
        for (auto &port : m->outputs)
            for (int c = 0; c < 16; ++c)
            {
                float gain = ((c % 2 == 0) == (depth > 0)) ? 2.f : .5f;
                assert(std::abs(port.getVoltage(c) - .25f * (c + 1) * gain / 8) < 2e-6f);
            }
    }
    m->onSampleRateChange({8000.f, 1.f / 8000});
    m->process({8000.f, 1.f / 8000, 0});
    for (auto &port : m->outputs)
        assert(port.getChannels() == 1 && port.getVoltage() == 0.f);
    auto malformed = json_pack("{s:i,s:i}", "routing", 90, "blockSize", 7);
    m->dataFromJson(malformed);
    auto saved = m->dataToJson();
    assert(json_integer_value(json_object_get(saved, "routing")) == 0);
    assert(json_integer_value(json_object_get(saved, "blockSize")) == 4);
    json_decref(saved);
    json_decref(malformed);
}

int main(int argc, char **argv)
{
    assert(argc == 3);
    auto library = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!library)
    {
        std::fprintf(stderr, "%s\n", dlerror());
        return 1;
    }
    auto start = reinterpret_cast<decltype(&::init)>(dlsym(library, "init"));
    assert(start);
    {
        auto manifest = json_load_file(argv[2], JSON_REJECT_DUPLICATES, nullptr);
        assert(manifest);
        plugin::Plugin plugin;
        plugin.fromJson(manifest);
        start(&plugin);
        auto modules = json_object_get(manifest, "modules");
        plugin.modulesFromJson(modules);
        assert(plugin.slug == "rsAirwindows" && plugin.models.size() == 568);
        assert(json_array_size(modules) == plugin.models.size());
        size_t index = 0;
        std::set<std::string> seen;
        for (auto model : plugin.models)
        {
            auto spec = json_array_get(modules, index++);
            assert(model->slug == json_string_value(json_object_get(spec, "slug")));
            assert(model->name == model->slug && !model->hidden && !model->description.empty());
            assert(seen.insert(model->slug).second);
            check(model);
        }
        assert(seen.count("rsPurestGain") && seen.count("rsBitShiftGain"));
        assert(seen.count("rsConsoleXPre") && seen.count("rsMadoggy"));
        polyphony(plugin.getModel("rsBitShiftGain"));
        json_decref(manifest);
    }
    assert(!dlclose(library));
    std::puts("568 native Rack models, stereo renders, bypass, controls, patches and 16 voices at "
              "five rates passed.");
}

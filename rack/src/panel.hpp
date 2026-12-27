// Geometry is shared by the interactive Rack widgets and the SDK render test.
// Keep the effect's control order top to bottom, starting a new column after
// five rows. The browser has a model but no live module.
struct Layout
{
    const unsigned count, columns, rows;
    const float pitch, width;

    explicit Layout(unsigned n)
        : count(n), columns(std::max(1u, (n + 4) / 5)),
          rows(std::max(1u, (n + columns - 1) / columns)), pitch(columns == 1 ? 150.f : 120.f),
          width(columns * pitch)
    {
    }

    Vec knob(unsigned i) const
    {
        return Vec((i / rows + .225f) * pitch, 51 + (i % rows + .5f) * (232.f / rows));
    }
    Vec atten(unsigned i) const { return knob(i).plus(Vec(.315f * pitch, 0)); }
    Vec cv(unsigned i) const { return knob(i).plus(Vec(.55f * pitch, 0)); }
    Vec trim(unsigned side) const
    {
        if (count == 0)
            return Vec(width / 2, 125 + 116 * side);
        return Vec(side ? width - 22 : 22, 305);
    }
    Vec audio(unsigned i) const
    {
        return Vec(i < 2 ? 22 + i * 33 : width - 55 + (i - 2) * 33, 357);
    }
    float knobSize() const { return rows <= 2 ? 46.f : rows == 3 ? 38.f : 30.f; }
    float trimSize() const { return count == 0 ? 70.f : 24.f; }
};

struct PanelColors
{
    NVGcolor face, rail, ink, secondary, level, cv, warning, line, track, dial;
};

const PanelColors &panelColors()
{
    static const PanelColors dark = {
        nvgRGB(25, 29, 38), nvgRGB(18, 21, 28), nvgRGB(245, 245, 247), nvgRGB(194, 201, 213),
        nvgRGB(115, 158, 252), nvgRGB(129, 212, 229), nvgRGB(255, 180, 182),
        nvgRGB(56, 62, 73), nvgRGB(116, 125, 140), nvgRGB(44, 50, 62)};
    static const PanelColors light = {
        nvgRGB(244, 244, 242), nvgRGB(229, 230, 231), nvgRGB(25, 30, 38), nvgRGB(57, 67, 82),
        nvgRGB(52, 89, 197), nvgRGB(8, 76, 104), nvgRGB(134, 20, 38),
        nvgRGB(198, 202, 207), nvgRGB(129, 136, 149), nvgRGB(255, 255, 255)};
    return settings::preferDarkPanels ? dark : light;
}

void rect(NVGcontext *vg, float x, float y, float w, float h, NVGcolor color)
{
    nvgBeginPath(vg);
    nvgRect(vg, x, y, w, h);
    nvgFillColor(vg, color);
    nvgFill(vg);
}

void disc(NVGcontext *vg, float x, float y, float r, NVGcolor color)
{
    nvgBeginPath(vg);
    nvgCircle(vg, x, y, r);
    nvgFillColor(vg, color);
    nvgFill(vg);
}

void caption(NVGcontext *vg, float x, float y, float maxWidth, float size, const std::string &s,
             NVGcolor color, int alignment = NVG_ALIGN_CENTER)
{
    nvgFontSize(vg, size);
    nvgTextAlign(vg, NVG_ALIGN_MIDDLE | alignment);
    float width = nvgTextBounds(vg, 0, 0, s.c_str(), nullptr, nullptr);
    if (width > maxWidth)
        nvgFontSize(vg, size * maxWidth / width);
    nvgFillColor(vg, color);
    nvgText(vg, x, y, s.c_str(), nullptr);
}

void dial(NVGcontext *vg, Vec at, float size, float position, bool atten)
{
    const auto &colors = panelColors();
    constexpr float range = 2.45f;
    const float r = size / 2;
    float angle = (position * 2 - 1) * range;
    nvgSave(vg);
    nvgTranslate(vg, at.x, at.y);
    auto arc = [&](float from, float to, NVGcolor color)
    {
        nvgBeginPath(vg);
        nvgArc(vg, 0, 0, r - 1, from - M_PI_2, to - M_PI_2, NVG_CW);
        nvgStrokeColor(vg, color);
        nvgStrokeWidth(vg, 2.f);
        nvgStroke(vg);
    };
    arc(-range, range, colors.track);
    float zero = atten ? 0.f : -range;
    if (std::abs(angle - zero) > .001f)
        arc(std::min(zero, angle), std::max(zero, angle), atten ? colors.cv : colors.level);
    disc(vg, 0, 0, r - 3, colors.dial);
    nvgRotate(vg, angle);
    rect(vg, -1, 3 - r, 2, r * .56f, atten ? colors.cv : colors.ink);
    nvgRestore(vg);
}

void socketRing(NVGcontext *vg, Vec at, NVGcolor rim)
{
    disc(vg, at.x, at.y, 11.5f, panelColors().rail);
    disc(vg, at.x, at.y, 10.f, rim);
    disc(vg, at.x, at.y, 8.f, nvgRGB(127, 137, 149));
    disc(vg, at.x, at.y, 6.f, nvgRGB(9, 11, 14));
}

void paint(NVGcontext *vg, int font, const Spec &s, const Layout &grid, unsigned mode,
           unsigned block, bool ready)
{
    const auto &colors = panelColors();
    const float w = grid.width;
    nvgSave(vg);
    nvgFontFaceId(vg, font);
    rect(vg, 0, 0, w, 380, colors.face);
    rect(vg, 0, 0, w, 41, colors.rail);
    rect(vg, 0, 326, w, 54, colors.rail);
    rect(vg, 0, 0, 1, 380, colors.line);
    rect(vg, w - 1, 0, 1, 380, colors.line);
    caption(vg, 10, 21, w - (s.count ? 58 : 20), 16, s.slug.substr(2), colors.ink, NVG_ALIGN_LEFT);
    if (s.count)
        caption(vg, w - 10, 21, 34, 10, "± CV", colors.cv, NVG_ALIGN_RIGHT);

    for (unsigned c = 1; c < grid.columns; ++c)
        rect(vg, c * grid.pitch, 46, 1, 232, colors.line);
    for (unsigned i = 0; i < s.count; ++i)
    {
        auto center = grid.knob(i);
        float x = i / grid.rows * grid.pitch;
        caption(vg, x + 11, center.y - grid.knobSize() / 2 - 8, grid.pitch - 22, 11, s.labels[i],
                colors.ink, NVG_ALIGN_LEFT);
        rect(vg, grid.atten(i).x + 11, center.y, .235f * grid.pitch - 16, 1, colors.cv);
    }
    for (unsigned i = 0; i < 2; ++i)
    {
        auto trim = grid.trim(i);
        if (!s.count)
            caption(vg, trim.x, trim.y - 48, 120, 13, i ? "Output" : "Input", colors.ink);
        else
            caption(vg, trim.x + (i ? -24 : 24), trim.y, 22, 10, i ? "OUT" : "IN", colors.secondary);
    }
    static const char *routes[] = {"SUM", "POLY", "PAIRS", "MIX", "SPLIT", "PACK"};
    float y = s.count ? 305 : 300;
    if (ready)
    {
        caption(vg, w / 2, y - 6, w - 114, 9, routes[mode], colors.cv);
        caption(vg, w / 2, y + 6, w - 114, 10, std::to_string(block) + " smp", colors.secondary);
    }
    else
    {
        caption(vg, w / 2, y, w - 114, 10, "RATE", colors.warning);
    }
    for (unsigned i = 0; i < 4; ++i)
    {
        Vec p = grid.audio(i);
        static const char *ports[] = {"L IN", "R IN", "L OUT", "R OUT"};
        caption(vg, p.x, 337, 29, 10, ports[i], i >= 2 ? colors.ink : colors.secondary);
    }
    nvgRestore(vg);
}

struct Control : app::Knob
{
    bool depth = false;
    float initial = 0.f;
    Control()
    {
        minAngle = -2.45f;
        maxAngle = 2.45f;
    }
    void draw(const DrawArgs &args) override
    {
        auto q = getParamQuantity();
        dial(args.vg, box.size.div(2), box.size.x, q ? q->getScaledValue() : initial, depth);
    }
};

struct Jack : app::PortWidget
{
    Jack() { box.size = Vec(24, 24); }
    void draw(const DrawArgs &args) override
    {
        const auto &colors = panelColors();
        auto color = type == engine::Port::OUTPUT ? colors.ink : portId < 2 ? colors.secondary : colors.cv;
        app::PortWidget::draw(args);
        socketRing(args.vg, box.size.div(2), color);
    }
};

struct Face : app::ModuleWidget
{
    const Spec &spec;
    const Layout grid;
    Effect *const fx;

    Face(const Spec &s, Effect *effect) : spec(s), grid(s.count), fx(effect)
    {
        setModule(fx);
        box.size = Vec(grid.width, RACK_GRID_HEIGHT);
        auto add = [&](unsigned param, Vec at, float size, float initial, bool depth = false)
        {
            auto knob = createParam<Control>(at.minus(Vec(size, size).div(2)), fx, param);
            knob->box.size = Vec(size, size);
            knob->initial = initial;
            knob->depth = depth;
            addParam(knob);
        };
        for (unsigned i = 0; i < s.count; ++i)
        {
            add(i, grid.knob(i), grid.knobSize(), rsaw_default(s.id, i));
            add(s.depth(i), grid.atten(i), 22, .5f, true);
            addInput(createInputCentered<Jack>(grid.cv(i), fx, 2 + i));
        }
        for (unsigned i = 0; i < 2; ++i)
        {
            add(s.level(i), grid.trim(i), grid.trimSize(), 1);
            addInput(createInputCentered<Jack>(grid.audio(i), fx, i));
            addOutput(createOutputCentered<Jack>(grid.audio(2 + i), fx, i));
        }
    }

    void draw(const DrawArgs &args) override
    {
        paint(args.vg, APP->window->uiFont->handle, spec, grid, fx ? fx->mode.load() : 0,
              fx ? fx->block.load() : 4, !fx || fx->ready.load());
        app::ModuleWidget::draw(args);
    }
    void appendContextMenu(ui::Menu *menu) override
    {
        if (!fx)
            return;
        menu->addChild(new ui::MenuSeparator);
        menu->addChild(createIndexSubmenuItem(
            "Routing",
            {"Sum to stereo", "Polyphonic", "MixMaster", "MixMaster to stereo sum",
             "MixMaster to polyphonic", "Polyphonic to MixMaster"},
            [m = fx] { return m->mode.load(); },
            [m = fx](size_t selected)
            {
                m->mode = selected;
                m->prepare();
            }));
        menu->addChild(createIndexSubmenuItem(
            "Block size", {"4", "8", "16", "32", "64"},
            [m = fx] { return size_t(std::log2(m->block.load())) - 2; },
            [m = fx](size_t selected)
            {
                m->block = 4 << selected;
                m->prepare();
            }));
        menu->addChild(createMenuItem("Clear effect history", "", [m = fx] { m->prepare(); }));
    }
};

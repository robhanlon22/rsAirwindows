// Build the same module browser widgets as Rack. Exercise every layout and
// paint representative panels through the SDK's actual NanoVG renderer.
#ifdef NDEBUG
#undef NDEBUG
#endif
#include "../rack/src/bridge.cpp"
#include <cassert>
#include <climits>
#include <cstddef>
#include <cstdio>
#include <memory>
#include <stb_image_write.h>
#ifdef __APPLE__
#include <OpenGL/CGLRenderers.h>
#include <OpenGL/OpenGL.h>
#endif

static void render(Face &face, NVGcontext *vg, int font, const std::string &dir)
{
    const int w = 2 * face.box.size.x, h = 2 * face.box.size.y;
    assert(w > 0 && h > 0);
    const auto stride = std::size_t{4} * w;
    assert(stride <= INT_MAX); // The PNG writer takes a signed byte stride.
    auto fb = nvgluCreateFramebuffer(vg, w, h, 0);
    assert(fb);
    nvgluBindFramebuffer(fb);
    glViewport(0, 0, w, h);
    glClear(GL_COLOR_BUFFER_BIT | GL_STENCIL_BUFFER_BIT);
    nvgBeginFrame(vg, w / 2.f, h / 2.f, 2);
    paint(vg, font, face.spec, face.grid, 0, 4, true);
    // Draw the real knobs and jacks without Rack's scene selection overlay.
    face.widget::Widget::draw({vg, face.box, fb});
    nvgEndFrame(vg);
    std::vector<unsigned char> pixels(stride * h);
    glReadPixels(0, 0, w, h, GL_RGBA, GL_UNSIGNED_BYTE, pixels.data());
    assert(glGetError() == GL_NO_ERROR);
    // Check the ring, centre and face contrast on every jack. A clear
    // framebuffer, missing child or clipped column must fail the render.
    assert((pixels[4 * 4] < 100) == settings::preferDarkPanels);
    constexpr int ringOffset = 18;
    for (auto port : face.getPorts())
    {
        Vec center = port->box.getCenter().mult(2);
        const int x = int(center.x), y = int(center.y);
        assert(x >= 0 && x < w - ringOffset && y >= 0 && y < h);
        const auto index = (h - 1 - y) * stride + 4 * x;
        assert(pixels[index + 2] < 45);
        const auto ring = pixels[index + 4 * ringOffset + 2];
        assert(ring > 30 && (ring > 150) == settings::preferDarkPanels);
    }
    auto path = dir + "/" + face.spec.slug + (settings::preferDarkPanels ? ".png" : "-light.png");
    const auto *lastRow = pixels.data() + (h - 1) * stride;
    assert(stbi_write_png(path.c_str(), w, h, 4, lastRow, -int(stride)));
    nvgluBindFramebuffer(nullptr);
    nvgluDeleteFramebuffer(fb);
}

int main(int argc, char **argv)
{
    assert(argc == 3);
#ifdef __APPLE__
    CGLPixelFormatAttribute attrs[] = {kCGLPFARendererID,
                                       CGLPixelFormatAttribute(kCGLRendererGenericFloatID),
                                       CGLPixelFormatAttribute(0)};
    CGLPixelFormatObj format = nullptr;
    GLint count = 0;
    assert(CGLChoosePixelFormat(attrs, &format, &count) == kCGLNoError && count);
    CGLContextObj gl = nullptr;
    assert(CGLCreateContext(format, nullptr, &gl) == kCGLNoError);
    CGLReleasePixelFormat(format);
    assert(CGLSetCurrentContext(gl) == kCGLNoError);
#else
    assert(glfwInit());
    glfwWindowHint(GLFW_VISIBLE, GLFW_FALSE);
    auto win = glfwCreateWindow(640, 480, "Rack panels", nullptr, nullptr);
    assert(win);
    glfwMakeContextCurrent(win);
#endif
    assert(glewInit() == GLEW_OK);
    auto vg = nvgCreateGL2(NVG_ANTIALIAS | NVG_STENCIL_STROKES);
    assert(vg);
    int font = nvgCreateFont(vg, "panel", argv[1]);
    assert(font >= 0);
    {
        Context context;
        contextSet(&context);
        context.event = new widget::EventState;
        bool empty = false, largest = false;
        unsigned painted = 0;
        for (unsigned i = 0; i < rsaw_count(); ++i)
        {
            ModelEntry entry(i);
            auto &s = entry.spec;
            std::unique_ptr<Face> view(static_cast<Face *>(entry.createModuleWidget(nullptr)));
            assert(view->getModel() == &entry && !view->getModule());
            assert(view->box.size.y == RACK_GRID_HEIGHT &&
                   std::fmod(view->box.size.x, RACK_GRID_WIDTH) == 0);
            assert(view->getParams().size() == s.count * 2 + 2);
            assert(view->getInputs().size() == s.count + 2 && view->getOutputs().size() == 2);
            std::vector<Rect> used;
            for (auto child : view->children)
            {
                assert(view->box.contains(child->box));
                for (auto rect : used)
                    assert(!rect.intersects(child->box));
                used.push_back(child->box);
            }
            if ((!empty && !s.count) || (!largest && s.count == Slots) ||
                s.slug == "rsPurestGain" || s.slug == "rsGalactic")
            {
                for (bool dark : {true, false})
                {
                    settings::preferDarkPanels = dark;
                    render(*view, vg, font, argv[2]);
                    ++painted;
                }
            }
            empty |= s.count == 0;
            largest |= s.count == Slots;
        }
        assert(painted == 8 && empty && largest);
    }
    contextSet(nullptr);
    std::printf("%u module browser layouts and eight panel renders passed on %s.\n", rsaw_count(),
                glGetString(GL_RENDERER));
    nvgDeleteGL2(vg);
#ifdef __APPLE__
    CGLSetCurrentContext(nullptr);
    CGLReleaseContext(gl);
#else
    glfwDestroyWindow(win);
    glfwTerminate();
#endif
}

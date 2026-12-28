# rsAirwindows for VCV Rack 2

rsAirwindows gives you 568 audio effects as separate modules for the
VCV Rack 2 modular synthesizer. You can modulate each control with a
control voltage (CV) and set how far it moves. To try several effects
without repatching the cables, use [Consolidated for Rack](https://robhanlon22.github.io/rsAirwindows/consolidated/rack/).

Panels follow Rack’s light or dark panel preference.

<!-- patch -->

<h2 id="patch">Modulate a gain control</h2>

1. Set Rack to 44.1–192 kHz and turn down your monitors. Search for
   [rsPurestGain](https://robhanlon22.github.io/rsAirwindows/plugins/purestgain/)
   in the module browser.
2. Patch a mono signal to **L IN** and connect both outputs to a mixer. The
   right input follows the left until you patch it. A signal at ±5 V reaches
   digital full scale.
3. Leave **Slow Fade** fully clockwise. Turn **Gain** a little to the left.
   Listen for a quieter signal, then reset Gain to its center.
4. Patch a slow bipolar LFO to the CV jack on the Gain row. Turn the small
   depth knob slightly clockwise. The output should rise and fall. Move it left
   of center to reverse the motion.

**IN** and **OUT** adjust the level before and after processing. Fully
clockwise is unity gain. On effects with no parameters these are the only
knobs. Consoles use Rack controls and patch points. The custom desks appear in
the DAW plug-ins.

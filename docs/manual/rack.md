# rsAirwindows for VCV Rack 2

rsAirwindows adds 565 separate effects to VCV Rack 2. Each effect parameter
has its own control voltage (CV) input and depth knob. To switch effects
without repatching, use [Consolidated for Rack](https://robhanlon22.github.io/rsAirwindows/consolidated/rack/).

Panels follow Rack’s light or dark panel preference.

<!-- patch -->

<h2 id="patch">Sweep a filter over a bass note</h2>

One held bass note can sound like a series of pitches as a resonant
filter sweeps across its overtones.

Turn down your monitors first. A signal at ±5 V reaches digital full scale,
and raising **Resonance** can make the filter louder. Set Rack to 44.1–192 kHz.

1. Add [rsDattorro](https://robhanlon22.github.io/rsAirwindows/plugins/dattorro/)
   from the module browser. Set **Output** to 25%. Leave **Frequency** and
   **Resonance** at 50%.
2. Patch a low sawtooth note into **L IN**. Leave **R IN** empty so it
   follows the left input. Connect **L OUT** and **R OUT** to your mixer.
3. Set a low-frequency oscillator (LFO) to 0.25 Hz. Patch its ±5 V sine
   wave to the CV jack on the **Frequency** row. With the small depth
   knob centered, the note still sounds steady.
4. Turn the depth knob clockwise to 25%. **Frequency** now sweeps between
   25% and 75% every four seconds. Listen for individual overtones to
   ring out as the note brightens, then fade as the filter closes.

Turn the large **Frequency** knob to choose which overtones you hear.
Turn the depth knob left of center to reverse the sweep.

The **IN** and **OUT** knobs trim the level before and after the effect.
Fully clockwise is unity gain. On effects without parameters, the only
knobs are **Input** and **Output**. Consoles use Rack controls and patch
points. The custom desks appear in the DAW plug-ins.

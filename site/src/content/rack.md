## Modulation

Center the blue depth knob for no modulation. At full clockwise depth, +5 V
adds one full turn and −5 V subtracts one. The control stops at either end
of its range. Turn left of center to invert. A mono CV cable affects every
voice. A polyphonic cable sends a separate value to each voice.

## Routing

Right-click the panel and choose **Routing**. Start with **Sum to stereo**
for a mono or stereo signal. Summing many voices can raise the level.
Turn down the input trim before switching from polyphonic to summed audio.

| Mode | Inputs | Outputs |
| --- | --- | --- |
| Sum to stereo | Sum each cable. An empty right jack follows the left. | One stereo voice |
| Polyphonic | One voice per channel, left and right cables | Up to 16 stereo voices |
| MixMaster | Interleaved L/R pairs on each cable | Interleaved pairs |
| MixMaster to stereo sum | Sum left and right separately across both cables | One stereo voice |
| MixMaster to polyphonic | Interleaved pairs | Separate left and right cables |
| Polyphonic to MixMaster | Separate left and right cables | Interleaved pairs |

MixMaster places pairs 1–8 on the first cable and 9–16 on the second. Each
voice has its own processor and history. Polyphonic modes prepare all 16
voices. Large delays and reverbs can use substantial memory.

## Timing

Choose a Rack rate from 44.1 through 192 kHz. Unsupported rates mute the
module. Right-click and choose **Block size** to set how often the module
reads the knobs and CV inputs. It reads them at the end of each block.

| Block size | Added delay |
| --- | --- |
| 4 samples | 3 samples |
| 8 samples | 7 samples |
| 16 samples | 15 samples |
| 32 samples | 31 samples |
| 64 samples | 63 samples |

Start at 4. Larger blocks reduce callback overhead and slow the response to
modulation. When aligning a parallel path, include the effect’s own latency.
[Rack delays each cable by one sample](https://vcvrack.com/manual/VoltageStandards).

**Clear effect history** silences tails without changing the controls.
Changing the routing, effect, sample rate or block size starts a fresh history.

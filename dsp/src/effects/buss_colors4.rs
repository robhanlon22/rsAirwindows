//! BussColors4 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&[
    "Dark", "Rock", "Lush", "Vibe", "Holo", "Punch", "Steel", "Tube",
]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BussColors4",
    "rsbsc4",
    &[
        Parameter::new("Color", 0.0).menu(MODES),
        Parameter::new("Input Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Output Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    b_l: Box<[f64]>,
    b_r: Box<[f64]>,
    d_l: [f64; 100],
    d_r: [f64; 100],
    c: [i32; 35],
    g: [f64; 9],
    outg: [f64; 9],
    control_l: f64,
    control_r: f64,
    slowdyn_l: f64,
    slowdyn_r: f64,
    gcount: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            b_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.b_l), 0.0, 175),
            b_r: crate::buffer(old.map(|s| &mut s.b_r), 0.0, 175),
            d_l: [0.0; 100],
            d_r: [0.0; 100],
            c: [0; 35],
            g: [0.0; 9],
            outg: [0.0; 9],
            control_l: 0.0,
            control_r: 0.0,
            slowdyn_l: 0.0,
            slowdyn_r: 0.0,
            gcount: 0,
            noise: crate::noise::Stereo::default(),
        };
        for count in 0i32..34 {
            state.c[count as usize] = count;
        }
        state.g[1] = f64::powf(10.0, -5.2 / 14.0);
        state.g[2] = f64::powf(10.0, -6.2 / 14.0);
        state.g[3] = f64::powf(10.0, -2.9 / 14.0);
        state.g[4] = f64::powf(10.0, -1.1 / 14.0);
        state.g[5] = f64::powf(10.0, -5.1 / 14.0);
        state.g[6] = f64::powf(10.0, -3.6 / 14.0);
        state.g[7] = f64::powf(10.0, -2.3 / 14.0);
        state.g[8] = f64::powf(10.0, -2.9 / 14.0);
        state.outg[1] = f64::powf(10.0, -0.3 / 14.0);
        state.outg[2] = f64::powf(10.0, 0.5 / 14.0);
        state.outg[3] = f64::powf(10.0, -0.7 / 14.0);
        state.outg[4] = f64::powf(10.0, -0.6 / 14.0);
        state.outg[5] = f64::powf(10.0, -0.2 / 14.0);
        state.outg[6] = f64::powf(10.0, 0.3 / 14.0);
        state.outg[7] = f64::powf(10.0, 0.1 / 14.0);
        state.outg[8] = f64::powf(10.0, 0.9 / 14.0);
        state
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_color, control_input_trim, control_output_trim, control_dry_wet] = params;
        let mut overallscale = crate::math::scale(sample_rate);
        overallscale = overallscale.clamp(1.0, 4.5);
        let max_convolution_buffer_size: i32 = (34.0 * overallscale) as i32;
        for count in 0i32..34 {
            self.c[count as usize] = (f64::from(count) * overallscale) as i32;
        }
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut applyconv_l: f64;
        let mut applyconv_r: f64;
        let mut offset_a: i32 = 3;
        let mut dynamicconv_l: f64;
        let mut dynamicconv_r: f64;
        let mut gain: f64 = 0.436;
        let mut outgain: f64 = 1.0;
        let mut bridgerectifier: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let console = MODES.index(control_color) + 1;
        match console {
            1 => {
                offset_a = 4;
                gain = self.g[1];
                outgain = self.outg[1];
            }
            2 => {
                offset_a = 3;
                gain = self.g[2];
                outgain = self.outg[2];
            }
            3 => {
                offset_a = 5;
                gain = self.g[3];
                outgain = self.outg[3];
            }
            4 => {
                offset_a = 8;
                gain = self.g[4];
                outgain = self.outg[4];
            }
            5 => {
                offset_a = 5;
                gain = self.g[5];
                outgain = self.outg[5];
            }
            6 => {
                offset_a = 7;
                gain = self.g[6];
                outgain = self.outg[6];
            }
            7 => {
                offset_a = 7;
                gain = self.g[7];
                outgain = self.outg[7];
            }
            8 => {
                offset_a = 6;
                gain = self.g[8];
                outgain = self.outg[8];
            }
            _ => {}
        }
        offset_a = (f64::from(offset_a) * overallscale) as i32;
        if offset_a < 3 {
            offset_a = 3;
        }
        gain *= f64::powf(10.0, (f64::from(control_input_trim) * 36.0 - 18.0) / 14.0);
        outgain *= f64::powf(
            10.0,
            (f64::from(control_output_trim) * 36.0 - 18.0 + 3.3) / 14.0,
        );
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            if gain != 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
            }
            bridgerectifier = f64::abs(input_sample_l);
            self.slowdyn_l *= 0.999;
            self.slowdyn_l += bridgerectifier;
            if self.slowdyn_l > 1.5 {
                self.slowdyn_l = 1.5;
            }
            dynamicconv_l = 2.5 + self.slowdyn_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier;
            } else {
                input_sample_l = -bridgerectifier;
            }
            bridgerectifier = f64::abs(input_sample_r);
            self.slowdyn_r *= 0.999;
            self.slowdyn_r += bridgerectifier;
            if self.slowdyn_r > 1.5 {
                self.slowdyn_r = 1.5;
            }
            dynamicconv_r = 2.5 + self.slowdyn_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier;
            } else {
                input_sample_r = -bridgerectifier;
            }
            if self.gcount < 0 || self.gcount > 44 {
                self.gcount = 44;
            }
            self.d_l[(self.gcount + 44) as usize] = {
                self.d_l[self.gcount as usize] = f64::abs(input_sample_l);
                self.d_l[self.gcount as usize]
            };
            self.control_l += self.d_l[self.gcount as usize] / f64::from(offset_a);
            self.control_l -= self.d_l[(self.gcount + offset_a) as usize] / f64::from(offset_a);
            self.control_l -= 1e-06;
            self.control_l = self.control_l.clamp(0.0, 100.0);
            applyconv_l = self.control_l / f64::from(offset_a) * dynamicconv_l;
            self.d_r[(self.gcount + 44) as usize] = {
                self.d_r[self.gcount as usize] = f64::abs(input_sample_r);
                self.d_r[self.gcount as usize]
            };
            self.control_r += self.d_r[self.gcount as usize] / f64::from(offset_a);
            self.control_r -= self.d_r[(self.gcount + offset_a) as usize] / f64::from(offset_a);
            self.control_r -= 1e-06;
            self.control_r = self.control_r.clamp(0.0, 100.0);
            applyconv_r = self.control_r / f64::from(offset_a) * dynamicconv_r;
            self.gcount -= 1;
            {
                let mut count: i32 = max_convolution_buffer_size;
                while count > 0 {
                    self.b_l[count as usize] = self.b_l[(count - 1) as usize];
                    count -= 1;
                }
            }
            self.b_l[0] = input_sample_l;
            {
                let mut count: i32 = max_convolution_buffer_size;
                while count > 0 {
                    self.b_r[count as usize] = self.b_r[(count - 1) as usize];
                    count -= 1;
                }
            }
            self.b_r[0] = input_sample_r;
            match console {
                1 => {
                    input_sample_l += self.b_l[self.c[1] as usize]
                        * (0.6128328894220132 + 0.00024011410669522 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[2] as usize]
                        * (0.24036380659761222 - 0.00020789518206241 * applyconv_l);
                    input_sample_l += self.b_l[self.c[3] as usize]
                        * (0.09104669761717916 + 0.00012829642741548 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[4] as usize]
                        * (0.02378290768554025 - 0.0001767364647044 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[5] as usize]
                        * (0.02832818490275965 - 0.00013536187747384 * applyconv_l);
                    input_sample_l += self.b_l[self.c[6] as usize]
                        * (0.03268797679215937 + 0.00015035126653359 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[7] as usize]
                        * (0.04024464202655586 - 0.00015034923056735 * applyconv_l);
                    input_sample_l += self.b_l[self.c[8] as usize]
                        * (0.01864890074318696 + 0.00014513281680642 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[9] as usize]
                        * (0.01632731954100322 - 0.00015509089075614 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[10] as usize]
                        * (0.00318907090555589 - 0.0001478481207655 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[11] as usize]
                        * (0.00208573465221869 - 0.00015350520779465 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[12] as usize]
                        * (0.00907033901519614 - 0.0001544296415725 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[13] as usize]
                        * (0.00199458794148013 - 0.00015595640046297 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[14] as usize]
                        * (0.00705979153201755 - 0.00015730069418051 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[15] as usize]
                        * (0.00429488975412722 - 0.00015743697943505 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[16] as usize]
                        * (0.00497724878704936 - 0.00016014760011861 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[17] as usize]
                        * (0.00506059305562353 - 0.00016194824072466 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[18] as usize]
                        * (0.00483432223285621 - 0.00016329050124225 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[19] as usize]
                        * (0.00495100420886005 - 0.00016297509798749 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[20] as usize]
                        * (0.00489319520555115 - 0.00016472839684661 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[21] as usize]
                        * (0.00489177657970308 - 0.0001679187586663 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[22] as usize]
                        * (0.00487900894707044 - 0.00016755993898534 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[23] as usize]
                        * (0.00486234009335561 - 0.00016968157345446 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[24] as usize]
                        * (0.00485737490288736 - 0.00017180713324431 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[25] as usize]
                        * (0.00484106070563455 - 0.00017251073661092 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[26] as usize]
                        * (0.0048321942940841 - 0.00017321683790891 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[27] as usize]
                        * (0.0048201359743755 - 0.00017392186866488 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[28] as usize]
                        * (0.00480949628051497 - 0.00017569098775602 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[29] as usize]
                        * (0.00479992055604049 - 0.00017746046369449 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[30] as usize]
                        * (0.00478750757986987 - 0.00017745630047554 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[31] as usize]
                        * (0.0047782865118574 - 0.00017958043287604 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[32] as usize]
                        * (0.00476906544384494 - 0.00018170456527653 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[33] as usize]
                        * (0.00475700712413634 - 0.00018099144598088 * applyconv_l);
                }
                2 => {
                    input_sample_l += self.b_l[self.c[1] as usize]
                        * (0.6788791618527406 + 0.00068787552301086 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[2] as usize]
                        * (0.25671050678827934 + 0.0001769174945449 * applyconv_l);
                    input_sample_l += self.b_l[self.c[3] as usize]
                        * (0.1513583989661528 + 7.481480365043e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[4] as usize]
                        * (0.11813512969090802 + 5.191138121359e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[5] as usize]
                        * (0.08329104347166429 + 1.871054659794e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[6] as usize]
                        * (0.07663817456103936 + 2.751359071705e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[7] as usize]
                        * (0.05477586152148759 + 7.44843212679e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[8] as usize]
                        * (0.05547314737187786 + 1.025289931145e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[9] as usize]
                        * (0.03822948356540711 - 2.49791561457e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[10] as usize]
                        * (0.04199383340841713 - 6.7328840674e-07 * applyconv_l);
                    input_sample_l += self.b_l[self.c[11] as usize]
                        * (0.02695796542339694 - 7.96704606548e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[12] as usize]
                        * (0.03228715059431878 - 5.79711816722e-06 * applyconv_l);
                    input_sample_l += self.b_l[self.c[13] as usize]
                        * (0.01846929689819187 - 9.8401780495e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[14] as usize]
                        * (0.02528050435045951 - 7.01189792484e-06 * applyconv_l);
                    input_sample_l += self.b_l[self.c[15] as usize]
                        * (0.01207844846859765 - 1.522630289356e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[16] as usize]
                        * (0.01894464378378515 - 1.20545637208e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[17] as usize]
                        * (0.00667804407593324 - 1.343604283817e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[18] as usize]
                        * (0.0140841804547313 - 1.246443581504e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[19] as usize]
                        * (0.00228696509481569 - 1.506764046927e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[20] as usize]
                        * (0.01006277891348454 - 9.70723079112e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[21] as usize]
                        * (0.00132368373546377 + 1.188847238761e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[22] as usize]
                        * (0.00676615715578373 - 1.209129844861e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[23] as usize]
                        * (0.00426288438418556 + 1.286836943559e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[24] as usize]
                        * (0.00408897698639688 - 1.102542567911e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[25] as usize]
                        * (0.00662040619382751 + 1.206328529063e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[26] as usize]
                        * (0.00196101294183599 - 9.50703614981e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[27] as usize]
                        * (0.00845620581010342 + 1.279970295678e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[28] as usize]
                        * (0.00032595215043616 - 9.20518241371e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[29] as usize]
                        * (0.00982957737435458 + 1.177745362317e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[30] as usize]
                        * (0.00086920573760513 + 9.13758382404e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[31] as usize]
                        * (0.01079020871452061 + 9.00750153697e-06 * applyconv_l);
                    input_sample_l += self.b_l[self.c[32] as usize]
                        * (0.0016761360633446 + 7.32769151038e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[33] as usize]
                        * (0.01138050011044332 + 9.46908207442e-06 * applyconv_l);
                }
                3 => {
                    input_sample_l += self.b_l[self.c[1] as usize]
                        * (0.2064160269316795 - 0.00078952185394898 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[2] as usize]
                        * (0.07601816702459827 + 0.00022786334179951 * applyconv_l);
                    input_sample_l += self.b_l[self.c[3] as usize]
                        * (0.03929765560019285 - 0.00054517993246352 * applyconv_l);
                    input_sample_l += self.b_l[self.c[4] as usize]
                        * (0.00298333157711103 - 0.00033083756545638 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[5] as usize]
                        * (0.0072400628230461 + 0.00045483683460812 * applyconv_l);
                    input_sample_l += self.b_l[self.c[6] as usize]
                        * (0.03073108963506036 - 0.00038190060537423 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[7] as usize]
                        * (0.02332434692533051 + 0.00040347288688932 * applyconv_l);
                    input_sample_l += self.b_l[self.c[8] as usize]
                        * (0.03792606869061214 - 0.00039673687335892 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[9] as usize]
                        * (0.02437059376675688 + 0.00037221210539535 * applyconv_l);
                    input_sample_l += self.b_l[self.c[10] as usize]
                        * (0.03416764311979521 - 0.00040314850796953 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[11] as usize]
                        * (0.01761669868102127 + 0.00035989484330131 * applyconv_l);
                    input_sample_l += self.b_l[self.c[12] as usize]
                        * (0.02538237753523052 - 0.00040149119125394 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[13] as usize]
                        * (0.00770737340728377 + 0.00035462118723555 * applyconv_l);
                    input_sample_l += self.b_l[self.c[14] as usize]
                        * (0.01580706228482803 - 0.00037563141307594 * applyconv_l);
                    input_sample_l += self.b_l[self.c[15] as usize]
                        * (0.00055119240005586 - 0.00035409299268971 * applyconv_l);
                    input_sample_l += self.b_l[self.c[16] as usize]
                        * (0.00818552143438768 - 0.0003650766104218 * applyconv_l);
                    input_sample_l += self.b_l[self.c[17] as usize]
                        * (0.00661842703548304 - 0.00034550528559056 * applyconv_l);
                    input_sample_l += self.b_l[self.c[18] as usize]
                        * (0.00362447476272098 - 0.0003555301276124 * applyconv_l);
                    input_sample_l += self.b_l[self.c[19] as usize]
                        * (0.00957098027225745 - 0.00034091691045338 * applyconv_l);
                    input_sample_l += self.b_l[self.c[20] as usize]
                        * (0.0019362177401666 - 0.00034554529131668 * applyconv_l);
                    input_sample_l += self.b_l[self.c[21] as usize]
                        * (0.01005433027357935 - 0.00033878223153845 * applyconv_l);
                    input_sample_l += self.b_l[self.c[22] as usize]
                        * (0.00221712428802004 - 0.00033481410137711 * applyconv_l);
                    input_sample_l += self.b_l[self.c[23] as usize]
                        * (0.00911255639207995 - 0.00033263425232666 * applyconv_l);
                    input_sample_l += self.b_l[self.c[24] as usize]
                        * (0.00339667169034909 - 0.0003263442803843 * applyconv_l);
                    input_sample_l += self.b_l[self.c[25] as usize]
                        * (0.00774096948249924 - 0.00032599868802996 * applyconv_l);
                    input_sample_l += self.b_l[self.c[26] as usize]
                        * (0.00463907626773794 - 0.00032131993173361 * applyconv_l);
                    input_sample_l += self.b_l[self.c[27] as usize]
                        * (0.00658222997260378 - 0.00032014977430211 * applyconv_l);
                    input_sample_l += self.b_l[self.c[28] as usize]
                        * (0.00550347079924993 - 0.00031557153256653 * applyconv_l);
                    input_sample_l += self.b_l[self.c[29] as usize]
                        * (0.00588754981375325 - 0.00032041307242303 * applyconv_l);
                    input_sample_l += self.b_l[self.c[30] as usize]
                        * (0.00590293898419892 - 0.00030457857428714 * applyconv_l);
                    input_sample_l += self.b_l[self.c[31] as usize]
                        * (0.005589520104418 - 0.00030448053548086 * applyconv_l);
                    input_sample_l += self.b_l[self.c[32] as usize]
                        * (0.00598183557634295 - 0.00030715064323181 * applyconv_l);
                    input_sample_l += self.b_l[self.c[33] as usize]
                        * (0.00555223929714115 - 0.00030319367948553 * applyconv_l);
                }
                4 => {
                    input_sample_l -= self.b_l[self.c[1] as usize]
                        * (0.258679353586565 - 0.00045755657070112 * applyconv_l);
                    input_sample_l += self.b_l[self.c[2] as usize]
                        * (0.11509367290253694 - 0.00017494270657228 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[3] as usize]
                        * (0.06709853575891785 - 0.00058913102597723 * applyconv_l);
                    input_sample_l += self.b_l[self.c[4] as usize]
                        * (0.01871006356851681 - 3.387358004645e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[5] as usize]
                        * (0.00794797957360465 - 0.00044224784691203 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[6] as usize]
                        * (0.0195692181739422 - 6.718936750076e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[7] as usize]
                        * (0.01682120257195205 + 0.0003285744629223 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[8] as usize]
                        * (0.03401069039824205 - 0.00013634182872897 * applyconv_l);
                    input_sample_l += self.b_l[self.c[9] as usize]
                        * (0.02369950268232634 + 0.00023112685751657 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[10] as usize]
                        * (0.03477071178117132 - 0.000180297922316 * applyconv_l);
                    input_sample_l += self.b_l[self.c[11] as usize]
                        * (0.02024369717958201 + 0.00017337813374202 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[12] as usize]
                        * (0.02819087729102172 - 0.0002143853866542 * applyconv_l);
                    input_sample_l += self.b_l[self.c[13] as usize]
                        * (0.01147946743141303 + 0.00014424066034649 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[14] as usize]
                        * (0.01894777011468867 - 0.00021549146262408 * applyconv_l);
                    input_sample_l += self.b_l[self.c[15] as usize]
                        * (0.00301370330346873 + 0.00013527460148394 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[16] as usize]
                        * (0.01067147835815486 - 0.00020960689910868 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[17] as usize]
                        * (0.00402715397506384 - 0.0001442158271247 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[18] as usize]
                        * (0.00502221703392005 - 0.00019805767015024 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[19] as usize]
                        * (0.00808788533308497 - 0.00016095444141931 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[20] as usize]
                        * (0.00232696588842683 - 0.00018384470981829 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[21] as usize]
                        * (0.00943950821324531 - 0.00017098987347593 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[22] as usize]
                        * (0.00193709517200834 - 0.00018151995939591 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[23] as usize]
                        * (0.00899713952612659 - 0.00017385835059948 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[24] as usize]
                        * (0.00280584331659089 - 0.0001774216416247 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[25] as usize]
                        * (0.0078038100195497 - 0.00018002500755708 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[26] as usize]
                        * (0.00400370310490333 - 0.00017471691087957 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[27] as usize]
                        * (0.00661527728186928 - 0.00018137323370347 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[28] as usize]
                        * (0.00496545526864518 - 0.00017681872601767 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[29] as usize]
                        * (0.00580728820997532 - 0.0001818622038979 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[30] as usize]
                        * (0.00549309984725666 - 0.00017722985399075 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[31] as usize]
                        * (0.00542194777529239 - 0.00018486900185338 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[32] as usize]
                        * (0.00565992080998939 - 0.00018005824393118 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[33] as usize]
                        * (0.00532121562846656 - 0.00018643189636216 * applyconv_l);
                }
                5 => {
                    input_sample_l += self.b_l[self.c[1] as usize]
                        * (0.5918844027455189 - 8.361469668405e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[2] as usize]
                        * (0.24439750948076133 + 2.651678396848e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[3] as usize]
                        * (0.1410987610320562 - 8.40487181372e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[4] as usize]
                        * (0.10053507128157971 + 1.768100964598e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[5] as usize]
                        * (0.05859287880626238 - 3.61398065989e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[6] as usize]
                        * (0.0433740688982366 + 7.35941182117e-06 * applyconv_l);
                    input_sample_l += self.b_l[self.c[7] as usize]
                        * (0.01589900680531097 + 2.07347387987e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[8] as usize]
                        * (0.01087234854973281 + 7.32123412029e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[9] as usize]
                        * (0.00845782429679176 - 1.33058605071e-06 * applyconv_l);
                    input_sample_l += self.b_l[self.c[10] as usize]
                        * (0.00662278586618295 - 4.24594730611e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[11] as usize]
                        * (0.02000592193760155 + 6.32896879068e-06 * applyconv_l);
                    input_sample_l += self.b_l[self.c[12] as usize]
                        * (0.01321157777167565 - 1.42117159257e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[13] as usize]
                        * (0.02249955362988238 + 1.63937127317e-06 * applyconv_l);
                    input_sample_l += self.b_l[self.c[14] as usize]
                        * (0.01196492077581504 - 5.35385220676e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[15] as usize]
                        * (0.01905917427000097 + 1.2167288203e-06 * applyconv_l);
                    input_sample_l += self.b_l[self.c[16] as usize]
                        * (0.00761909482108073 - 3.26242895115e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[17] as usize]
                        * (0.01362744780256239 + 3.59274216003e-06 * applyconv_l);
                    input_sample_l += self.b_l[self.c[18] as usize]
                        * (0.00200183122683721 - 8.9207452791e-07 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[19] as usize]
                        * (0.00833042637239315 + 9.46767677294e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[20] as usize]
                        * (0.00258481175207224 - 8.7429351464e-07 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[21] as usize]
                        * (0.00459744479712244 - 4.9519758701e-07 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[22] as usize]
                        * (0.0053427703099382 + 3.97547847155e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[23] as usize]
                        * (0.00272332919605675 + 4.0077229097e-07 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[24] as usize]
                        * (0.00637243782359372 - 1.39419072176e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[25] as usize]
                        * (0.00233001590327504 + 4.20129915747e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[26] as usize]
                        * (0.00623296727793041 + 1.9010664856e-07 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[27] as usize]
                        * (0.00276177096376805 + 5.80301901385e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[28] as usize]
                        * (0.00559184754866264 + 8.0597287792e-07 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[29] as usize]
                        * (0.00343180144395919 - 2.43701142085e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[30] as usize]
                        * (0.00493325428861701 + 3.009857409e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[31] as usize]
                        * (0.00396140827680823 - 5.1459681789e-07 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[32] as usize]
                        * (0.00448497879902493 + 7.44412841743e-06 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[33] as usize]
                        * (0.00425146888772076 - 8.2346016542e-07 * applyconv_l);
                }
                6 => {
                    input_sample_l += self.b_l[self.c[1] as usize]
                        * (0.09299870608542582 - 9.582362368873e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[2] as usize]
                        * (0.1194784771074101 - 4.50089160277e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[3] as usize]
                        * (0.09071606264761795 + 5.639498984741e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[4] as usize]
                        * (0.0856198277083698 - 4.964855606916e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[5] as usize]
                        * (0.06440549220820363 + 2.428052139507e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[6] as usize]
                        * (0.05987991812840746 + 1.0186708229e-06 * applyconv_l);
                    input_sample_l += self.b_l[self.c[7] as usize]
                        * (0.03980233135839382 + 3.312430049041e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[8] as usize]
                        * (0.03648402630896925 - 2.116186381142e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[9] as usize]
                        * (0.01826860869525248 + 3.115110025396e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[10] as usize]
                        * (0.01723968622495364 - 2.450634121718e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[11] as usize]
                        * (0.00187588812316724 + 2.838206198968e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[12] as usize]
                        * (0.00381796423957237 - 3.155815499462e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[13] as usize]
                        * (0.00852092214496733 - 1.702651162392e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[14] as usize]
                        * (0.00315560292270588 + 2.547861676047e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[15] as usize]
                        * (0.01258630914496868 - 4.555319243213e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[16] as usize]
                        * (0.00536435648963575 + 1.812393657101e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[17] as usize]
                        * (0.01272975658159178 - 4.103775306121e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[18] as usize]
                        * (0.00403818975172755 + 3.764615492871e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[19] as usize]
                        * (0.01042617366897483 - 3.605210426041e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[20] as usize]
                        * (0.00126599583390057 + 4.305458668852e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[21] as usize]
                        * (0.00747876207688339 - 3.731207018977e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[22] as usize]
                        * (0.00149873689175324 - 5.086601800791e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[23] as usize]
                        * (0.00503221309488033 - 3.636086782783e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[24] as usize]
                        * (0.00342998224655821 - 4.103091180506e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[25] as usize]
                        * (0.00355585977903117 - 3.6989821454e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[26] as usize]
                        * (0.00437201792934817 - 2.720235666939e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[27] as usize]
                        * (0.00299217874451556 - 4.446954727956e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[28] as usize]
                        * (0.00457924652487249 - 3.85906577886e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[29] as usize]
                        * (0.00298182934892027 - 2.064710931733e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[30] as usize]
                        * (0.00438838441540584 - 5.223008424866e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[31] as usize]
                        * (0.00323984218794705 - 3.397987535887e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[32] as usize]
                        * (0.00407693981307314 - 3.935772436894e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[33] as usize]
                        * (0.00350435348467321 - 5.525463935338e-05 * applyconv_l);
                }
                7 => {
                    input_sample_l -= self.b_l[self.c[1] as usize]
                        * (0.23505923670562212 - 0.00028312859289245 * applyconv_l);
                    input_sample_l += self.b_l[self.c[2] as usize]
                        * (0.08188436704577637 - 8.817721351341e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[3] as usize]
                        * (0.05075798481700617 - 0.00018817166632483 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[4] as usize]
                        * (0.00455811821873093 + 1.922902995296e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[5] as usize]
                        * (0.0002761052143366 - 0.00013252525469291 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[6] as usize]
                        * (0.03529246280346626 - 2.772989223299e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[7] as usize]
                        * (0.01784111585586136 + 0.00010230276997291 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[8] as usize]
                        * (0.04394950700298298 - 5.910607126944e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[9] as usize]
                        * (0.01990770780547606 + 7.640328340556e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[10] as usize]
                        * (0.04073629569741782 - 7.71232711709e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[11] as usize]
                        * (0.01349648572795252 + 5.959130575917e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[12] as usize]
                        * (0.03191590248003717 - 8.418000575151e-05 * applyconv_l);
                    input_sample_l += self.b_l[self.c[13] as usize]
                        * (0.00348795527924766 + 5.489156318238e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[14] as usize]
                        * (0.02198496281481767 - 8.471601187581e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[15] as usize]
                        * (0.00504771152505089 - 5.525060587917e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[16] as usize]
                        * (0.01391075698598491 - 7.929630732607e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[17] as usize]
                        * (0.01142762504081717 - 5.967036737742e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[18] as usize]
                        * (0.00893541815021255 - 7.535697758141e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[19] as usize]
                        * (0.01459704973464936 - 5.969199602841e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[20] as usize]
                        * (0.00694755135226282 - 6.930127097865e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[21] as usize]
                        * (0.01516695630808575 - 6.365800069826e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[22] as usize]
                        * (0.00705917318113651 - 6.497209096539e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[23] as usize]
                        * (0.01420501209177591 - 6.555654576113e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[24] as usize]
                        * (0.00815905656808701 - 6.105622534761e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[25] as usize]
                        * (0.01274326525552961 - 6.542652857017e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[26] as usize]
                        * (0.00937146927845488 - 6.051267868722e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[27] as usize]
                        * (0.01146573981165209 - 6.381511607749e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[28] as usize]
                        * (0.01021294359409007 - 5.930397856398e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[29] as usize]
                        * (0.01065217095323532 - 6.371505438319e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[30] as usize]
                        * (0.01058751196699751 - 6.042857480233e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[31] as usize]
                        * (0.01026557827762401 - 6.007776163871e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[32] as usize]
                        * (0.01060929183604604 - 6.114703012726e-05 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[33] as usize]
                        * (0.01014533525058528 - 5.963567932887e-05 * applyconv_l);
                }
                8 => {
                    input_sample_l -= self.b_l[self.c[1] as usize]
                        * (0.2064160269316795 - 0.00078952185394898 * applyconv_l);
                    input_sample_l += self.b_l[self.c[2] as usize]
                        * (0.07601816702459827 + 0.00022786334179951 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[3] as usize]
                        * (0.03929765560019285 - 0.00054517993246352 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[4] as usize]
                        * (0.00298333157711103 - 0.00033083756545638 * applyconv_l);
                    input_sample_l += self.b_l[self.c[5] as usize]
                        * (0.0072400628230461 + 0.00045483683460812 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[6] as usize]
                        * (0.03073108963506036 - 0.00038190060537423 * applyconv_l);
                    input_sample_l += self.b_l[self.c[7] as usize]
                        * (0.02332434692533051 + 0.00040347288688932 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[8] as usize]
                        * (0.03792606869061214 - 0.00039673687335892 * applyconv_l);
                    input_sample_l += self.b_l[self.c[9] as usize]
                        * (0.02437059376675688 + 0.00037221210539535 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[10] as usize]
                        * (0.03416764311979521 - 0.00040314850796953 * applyconv_l);
                    input_sample_l += self.b_l[self.c[11] as usize]
                        * (0.01761669868102127 + 0.00035989484330131 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[12] as usize]
                        * (0.02538237753523052 - 0.00040149119125394 * applyconv_l);
                    input_sample_l += self.b_l[self.c[13] as usize]
                        * (0.00770737340728377 + 0.00035462118723555 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[14] as usize]
                        * (0.01580706228482803 - 0.00037563141307594 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[15] as usize]
                        * (0.00055119240005586 - 0.00035409299268971 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[16] as usize]
                        * (0.00818552143438768 - 0.0003650766104218 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[17] as usize]
                        * (0.00661842703548304 - 0.00034550528559056 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[18] as usize]
                        * (0.00362447476272098 - 0.0003555301276124 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[19] as usize]
                        * (0.00957098027225745 - 0.00034091691045338 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[20] as usize]
                        * (0.0019362177401666 - 0.00034554529131668 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[21] as usize]
                        * (0.01005433027357935 - 0.00033878223153845 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[22] as usize]
                        * (0.00221712428802004 - 0.00033481410137711 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[23] as usize]
                        * (0.00911255639207995 - 0.00033263425232666 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[24] as usize]
                        * (0.00339667169034909 - 0.0003263442803843 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[25] as usize]
                        * (0.00774096948249924 - 0.00032599868802996 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[26] as usize]
                        * (0.00463907626773794 - 0.00032131993173361 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[27] as usize]
                        * (0.00658222997260378 - 0.00032014977430211 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[28] as usize]
                        * (0.00550347079924993 - 0.00031557153256653 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[29] as usize]
                        * (0.00588754981375325 - 0.00032041307242303 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[30] as usize]
                        * (0.00590293898419892 - 0.00030457857428714 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[31] as usize]
                        * (0.005589520104418 - 0.00030448053548086 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[32] as usize]
                        * (0.00598183557634295 - 0.00030715064323181 * applyconv_l);
                    input_sample_l -= self.b_l[self.c[33] as usize]
                        * (0.00555223929714115 - 0.00030319367948553 * applyconv_l);
                }
                _ => {}
            }
            match console {
                1 => {
                    input_sample_r += self.b_r[self.c[1] as usize]
                        * (0.6128328894220132 + 0.00024011410669522 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[2] as usize]
                        * (0.24036380659761222 - 0.00020789518206241 * applyconv_r);
                    input_sample_r += self.b_r[self.c[3] as usize]
                        * (0.09104669761717916 + 0.00012829642741548 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[4] as usize]
                        * (0.02378290768554025 - 0.0001767364647044 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[5] as usize]
                        * (0.02832818490275965 - 0.00013536187747384 * applyconv_r);
                    input_sample_r += self.b_r[self.c[6] as usize]
                        * (0.03268797679215937 + 0.00015035126653359 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[7] as usize]
                        * (0.04024464202655586 - 0.00015034923056735 * applyconv_r);
                    input_sample_r += self.b_r[self.c[8] as usize]
                        * (0.01864890074318696 + 0.00014513281680642 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[9] as usize]
                        * (0.01632731954100322 - 0.00015509089075614 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[10] as usize]
                        * (0.00318907090555589 - 0.0001478481207655 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[11] as usize]
                        * (0.00208573465221869 - 0.00015350520779465 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[12] as usize]
                        * (0.00907033901519614 - 0.0001544296415725 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[13] as usize]
                        * (0.00199458794148013 - 0.00015595640046297 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[14] as usize]
                        * (0.00705979153201755 - 0.00015730069418051 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[15] as usize]
                        * (0.00429488975412722 - 0.00015743697943505 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[16] as usize]
                        * (0.00497724878704936 - 0.00016014760011861 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[17] as usize]
                        * (0.00506059305562353 - 0.00016194824072466 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[18] as usize]
                        * (0.00483432223285621 - 0.00016329050124225 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[19] as usize]
                        * (0.00495100420886005 - 0.00016297509798749 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[20] as usize]
                        * (0.00489319520555115 - 0.00016472839684661 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[21] as usize]
                        * (0.00489177657970308 - 0.0001679187586663 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[22] as usize]
                        * (0.00487900894707044 - 0.00016755993898534 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[23] as usize]
                        * (0.00486234009335561 - 0.00016968157345446 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[24] as usize]
                        * (0.00485737490288736 - 0.00017180713324431 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[25] as usize]
                        * (0.00484106070563455 - 0.00017251073661092 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[26] as usize]
                        * (0.0048321942940841 - 0.00017321683790891 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[27] as usize]
                        * (0.0048201359743755 - 0.00017392186866488 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[28] as usize]
                        * (0.00480949628051497 - 0.00017569098775602 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[29] as usize]
                        * (0.00479992055604049 - 0.00017746046369449 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[30] as usize]
                        * (0.00478750757986987 - 0.00017745630047554 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[31] as usize]
                        * (0.0047782865118574 - 0.00017958043287604 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[32] as usize]
                        * (0.00476906544384494 - 0.00018170456527653 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[33] as usize]
                        * (0.00475700712413634 - 0.00018099144598088 * applyconv_r);
                }
                2 => {
                    input_sample_r += self.b_r[self.c[1] as usize]
                        * (0.6788791618527406 + 0.00068787552301086 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[2] as usize]
                        * (0.25671050678827934 + 0.0001769174945449 * applyconv_r);
                    input_sample_r += self.b_r[self.c[3] as usize]
                        * (0.1513583989661528 + 7.481480365043e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[4] as usize]
                        * (0.11813512969090802 + 5.191138121359e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[5] as usize]
                        * (0.08329104347166429 + 1.871054659794e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[6] as usize]
                        * (0.07663817456103936 + 2.751359071705e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[7] as usize]
                        * (0.05477586152148759 + 7.44843212679e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[8] as usize]
                        * (0.05547314737187786 + 1.025289931145e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[9] as usize]
                        * (0.03822948356540711 - 2.49791561457e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[10] as usize]
                        * (0.04199383340841713 - 6.7328840674e-07 * applyconv_r);
                    input_sample_r += self.b_r[self.c[11] as usize]
                        * (0.02695796542339694 - 7.96704606548e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[12] as usize]
                        * (0.03228715059431878 - 5.79711816722e-06 * applyconv_r);
                    input_sample_r += self.b_r[self.c[13] as usize]
                        * (0.01846929689819187 - 9.8401780495e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[14] as usize]
                        * (0.02528050435045951 - 7.01189792484e-06 * applyconv_r);
                    input_sample_r += self.b_r[self.c[15] as usize]
                        * (0.01207844846859765 - 1.522630289356e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[16] as usize]
                        * (0.01894464378378515 - 1.20545637208e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[17] as usize]
                        * (0.00667804407593324 - 1.343604283817e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[18] as usize]
                        * (0.0140841804547313 - 1.246443581504e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[19] as usize]
                        * (0.00228696509481569 - 1.506764046927e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[20] as usize]
                        * (0.01006277891348454 - 9.70723079112e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[21] as usize]
                        * (0.00132368373546377 + 1.188847238761e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[22] as usize]
                        * (0.00676615715578373 - 1.209129844861e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[23] as usize]
                        * (0.00426288438418556 + 1.286836943559e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[24] as usize]
                        * (0.00408897698639688 - 1.102542567911e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[25] as usize]
                        * (0.00662040619382751 + 1.206328529063e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[26] as usize]
                        * (0.00196101294183599 - 9.50703614981e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[27] as usize]
                        * (0.00845620581010342 + 1.279970295678e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[28] as usize]
                        * (0.00032595215043616 - 9.20518241371e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[29] as usize]
                        * (0.00982957737435458 + 1.177745362317e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[30] as usize]
                        * (0.00086920573760513 + 9.13758382404e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[31] as usize]
                        * (0.01079020871452061 + 9.00750153697e-06 * applyconv_r);
                    input_sample_r += self.b_r[self.c[32] as usize]
                        * (0.0016761360633446 + 7.32769151038e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[33] as usize]
                        * (0.01138050011044332 + 9.46908207442e-06 * applyconv_r);
                }
                3 => {
                    input_sample_r += self.b_r[self.c[1] as usize]
                        * (0.2064160269316795 - 0.00078952185394898 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[2] as usize]
                        * (0.07601816702459827 + 0.00022786334179951 * applyconv_r);
                    input_sample_r += self.b_r[self.c[3] as usize]
                        * (0.03929765560019285 - 0.00054517993246352 * applyconv_r);
                    input_sample_r += self.b_r[self.c[4] as usize]
                        * (0.00298333157711103 - 0.00033083756545638 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[5] as usize]
                        * (0.0072400628230461 + 0.00045483683460812 * applyconv_r);
                    input_sample_r += self.b_r[self.c[6] as usize]
                        * (0.03073108963506036 - 0.00038190060537423 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[7] as usize]
                        * (0.02332434692533051 + 0.00040347288688932 * applyconv_r);
                    input_sample_r += self.b_r[self.c[8] as usize]
                        * (0.03792606869061214 - 0.00039673687335892 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[9] as usize]
                        * (0.02437059376675688 + 0.00037221210539535 * applyconv_r);
                    input_sample_r += self.b_r[self.c[10] as usize]
                        * (0.03416764311979521 - 0.00040314850796953 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[11] as usize]
                        * (0.01761669868102127 + 0.00035989484330131 * applyconv_r);
                    input_sample_r += self.b_r[self.c[12] as usize]
                        * (0.02538237753523052 - 0.00040149119125394 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[13] as usize]
                        * (0.00770737340728377 + 0.00035462118723555 * applyconv_r);
                    input_sample_r += self.b_r[self.c[14] as usize]
                        * (0.01580706228482803 - 0.00037563141307594 * applyconv_r);
                    input_sample_r += self.b_r[self.c[15] as usize]
                        * (0.00055119240005586 - 0.00035409299268971 * applyconv_r);
                    input_sample_r += self.b_r[self.c[16] as usize]
                        * (0.00818552143438768 - 0.0003650766104218 * applyconv_r);
                    input_sample_r += self.b_r[self.c[17] as usize]
                        * (0.00661842703548304 - 0.00034550528559056 * applyconv_r);
                    input_sample_r += self.b_r[self.c[18] as usize]
                        * (0.00362447476272098 - 0.0003555301276124 * applyconv_r);
                    input_sample_r += self.b_r[self.c[19] as usize]
                        * (0.00957098027225745 - 0.00034091691045338 * applyconv_r);
                    input_sample_r += self.b_r[self.c[20] as usize]
                        * (0.0019362177401666 - 0.00034554529131668 * applyconv_r);
                    input_sample_r += self.b_r[self.c[21] as usize]
                        * (0.01005433027357935 - 0.00033878223153845 * applyconv_r);
                    input_sample_r += self.b_r[self.c[22] as usize]
                        * (0.00221712428802004 - 0.00033481410137711 * applyconv_r);
                    input_sample_r += self.b_r[self.c[23] as usize]
                        * (0.00911255639207995 - 0.00033263425232666 * applyconv_r);
                    input_sample_r += self.b_r[self.c[24] as usize]
                        * (0.00339667169034909 - 0.0003263442803843 * applyconv_r);
                    input_sample_r += self.b_r[self.c[25] as usize]
                        * (0.00774096948249924 - 0.00032599868802996 * applyconv_r);
                    input_sample_r += self.b_r[self.c[26] as usize]
                        * (0.00463907626773794 - 0.00032131993173361 * applyconv_r);
                    input_sample_r += self.b_r[self.c[27] as usize]
                        * (0.00658222997260378 - 0.00032014977430211 * applyconv_r);
                    input_sample_r += self.b_r[self.c[28] as usize]
                        * (0.00550347079924993 - 0.00031557153256653 * applyconv_r);
                    input_sample_r += self.b_r[self.c[29] as usize]
                        * (0.00588754981375325 - 0.00032041307242303 * applyconv_r);
                    input_sample_r += self.b_r[self.c[30] as usize]
                        * (0.00590293898419892 - 0.00030457857428714 * applyconv_r);
                    input_sample_r += self.b_r[self.c[31] as usize]
                        * (0.005589520104418 - 0.00030448053548086 * applyconv_r);
                    input_sample_r += self.b_r[self.c[32] as usize]
                        * (0.00598183557634295 - 0.00030715064323181 * applyconv_r);
                    input_sample_r += self.b_r[self.c[33] as usize]
                        * (0.00555223929714115 - 0.00030319367948553 * applyconv_r);
                }
                4 => {
                    input_sample_r -= self.b_r[self.c[1] as usize]
                        * (0.258679353586565 - 0.00045755657070112 * applyconv_r);
                    input_sample_r += self.b_r[self.c[2] as usize]
                        * (0.11509367290253694 - 0.00017494270657228 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[3] as usize]
                        * (0.06709853575891785 - 0.00058913102597723 * applyconv_r);
                    input_sample_r += self.b_r[self.c[4] as usize]
                        * (0.01871006356851681 - 3.387358004645e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[5] as usize]
                        * (0.00794797957360465 - 0.00044224784691203 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[6] as usize]
                        * (0.0195692181739422 - 6.718936750076e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[7] as usize]
                        * (0.01682120257195205 + 0.0003285744629223 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[8] as usize]
                        * (0.03401069039824205 - 0.00013634182872897 * applyconv_r);
                    input_sample_r += self.b_r[self.c[9] as usize]
                        * (0.02369950268232634 + 0.00023112685751657 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[10] as usize]
                        * (0.03477071178117132 - 0.000180297922316 * applyconv_r);
                    input_sample_r += self.b_r[self.c[11] as usize]
                        * (0.02024369717958201 + 0.00017337813374202 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[12] as usize]
                        * (0.02819087729102172 - 0.0002143853866542 * applyconv_r);
                    input_sample_r += self.b_r[self.c[13] as usize]
                        * (0.01147946743141303 + 0.00014424066034649 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[14] as usize]
                        * (0.01894777011468867 - 0.00021549146262408 * applyconv_r);
                    input_sample_r += self.b_r[self.c[15] as usize]
                        * (0.00301370330346873 + 0.00013527460148394 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[16] as usize]
                        * (0.01067147835815486 - 0.00020960689910868 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[17] as usize]
                        * (0.00402715397506384 - 0.0001442158271247 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[18] as usize]
                        * (0.00502221703392005 - 0.00019805767015024 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[19] as usize]
                        * (0.00808788533308497 - 0.00016095444141931 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[20] as usize]
                        * (0.00232696588842683 - 0.00018384470981829 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[21] as usize]
                        * (0.00943950821324531 - 0.00017098987347593 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[22] as usize]
                        * (0.00193709517200834 - 0.00018151995939591 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[23] as usize]
                        * (0.00899713952612659 - 0.00017385835059948 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[24] as usize]
                        * (0.00280584331659089 - 0.0001774216416247 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[25] as usize]
                        * (0.0078038100195497 - 0.00018002500755708 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[26] as usize]
                        * (0.00400370310490333 - 0.00017471691087957 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[27] as usize]
                        * (0.00661527728186928 - 0.00018137323370347 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[28] as usize]
                        * (0.00496545526864518 - 0.00017681872601767 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[29] as usize]
                        * (0.00580728820997532 - 0.0001818622038979 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[30] as usize]
                        * (0.00549309984725666 - 0.00017722985399075 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[31] as usize]
                        * (0.00542194777529239 - 0.00018486900185338 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[32] as usize]
                        * (0.00565992080998939 - 0.00018005824393118 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[33] as usize]
                        * (0.00532121562846656 - 0.00018643189636216 * applyconv_r);
                }
                5 => {
                    input_sample_r += self.b_r[self.c[1] as usize]
                        * (0.5918844027455189 - 8.361469668405e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[2] as usize]
                        * (0.24439750948076133 + 2.651678396848e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[3] as usize]
                        * (0.1410987610320562 - 8.40487181372e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[4] as usize]
                        * (0.10053507128157971 + 1.768100964598e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[5] as usize]
                        * (0.05859287880626238 - 3.61398065989e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[6] as usize]
                        * (0.0433740688982366 + 7.35941182117e-06 * applyconv_r);
                    input_sample_r += self.b_r[self.c[7] as usize]
                        * (0.01589900680531097 + 2.07347387987e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[8] as usize]
                        * (0.01087234854973281 + 7.32123412029e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[9] as usize]
                        * (0.00845782429679176 - 1.33058605071e-06 * applyconv_r);
                    input_sample_r += self.b_r[self.c[10] as usize]
                        * (0.00662278586618295 - 4.24594730611e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[11] as usize]
                        * (0.02000592193760155 + 6.32896879068e-06 * applyconv_r);
                    input_sample_r += self.b_r[self.c[12] as usize]
                        * (0.01321157777167565 - 1.42117159257e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[13] as usize]
                        * (0.02249955362988238 + 1.63937127317e-06 * applyconv_r);
                    input_sample_r += self.b_r[self.c[14] as usize]
                        * (0.01196492077581504 - 5.35385220676e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[15] as usize]
                        * (0.01905917427000097 + 1.2167288203e-06 * applyconv_r);
                    input_sample_r += self.b_r[self.c[16] as usize]
                        * (0.00761909482108073 - 3.26242895115e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[17] as usize]
                        * (0.01362744780256239 + 3.59274216003e-06 * applyconv_r);
                    input_sample_r += self.b_r[self.c[18] as usize]
                        * (0.00200183122683721 - 8.9207452791e-07 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[19] as usize]
                        * (0.00833042637239315 + 9.46767677294e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[20] as usize]
                        * (0.00258481175207224 - 8.7429351464e-07 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[21] as usize]
                        * (0.00459744479712244 - 4.9519758701e-07 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[22] as usize]
                        * (0.0053427703099382 + 3.97547847155e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[23] as usize]
                        * (0.00272332919605675 + 4.0077229097e-07 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[24] as usize]
                        * (0.00637243782359372 - 1.39419072176e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[25] as usize]
                        * (0.00233001590327504 + 4.20129915747e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[26] as usize]
                        * (0.00623296727793041 + 1.9010664856e-07 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[27] as usize]
                        * (0.00276177096376805 + 5.80301901385e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[28] as usize]
                        * (0.00559184754866264 + 8.0597287792e-07 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[29] as usize]
                        * (0.00343180144395919 - 2.43701142085e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[30] as usize]
                        * (0.00493325428861701 + 3.009857409e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[31] as usize]
                        * (0.00396140827680823 - 5.1459681789e-07 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[32] as usize]
                        * (0.00448497879902493 + 7.44412841743e-06 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[33] as usize]
                        * (0.00425146888772076 - 8.2346016542e-07 * applyconv_r);
                }
                6 => {
                    input_sample_r += self.b_r[self.c[1] as usize]
                        * (0.09299870608542582 - 9.582362368873e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[2] as usize]
                        * (0.1194784771074101 - 4.50089160277e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[3] as usize]
                        * (0.09071606264761795 + 5.639498984741e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[4] as usize]
                        * (0.0856198277083698 - 4.964855606916e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[5] as usize]
                        * (0.06440549220820363 + 2.428052139507e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[6] as usize]
                        * (0.05987991812840746 + 1.0186708229e-06 * applyconv_r);
                    input_sample_r += self.b_r[self.c[7] as usize]
                        * (0.03980233135839382 + 3.312430049041e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[8] as usize]
                        * (0.03648402630896925 - 2.116186381142e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[9] as usize]
                        * (0.01826860869525248 + 3.115110025396e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[10] as usize]
                        * (0.01723968622495364 - 2.450634121718e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[11] as usize]
                        * (0.00187588812316724 + 2.838206198968e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[12] as usize]
                        * (0.00381796423957237 - 3.155815499462e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[13] as usize]
                        * (0.00852092214496733 - 1.702651162392e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[14] as usize]
                        * (0.00315560292270588 + 2.547861676047e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[15] as usize]
                        * (0.01258630914496868 - 4.555319243213e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[16] as usize]
                        * (0.00536435648963575 + 1.812393657101e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[17] as usize]
                        * (0.01272975658159178 - 4.103775306121e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[18] as usize]
                        * (0.00403818975172755 + 3.764615492871e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[19] as usize]
                        * (0.01042617366897483 - 3.605210426041e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[20] as usize]
                        * (0.00126599583390057 + 4.305458668852e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[21] as usize]
                        * (0.00747876207688339 - 3.731207018977e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[22] as usize]
                        * (0.00149873689175324 - 5.086601800791e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[23] as usize]
                        * (0.00503221309488033 - 3.636086782783e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[24] as usize]
                        * (0.00342998224655821 - 4.103091180506e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[25] as usize]
                        * (0.00355585977903117 - 3.6989821454e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[26] as usize]
                        * (0.00437201792934817 - 2.720235666939e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[27] as usize]
                        * (0.00299217874451556 - 4.446954727956e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[28] as usize]
                        * (0.00457924652487249 - 3.85906577886e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[29] as usize]
                        * (0.00298182934892027 - 2.064710931733e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[30] as usize]
                        * (0.00438838441540584 - 5.223008424866e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[31] as usize]
                        * (0.00323984218794705 - 3.397987535887e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[32] as usize]
                        * (0.00407693981307314 - 3.935772436894e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[33] as usize]
                        * (0.00350435348467321 - 5.525463935338e-05 * applyconv_r);
                }
                7 => {
                    input_sample_r -= self.b_r[self.c[1] as usize]
                        * (0.23505923670562212 - 0.00028312859289245 * applyconv_r);
                    input_sample_r += self.b_r[self.c[2] as usize]
                        * (0.08188436704577637 - 8.817721351341e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[3] as usize]
                        * (0.05075798481700617 - 0.00018817166632483 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[4] as usize]
                        * (0.00455811821873093 + 1.922902995296e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[5] as usize]
                        * (0.0002761052143366 - 0.00013252525469291 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[6] as usize]
                        * (0.03529246280346626 - 2.772989223299e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[7] as usize]
                        * (0.01784111585586136 + 0.00010230276997291 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[8] as usize]
                        * (0.04394950700298298 - 5.910607126944e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[9] as usize]
                        * (0.01990770780547606 + 7.640328340556e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[10] as usize]
                        * (0.04073629569741782 - 7.71232711709e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[11] as usize]
                        * (0.01349648572795252 + 5.959130575917e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[12] as usize]
                        * (0.03191590248003717 - 8.418000575151e-05 * applyconv_r);
                    input_sample_r += self.b_r[self.c[13] as usize]
                        * (0.00348795527924766 + 5.489156318238e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[14] as usize]
                        * (0.02198496281481767 - 8.471601187581e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[15] as usize]
                        * (0.00504771152505089 - 5.525060587917e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[16] as usize]
                        * (0.01391075698598491 - 7.929630732607e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[17] as usize]
                        * (0.01142762504081717 - 5.967036737742e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[18] as usize]
                        * (0.00893541815021255 - 7.535697758141e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[19] as usize]
                        * (0.01459704973464936 - 5.969199602841e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[20] as usize]
                        * (0.00694755135226282 - 6.930127097865e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[21] as usize]
                        * (0.01516695630808575 - 6.365800069826e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[22] as usize]
                        * (0.00705917318113651 - 6.497209096539e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[23] as usize]
                        * (0.01420501209177591 - 6.555654576113e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[24] as usize]
                        * (0.00815905656808701 - 6.105622534761e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[25] as usize]
                        * (0.01274326525552961 - 6.542652857017e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[26] as usize]
                        * (0.00937146927845488 - 6.051267868722e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[27] as usize]
                        * (0.01146573981165209 - 6.381511607749e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[28] as usize]
                        * (0.01021294359409007 - 5.930397856398e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[29] as usize]
                        * (0.01065217095323532 - 6.371505438319e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[30] as usize]
                        * (0.01058751196699751 - 6.042857480233e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[31] as usize]
                        * (0.01026557827762401 - 6.007776163871e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[32] as usize]
                        * (0.01060929183604604 - 6.114703012726e-05 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[33] as usize]
                        * (0.01014533525058528 - 5.963567932887e-05 * applyconv_r);
                }
                8 => {
                    input_sample_r -= self.b_r[self.c[1] as usize]
                        * (0.2064160269316795 - 0.00078952185394898 * applyconv_r);
                    input_sample_r += self.b_r[self.c[2] as usize]
                        * (0.07601816702459827 + 0.00022786334179951 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[3] as usize]
                        * (0.03929765560019285 - 0.00054517993246352 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[4] as usize]
                        * (0.00298333157711103 - 0.00033083756545638 * applyconv_r);
                    input_sample_r += self.b_r[self.c[5] as usize]
                        * (0.0072400628230461 + 0.00045483683460812 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[6] as usize]
                        * (0.03073108963506036 - 0.00038190060537423 * applyconv_r);
                    input_sample_r += self.b_r[self.c[7] as usize]
                        * (0.02332434692533051 + 0.00040347288688932 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[8] as usize]
                        * (0.03792606869061214 - 0.00039673687335892 * applyconv_r);
                    input_sample_r += self.b_r[self.c[9] as usize]
                        * (0.02437059376675688 + 0.00037221210539535 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[10] as usize]
                        * (0.03416764311979521 - 0.00040314850796953 * applyconv_r);
                    input_sample_r += self.b_r[self.c[11] as usize]
                        * (0.01761669868102127 + 0.00035989484330131 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[12] as usize]
                        * (0.02538237753523052 - 0.00040149119125394 * applyconv_r);
                    input_sample_r += self.b_r[self.c[13] as usize]
                        * (0.00770737340728377 + 0.00035462118723555 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[14] as usize]
                        * (0.01580706228482803 - 0.00037563141307594 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[15] as usize]
                        * (0.00055119240005586 - 0.00035409299268971 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[16] as usize]
                        * (0.00818552143438768 - 0.0003650766104218 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[17] as usize]
                        * (0.00661842703548304 - 0.00034550528559056 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[18] as usize]
                        * (0.00362447476272098 - 0.0003555301276124 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[19] as usize]
                        * (0.00957098027225745 - 0.00034091691045338 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[20] as usize]
                        * (0.0019362177401666 - 0.00034554529131668 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[21] as usize]
                        * (0.01005433027357935 - 0.00033878223153845 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[22] as usize]
                        * (0.00221712428802004 - 0.00033481410137711 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[23] as usize]
                        * (0.00911255639207995 - 0.00033263425232666 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[24] as usize]
                        * (0.00339667169034909 - 0.0003263442803843 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[25] as usize]
                        * (0.00774096948249924 - 0.00032599868802996 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[26] as usize]
                        * (0.00463907626773794 - 0.00032131993173361 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[27] as usize]
                        * (0.00658222997260378 - 0.00032014977430211 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[28] as usize]
                        * (0.00550347079924993 - 0.00031557153256653 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[29] as usize]
                        * (0.00588754981375325 - 0.00032041307242303 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[30] as usize]
                        * (0.00590293898419892 - 0.00030457857428714 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[31] as usize]
                        * (0.005589520104418 - 0.00030448053548086 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[32] as usize]
                        * (0.00598183557634295 - 0.00030715064323181 * applyconv_r);
                    input_sample_r -= self.b_r[self.c[33] as usize]
                        * (0.00555223929714115 - 0.00030319367948553 * applyconv_r);
                }
                _ => {}
            }
            bridgerectifier = f64::abs(input_sample_l);
            bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l -= bridgerectifier;
            } else {
                input_sample_l += bridgerectifier;
            }
            bridgerectifier = f64::abs(input_sample_r);
            bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r -= bridgerectifier;
            } else {
                input_sample_r += bridgerectifier;
            }
            if outgain != 1.0 {
                input_sample_l *= outgain;
                input_sample_r *= outgain;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}

//! BrightAmbience · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BrightAmbience",
    "rsbrab",
    &[
        Parameter::new("Dry/Wet", 0.0),
        Parameter::new("Sustain", 0.0),
        Parameter::new("Decay", 0.0),
    ],
);

#[derive(Debug)]
struct State {
    p_l: Box<[i32]>,
    p_r: Box<[i32]>,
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
        Self {
            p_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_l), 0, 25361),
            p_r: crate::buffer(old.map(|s| &mut s.p_r), 0, 25361),
            gcount: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_dry_wet, control_sustain, control_decay] = params;
        let wet = f64::from(control_dry_wet);
        let cpu: i32 = (control_sustain * 32.0f32) as i32;
        let decay: f64 = 1.0 + f64::powf(f64::from(control_decay), 2.0) / 2.0;
        let scale: f64 = 4.0;
        let mut count: i32;
        let mut temp: i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if self.gcount < 0 || self.gcount > 12680 {
                self.gcount = 12680;
            }
            count = self.gcount;
            self.p_l[i32::wrapping_add(count, 12680) as usize] = {
                self.p_l[count as usize] = (input_sample_l * 8388352.0) as i32;
                self.p_l[count as usize]
            };
            self.p_r[i32::wrapping_add(count, 12680) as usize] = {
                self.p_r[count as usize] = (input_sample_r * 8388352.0) as i32;
                self.p_r[count as usize]
            };
            temp = 0;
            {
                let selector = cpu;
                let mut active = false;
                active |= selector == 32;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12679) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12671) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12661) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12613) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12587) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12577) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12563) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12557) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12521) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12499) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12493) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12457) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12427) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12401) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12373) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12367) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12349) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12337) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12323) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12301) as usize]);
                }
                active |= selector == 31;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12281) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12247) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12239) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12203) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12197) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12191) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12163) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12143) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12127) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12109) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12083) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12077) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12059) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 12037) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11989) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11969) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11951) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11933) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11927) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11911) as usize]);
                }
                active |= selector == 30;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11897) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11873) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11843) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11819) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11791) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11773) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11731) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11723) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11701) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11687) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11659) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11623) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11611) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11587) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11573) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11549) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11537) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11527) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11513) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11503) as usize]);
                }
                active |= selector == 29;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11467) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11441) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11413) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11399) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11363) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11353) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11329) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11323) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11303) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11293) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11281) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11251) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11231) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11209) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11201) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11177) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11171) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11153) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11141) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11117) as usize]);
                }
                active |= selector == 28;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11099) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11071) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11047) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11033) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11021) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10993) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10973) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10943) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10933) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10919) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10897) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10879) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10867) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10841) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10783) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10763) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10751) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10733) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10721) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10687) as usize]);
                }
                active |= selector == 27;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10669) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10657) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10649) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10637) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10621) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10609) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10603) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10597) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10571) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10561) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10553) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10499) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10481) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10453) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10439) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10417) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10399) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10391) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10363) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10343) as usize]);
                }
                active |= selector == 26;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10321) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10301) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10261) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10253) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10231) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10211) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10189) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10159) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10139) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10099) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10093) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10079) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 10039) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9983) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9973) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9953) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9929) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9911) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9893) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9871) as usize]);
                }
                active |= selector == 25;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9851) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9817) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9773) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9763) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9721) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9703) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9697) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9673) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9641) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9631) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9619) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9607) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9581) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9559) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9547) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9521) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9493) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9487) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9469) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9449) as usize]);
                }
                active |= selector == 24;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9433) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9413) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9403) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9391) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9371) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9349) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9323) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9311) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9301) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9277) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9257) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9239) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9227) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9221) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9169) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9161) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9151) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9137) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9109) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9101) as usize]);
                }
                active |= selector == 23;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9089) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9071) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9043) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9019) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 9007) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8971) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8963) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8929) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8917) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8893) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8863) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8849) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8837) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8803) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8779) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8761) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8753) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8731) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8699) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8677) as usize]);
                }
                active |= selector == 22;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8669) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8657) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8647) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8623) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8599) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8581) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8569) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8563) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8539) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8521) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8507) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8497) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8473) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8437) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8411) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8387) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8371) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8363) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8339) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8303) as usize]);
                }
                active |= selector == 21;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8287) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8273) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8233) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8221) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8209) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8201) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8173) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8161) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8143) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8117) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8107) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8083) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8069) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8059) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8023) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 8009) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7991) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7943) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7927) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7909) as usize]);
                }
                active |= selector == 20;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7879) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7871) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7841) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7831) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7813) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7799) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7783) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7747) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7733) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7709) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7673) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7661) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7633) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7627) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7607) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7597) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7561) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7543) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7529) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7513) as usize]);
                }
                active |= selector == 19;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7481) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7447) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7429) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7409) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7397) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7369) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7363) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7319) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7291) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7277) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7267) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7249) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7243) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7237) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7187) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7171) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7151) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7117) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7099) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7087) as usize]);
                }
                active |= selector == 18;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7069) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7061) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 7039) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6997) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6983) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6971) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6953) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6941) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6919) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6913) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6907) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6859) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6847) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6829) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6823) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6809) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6787) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6763) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6749) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6731) as usize]);
                }
                active |= selector == 17;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6707) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6677) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6653) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6641) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6623) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6607) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6581) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6563) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6553) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6539) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6511) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6499) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6487) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6469) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6457) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6449) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6439) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6413) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6397) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6373) as usize]);
                }
                active |= selector == 16;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6353) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6329) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6317) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6301) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6281) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6263) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6253) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6233) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6197) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6163) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6137) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6127) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6109) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6077) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6067) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6049) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6031) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6011) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 6001) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5977) as usize]);
                }
                active |= selector == 15;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5959) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5947) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5933) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5921) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5911) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5897) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5879) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5849) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5833) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5813) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5807) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5773) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5743) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5737) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5729) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5717) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5699) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5669) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5641) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5627) as usize]);
                }
                active |= selector == 14;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5611) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5599) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5587) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5569) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5549) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5521) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5503) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5483) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5461) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5429) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5401) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5377) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5353) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5333) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5323) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5267) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5261) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5237) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5213) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5191) as usize]);
                }
                active |= selector == 13;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5179) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5147) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5113) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5101) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5087) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5081) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5059) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5053) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5021) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 5009) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4979) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4961) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4939) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4931) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4903) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4891) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4877) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4871) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4861) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4849) as usize]);
                }
                active |= selector == 12;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4813) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4799) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4777) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4757) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4733) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4703) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4679) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4657) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4643) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4631) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4601) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4591) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4577) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4547) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4517) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4507) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4489) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4471) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4439) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4421) as usize]);
                }
                active |= selector == 11;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4399) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4367) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4357) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4343) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4331) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4307) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4289) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4279) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4243) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4223) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4213) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4187) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4181) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4159) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4147) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4133) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4103) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4097) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4087) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4073) as usize]);
                }
                active |= selector == 10;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4033) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4009) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 4001) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3979) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3961) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3937) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3919) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3893) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3877) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3851) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3833) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3821) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3799) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3791) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3769) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3757) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3733) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3721) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3707) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3691) as usize]);
                }
                active |= selector == 9;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3677) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3667) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3653) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3631) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3613) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3593) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3581) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3559) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3553) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3523) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3503) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3469) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3457) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3443) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3431) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3419) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3391) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3377) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3341) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3329) as usize]);
                }
                active |= selector == 8;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3299) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3289) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3281) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3253) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3229) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3221) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3191) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3167) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3151) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3139) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3121) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3113) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3103) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3083) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3067) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3043) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3013) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 3007) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2993) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2981) as usize]);
                }
                active |= selector == 7;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2963) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2957) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2911) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2897) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2879) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2861) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2837) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2801) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2777) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2767) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2731) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2707) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2683) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2671) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2663) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2647) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2623) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2603) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2579) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2563) as usize]);
                }
                active |= selector == 6;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2533) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2509) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2497) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2479) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2459) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2441) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2431) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2419) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2377) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2353) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2341) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2329) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2299) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2293) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2267) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2251) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2239) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2227) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2183) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2167) as usize]);
                }
                active |= selector == 5;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2153) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2129) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2117) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2083) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2069) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2047) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2039) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2027) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 2011) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1969) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1951) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1919) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1909) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1891) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1871) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1847) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1837) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1819) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1807) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1787) as usize]);
                }
                active |= selector == 4;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1777) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1747) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1711) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1693) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1679) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1657) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1639) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1633) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1609) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1579) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1549) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1523) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1513) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1501) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1483) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1469) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1451) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1439) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1427) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1403) as usize]);
                }
                active |= selector == 3;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1373) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1357) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1343) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1331) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1319) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1291) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1279) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1271) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1249) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1241) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1217) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1187) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1147) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1121) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1109) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1087) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1067) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1051) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1037) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1019) as usize]);
                }
                active |= selector == 2;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 1009) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 991) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 971) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 961) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 947) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 923) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 913) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 899) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 869) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 857) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 829) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 811) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 803) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 793) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 767) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 727) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 713) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 691) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 671) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 653) as usize]);
                }
                active |= selector == 1;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 643) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 619) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 613) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 601) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 593) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 577) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 557) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 529) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 521) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 503) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 491) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 463) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 457) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 421) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 407) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 389) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 379) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 361) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 341) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 331) as usize]);
                }
                active |= selector == 0;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 313) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 289) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 271) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 239) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 223) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 209) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 191) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 181) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 151) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 143) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 121) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 109) as usize]);
                    temp = i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 73) as usize]);
                    temp = i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 47) as usize]);
                    temp = i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 41) as usize]);
                    temp = i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 19) as usize]);
                    temp = i32::wrapping_add(temp, self.p_l[i32::wrapping_add(count, 11) as usize]);
                }
            }
            input_sample_l =
                input_sample_l * (1.0 - wet) + f64::from(temp) / (8388352.0 * scale) * wet;
            temp = 0;
            {
                let selector = cpu;
                let mut active = false;
                active |= selector == 32;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12679) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12671) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12661) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12613) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12587) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12577) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12563) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12557) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12521) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12499) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12493) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12457) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12427) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12401) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12373) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12367) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12349) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12337) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12323) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12301) as usize]);
                }
                active |= selector == 31;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12281) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12247) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12239) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12203) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12197) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12191) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12163) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12143) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12127) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12109) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12083) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12077) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12059) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 12037) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11989) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11969) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11951) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11933) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11927) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11911) as usize]);
                }
                active |= selector == 30;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11897) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11873) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11843) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11819) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11791) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11773) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11731) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11723) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11701) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11687) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11659) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11623) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11611) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11587) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11573) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11549) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11537) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11527) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11513) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11503) as usize]);
                }
                active |= selector == 29;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11467) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11441) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11413) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11399) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11363) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11353) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11329) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11323) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11303) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11293) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11281) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11251) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11231) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11209) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11201) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11177) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11171) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11153) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11141) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11117) as usize]);
                }
                active |= selector == 28;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11099) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11071) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11047) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11033) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11021) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10993) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10973) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10943) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10933) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10919) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10897) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10879) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10867) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10841) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10783) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10763) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10751) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10733) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10721) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10687) as usize]);
                }
                active |= selector == 27;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10669) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10657) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10649) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10637) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10621) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10609) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10603) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10597) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10571) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10561) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10553) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10499) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10481) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10453) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10439) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10417) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10399) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10391) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10363) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10343) as usize]);
                }
                active |= selector == 26;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10321) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10301) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10261) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10253) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10231) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10211) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10189) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10159) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10139) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10099) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10093) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10079) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 10039) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9983) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9973) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9953) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9929) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9911) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9893) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9871) as usize]);
                }
                active |= selector == 25;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9851) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9817) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9773) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9763) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9721) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9703) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9697) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9673) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9641) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9631) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9619) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9607) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9581) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9559) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9547) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9521) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9493) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9487) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9469) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9449) as usize]);
                }
                active |= selector == 24;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9433) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9413) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9403) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9391) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9371) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9349) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9323) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9311) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9301) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9277) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9257) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9239) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9227) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9221) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9169) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9161) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9151) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9137) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9109) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9101) as usize]);
                }
                active |= selector == 23;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9089) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9071) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9043) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9019) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 9007) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8971) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8963) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8929) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8917) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8893) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8863) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8849) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8837) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8803) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8779) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8761) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8753) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8731) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8699) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8677) as usize]);
                }
                active |= selector == 22;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8669) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8657) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8647) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8623) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8599) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8581) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8569) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8563) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8539) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8521) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8507) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8497) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8473) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8437) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8411) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8387) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8371) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8363) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8339) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8303) as usize]);
                }
                active |= selector == 21;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8287) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8273) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8233) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8221) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8209) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8201) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8173) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8161) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8143) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8117) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8107) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8083) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8069) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8059) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8023) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 8009) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7991) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7943) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7927) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7909) as usize]);
                }
                active |= selector == 20;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7879) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7871) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7841) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7831) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7813) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7799) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7783) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7747) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7733) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7709) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7673) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7661) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7633) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7627) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7607) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7597) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7561) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7543) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7529) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7513) as usize]);
                }
                active |= selector == 19;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7481) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7447) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7429) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7409) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7397) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7369) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7363) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7319) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7291) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7277) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7267) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7249) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7243) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7237) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7187) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7171) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7151) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7117) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7099) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7087) as usize]);
                }
                active |= selector == 18;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7069) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7061) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 7039) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6997) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6983) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6971) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6953) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6941) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6919) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6913) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6907) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6859) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6847) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6829) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6823) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6809) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6787) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6763) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6749) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6731) as usize]);
                }
                active |= selector == 17;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6707) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6677) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6653) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6641) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6623) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6607) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6581) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6563) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6553) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6539) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6511) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6499) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6487) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6469) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6457) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6449) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6439) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6413) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6397) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6373) as usize]);
                }
                active |= selector == 16;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6353) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6329) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6317) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6301) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6281) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6263) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6253) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6233) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6197) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6163) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6137) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6127) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6109) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6077) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6067) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6049) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6031) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6011) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 6001) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5977) as usize]);
                }
                active |= selector == 15;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5959) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5947) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5933) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5921) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5911) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5897) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5879) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5849) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5833) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5813) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5807) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5773) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5743) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5737) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5729) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5717) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5699) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5669) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5641) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5627) as usize]);
                }
                active |= selector == 14;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5611) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5599) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5587) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5569) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5549) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5521) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5503) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5483) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5461) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5429) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5401) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5377) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5353) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5333) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5323) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5267) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5261) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5237) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5213) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5191) as usize]);
                }
                active |= selector == 13;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5179) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5147) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5113) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5101) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5087) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5081) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5059) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5053) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5021) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 5009) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4979) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4961) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4939) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4931) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4903) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4891) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4877) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4871) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4861) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4849) as usize]);
                }
                active |= selector == 12;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4813) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4799) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4777) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4757) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4733) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4703) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4679) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4657) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4643) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4631) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4601) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4591) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4577) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4547) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4517) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4507) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4489) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4471) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4439) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4421) as usize]);
                }
                active |= selector == 11;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4399) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4367) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4357) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4343) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4331) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4307) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4289) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4279) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4243) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4223) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4213) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4187) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4181) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4159) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4147) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4133) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4103) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4097) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4087) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4073) as usize]);
                }
                active |= selector == 10;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4033) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4009) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 4001) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3979) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3961) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3937) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3919) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3893) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3877) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3851) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3833) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3821) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3799) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3791) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3769) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3757) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3733) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3721) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3707) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3691) as usize]);
                }
                active |= selector == 9;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3677) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3667) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3653) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3631) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3613) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3593) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3581) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3559) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3553) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3523) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3503) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3469) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3457) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3443) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3431) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3419) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3391) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3377) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3341) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3329) as usize]);
                }
                active |= selector == 8;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3299) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3289) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3281) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3253) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3229) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3221) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3191) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3167) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3151) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3139) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3121) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3113) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3103) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3083) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3067) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3043) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3013) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 3007) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2993) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2981) as usize]);
                }
                active |= selector == 7;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2963) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2957) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2911) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2897) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2879) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2861) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2837) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2801) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2777) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2767) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2731) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2707) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2683) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2671) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2663) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2647) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2623) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2603) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2579) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2563) as usize]);
                }
                active |= selector == 6;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2533) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2509) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2497) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2479) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2459) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2441) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2431) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2419) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2377) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2353) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2341) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2329) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2299) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2293) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2267) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2251) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2239) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2227) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2183) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2167) as usize]);
                }
                active |= selector == 5;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2153) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2129) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2117) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2083) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2069) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2047) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2039) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2027) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 2011) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1969) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1951) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1919) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1909) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1891) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1871) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1847) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1837) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1819) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1807) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1787) as usize]);
                }
                active |= selector == 4;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1777) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1747) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1711) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1693) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1679) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1657) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1639) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1633) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1609) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1579) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1549) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1523) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1513) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1501) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1483) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1469) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1451) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1439) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1427) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1403) as usize]);
                }
                active |= selector == 3;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1373) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1357) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1343) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1331) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1319) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1291) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1279) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1271) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1249) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1241) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1217) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1187) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1147) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1121) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1109) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1087) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1067) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1051) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1037) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1019) as usize]);
                }
                active |= selector == 2;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 1009) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 991) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 971) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 961) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 947) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 923) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 913) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 899) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 869) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 857) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 829) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 811) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 803) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 793) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 767) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 727) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 713) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 691) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 671) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 653) as usize]);
                }
                active |= selector == 1;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 643) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 619) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 613) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 601) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 593) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 577) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 557) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 529) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 521) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 503) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 491) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 463) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 457) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 421) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 407) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 389) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 379) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 361) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 341) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 331) as usize]);
                }
                active |= selector == 0;
                if active {
                    temp = (f64::from(temp) / decay) as i32;
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 313) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 289) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 271) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 239) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 223) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 209) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 191) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 181) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 151) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 143) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 121) as usize]);
                    temp =
                        i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 109) as usize]);
                    temp = i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 73) as usize]);
                    temp = i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 47) as usize]);
                    temp = i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 41) as usize]);
                    temp = i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 19) as usize]);
                    temp = i32::wrapping_add(temp, self.p_r[i32::wrapping_add(count, 11) as usize]);
                }
            }
            input_sample_r =
                input_sample_r * (1.0 - wet) + f64::from(temp) / (8388352.0 * scale) * wet;
            self.gcount -= 1;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}

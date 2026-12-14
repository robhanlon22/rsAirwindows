//! FastDistance · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("FastDistance", "rsfdis", &[Parameter::new("Distnce", 0.0)]);

#[derive(Debug, Default)]
struct State {
    first_dry_l: f32,
    first_avg_l: f32,
    ls_a: f32,
    ls_b: f32,
    ls_c: f32,
    ls_d: f32,
    ls_e: f32,
    ls_f: f32,
    ls_g: f32,
    ls_h: f32,
    ls_i: f32,
    ls_j: f32,
    ls_k: f32,
    ls_l: f32,
    ls_m: f32,
    ls_n: f32,
    ls_o: f32,
    ls_p: f32,
    ls_q: f32,
    ls_r: f32,
    ls_s: f32,
    ls_t: f32,
    ls_u: f32,
    ls_v: f32,
    ls_w: f32,
    ls_x: f32,
    ls_y: f32,
    ls_z: f32,
    lsa: f32,
    lsb: f32,
    lsc: f32,
    lsd: f32,
    lse: f32,
    lsf: f32,
    lsg: f32,
    lsh: f32,
    lsi: f32,
    lsj: f32,
    lsk: f32,
    lsl: f32,
    lsm: f32,
    lsn: f32,
    lso: f32,
    lsp: f32,
    lsq: f32,
    lsr: f32,
    lss: f32,
    lst: f32,
    lsu: f32,
    lsv: f32,
    lsw: f32,
    lsx: f32,
    lsy: f32,
    lsz: f32,
    first_dry_r: f32,
    first_avg_r: f32,
    rs_a: f32,
    rs_b: f32,
    rs_c: f32,
    rs_d: f32,
    rs_e: f32,
    rs_f: f32,
    rs_g: f32,
    rs_h: f32,
    rs_i: f32,
    rs_j: f32,
    rs_k: f32,
    rs_l: f32,
    rs_m: f32,
    rs_n: f32,
    rs_o: f32,
    rs_p: f32,
    rs_q: f32,
    rs_r: f32,
    rs_s: f32,
    rs_t: f32,
    rs_u: f32,
    rs_v: f32,
    rs_w: f32,
    rs_x: f32,
    rs_y: f32,
    rs_z: f32,
    rsa: f32,
    rsb: f32,
    rsc: f32,
    rsd: f32,
    rse: f32,
    rsf: f32,
    rsg: f32,
    rsh: f32,
    rsi: f32,
    rsj: f32,
    rsk: f32,
    rsl: f32,
    rsm: f32,
    rsn: f32,
    rso: f32,
    rsp: f32,
    rsq: f32,
    rsr: f32,
    rss: f32,
    rst: f32,
    rsu: f32,
    rsv: f32,
    rsw: f32,
    rsx: f32,
    rsy: f32,
    rsz: f32,
    prev_distance: i32,
    point_cycle: f32,
    point_al: f32,
    point_bl: f32,
    point_ar: f32,
    point_br: f32,
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_distnce] = params;
        let overallscale = crate::math::scale(sample_rate);
        let point_derez: f32 = (f64::from(1.0f32) / overallscale) as f32;
        let mut distance: f32 =
            f64::powf(f64::from(control_distnce * 7.28_f32), f64::from(2.0f32)) as f32;
        let distance_steps: i32 = distance as i32;
        distance -= distance_steps as f32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.point_cycle += point_derez;
            if f64::from(self.point_cycle) > 0.9999999 {
                self.first_dry_l = input_sample_l as f32;
                input_sample_l += f64::from(self.first_avg_l);
                input_sample_l *= f64::from(0.5f32);
                self.first_avg_l = input_sample_l as f32;
                input_sample_l = f64::from(self.first_dry_l * (1.0f32 - distance))
                    + input_sample_l * f64::from(distance);
                if self.prev_distance < distance_steps {
                    {
                        let selector = self.prev_distance;
                        let mut active = false;
                        active |= selector == 0;
                        if active {
                            self.ls_a = input_sample_l as f32;
                        }
                        active |= selector == 1;
                        if active {
                            self.ls_b = input_sample_l as f32;
                        }
                        active |= selector == 2;
                        if active {
                            self.ls_c = input_sample_l as f32;
                        }
                        active |= selector == 3;
                        if active {
                            self.ls_d = input_sample_l as f32;
                        }
                        active |= selector == 4;
                        if active {
                            self.ls_e = input_sample_l as f32;
                        }
                        active |= selector == 5;
                        if active {
                            self.ls_f = input_sample_l as f32;
                        }
                        active |= selector == 6;
                        if active {
                            self.ls_g = input_sample_l as f32;
                        }
                        active |= selector == 7;
                        if active {
                            self.ls_h = input_sample_l as f32;
                        }
                        active |= selector == 8;
                        if active {
                            self.ls_i = input_sample_l as f32;
                        }
                        active |= selector == 9;
                        if active {
                            self.ls_j = input_sample_l as f32;
                        }
                        active |= selector == 10;
                        if active {
                            self.ls_k = input_sample_l as f32;
                        }
                        active |= selector == 11;
                        if active {
                            self.ls_l = input_sample_l as f32;
                        }
                        active |= selector == 12;
                        if active {
                            self.ls_m = input_sample_l as f32;
                        }
                        active |= selector == 13;
                        if active {
                            self.ls_n = input_sample_l as f32;
                        }
                        active |= selector == 14;
                        if active {
                            self.ls_o = input_sample_l as f32;
                        }
                        active |= selector == 15;
                        if active {
                            self.ls_p = input_sample_l as f32;
                        }
                        active |= selector == 16;
                        if active {
                            self.ls_q = input_sample_l as f32;
                        }
                        active |= selector == 17;
                        if active {
                            self.ls_r = input_sample_l as f32;
                        }
                        active |= selector == 18;
                        if active {
                            self.ls_s = input_sample_l as f32;
                        }
                        active |= selector == 19;
                        if active {
                            self.ls_t = input_sample_l as f32;
                        }
                        active |= selector == 20;
                        if active {
                            self.ls_u = input_sample_l as f32;
                        }
                        active |= selector == 21;
                        if active {
                            self.ls_v = input_sample_l as f32;
                        }
                        active |= selector == 22;
                        if active {
                            self.ls_w = input_sample_l as f32;
                        }
                        active |= selector == 23;
                        if active {
                            self.ls_x = input_sample_l as f32;
                        }
                        active |= selector == 24;
                        if active {
                            self.ls_y = input_sample_l as f32;
                        }
                        active |= selector == 25;
                        if active {
                            self.ls_z = input_sample_l as f32;
                        }
                        active |= selector == 26;
                        if active {
                            self.lsa = input_sample_l as f32;
                        }
                        active |= selector == 27;
                        if active {
                            self.lsb = input_sample_l as f32;
                        }
                        active |= selector == 28;
                        if active {
                            self.lsc = input_sample_l as f32;
                        }
                        active |= selector == 29;
                        if active {
                            self.lsd = input_sample_l as f32;
                        }
                        active |= selector == 30;
                        if active {
                            self.lse = input_sample_l as f32;
                        }
                        active |= selector == 31;
                        if active {
                            self.lsf = input_sample_l as f32;
                        }
                        active |= selector == 32;
                        if active {
                            self.lsg = input_sample_l as f32;
                        }
                        active |= selector == 33;
                        if active {
                            self.lsh = input_sample_l as f32;
                        }
                        active |= selector == 34;
                        if active {
                            self.lsi = input_sample_l as f32;
                        }
                        active |= selector == 35;
                        if active {
                            self.lsj = input_sample_l as f32;
                        }
                        active |= selector == 36;
                        if active {
                            self.lsk = input_sample_l as f32;
                        }
                        active |= selector == 37;
                        if active {
                            self.lsl = input_sample_l as f32;
                        }
                        active |= selector == 38;
                        if active {
                            self.lsm = input_sample_l as f32;
                        }
                        active |= selector == 39;
                        if active {
                            self.lsn = input_sample_l as f32;
                        }
                        active |= selector == 40;
                        if active {
                            self.lso = input_sample_l as f32;
                        }
                        active |= selector == 41;
                        if active {
                            self.lsp = input_sample_l as f32;
                        }
                        active |= selector == 42;
                        if active {
                            self.lsq = input_sample_l as f32;
                        }
                        active |= selector == 43;
                        if active {
                            self.lsr = input_sample_l as f32;
                        }
                        active |= selector == 44;
                        if active {
                            self.lss = input_sample_l as f32;
                        }
                        active |= selector == 45;
                        if active {
                            self.lst = input_sample_l as f32;
                        }
                        active |= selector == 46;
                        if active {
                            self.lsu = input_sample_l as f32;
                        }
                        active |= selector == 47;
                        if active {
                            self.lsv = input_sample_l as f32;
                        }
                        active |= selector == 48;
                        if active {
                            self.lsw = input_sample_l as f32;
                        }
                        active |= selector == 49;
                        if active {
                            self.lsx = input_sample_l as f32;
                        }
                        active |= selector == 50;
                        if active {
                            self.lsy = input_sample_l as f32;
                        }
                        active |= selector == 51;
                        if active {
                            self.lsz = input_sample_l as f32;
                        }
                    }
                }
                {
                    let selector = 52 - distance_steps;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        input_sample_l += f64::from(self.lsz);
                        input_sample_l *= 0.5;
                        self.lsz = input_sample_l as f32;
                    }
                    active |= selector == 1;
                    if active {
                        input_sample_l += f64::from(self.lsy);
                        input_sample_l *= 0.5;
                        self.lsy = input_sample_l as f32;
                    }
                    active |= selector == 2;
                    if active {
                        input_sample_l += f64::from(self.lsx);
                        input_sample_l *= 0.5;
                        self.lsx = input_sample_l as f32;
                    }
                    active |= selector == 3;
                    if active {
                        input_sample_l += f64::from(self.lsw);
                        input_sample_l *= 0.5;
                        self.lsw = input_sample_l as f32;
                    }
                    active |= selector == 4;
                    if active {
                        input_sample_l += f64::from(self.lsv);
                        input_sample_l *= 0.5;
                        self.lsv = input_sample_l as f32;
                    }
                    active |= selector == 5;
                    if active {
                        input_sample_l += f64::from(self.lsu);
                        input_sample_l *= 0.5;
                        self.lsu = input_sample_l as f32;
                    }
                    active |= selector == 6;
                    if active {
                        input_sample_l += f64::from(self.lst);
                        input_sample_l *= 0.5;
                        self.lst = input_sample_l as f32;
                    }
                    active |= selector == 7;
                    if active {
                        input_sample_l += f64::from(self.lss);
                        input_sample_l *= 0.5;
                        self.lss = input_sample_l as f32;
                    }
                    active |= selector == 8;
                    if active {
                        input_sample_l += f64::from(self.lsr);
                        input_sample_l *= 0.5;
                        self.lsr = input_sample_l as f32;
                    }
                    active |= selector == 9;
                    if active {
                        input_sample_l += f64::from(self.lsq);
                        input_sample_l *= 0.5;
                        self.lsq = input_sample_l as f32;
                    }
                    active |= selector == 10;
                    if active {
                        input_sample_l += f64::from(self.lsp);
                        input_sample_l *= 0.5;
                        self.lsp = input_sample_l as f32;
                    }
                    active |= selector == 11;
                    if active {
                        input_sample_l += f64::from(self.lso);
                        input_sample_l *= 0.5;
                        self.lso = input_sample_l as f32;
                    }
                    active |= selector == 12;
                    if active {
                        input_sample_l += f64::from(self.lsn);
                        input_sample_l *= 0.5;
                        self.lsn = input_sample_l as f32;
                    }
                    active |= selector == 13;
                    if active {
                        input_sample_l += f64::from(self.lsm);
                        input_sample_l *= 0.5;
                        self.lsm = input_sample_l as f32;
                    }
                    active |= selector == 14;
                    if active {
                        input_sample_l += f64::from(self.lsl);
                        input_sample_l *= 0.5;
                        self.lsl = input_sample_l as f32;
                    }
                    active |= selector == 15;
                    if active {
                        input_sample_l += f64::from(self.lsk);
                        input_sample_l *= 0.5;
                        self.lsk = input_sample_l as f32;
                    }
                    active |= selector == 16;
                    if active {
                        input_sample_l += f64::from(self.lsj);
                        input_sample_l *= 0.5;
                        self.lsj = input_sample_l as f32;
                    }
                    active |= selector == 17;
                    if active {
                        input_sample_l += f64::from(self.lsi);
                        input_sample_l *= 0.5;
                        self.lsi = input_sample_l as f32;
                    }
                    active |= selector == 18;
                    if active {
                        input_sample_l += f64::from(self.lsh);
                        input_sample_l *= 0.5;
                        self.lsh = input_sample_l as f32;
                    }
                    active |= selector == 19;
                    if active {
                        input_sample_l += f64::from(self.lsg);
                        input_sample_l *= 0.5;
                        self.lsg = input_sample_l as f32;
                    }
                    active |= selector == 20;
                    if active {
                        input_sample_l += f64::from(self.lsf);
                        input_sample_l *= 0.5;
                        self.lsf = input_sample_l as f32;
                    }
                    active |= selector == 21;
                    if active {
                        input_sample_l += f64::from(self.lse);
                        input_sample_l *= 0.5;
                        self.lse = input_sample_l as f32;
                    }
                    active |= selector == 22;
                    if active {
                        input_sample_l += f64::from(self.lsd);
                        input_sample_l *= 0.5;
                        self.lsd = input_sample_l as f32;
                    }
                    active |= selector == 23;
                    if active {
                        input_sample_l += f64::from(self.lsc);
                        input_sample_l *= 0.5;
                        self.lsc = input_sample_l as f32;
                    }
                    active |= selector == 24;
                    if active {
                        input_sample_l += f64::from(self.lsb);
                        input_sample_l *= 0.5;
                        self.lsb = input_sample_l as f32;
                    }
                    active |= selector == 25;
                    if active {
                        input_sample_l += f64::from(self.lsa);
                        input_sample_l *= 0.5;
                        self.lsa = input_sample_l as f32;
                    }
                    active |= selector == 26;
                    if active {
                        input_sample_l += f64::from(self.ls_z);
                        input_sample_l *= 0.5;
                        self.ls_z = input_sample_l as f32;
                    }
                    active |= selector == 27;
                    if active {
                        input_sample_l += f64::from(self.ls_y);
                        input_sample_l *= 0.5;
                        self.ls_y = input_sample_l as f32;
                    }
                    active |= selector == 28;
                    if active {
                        input_sample_l += f64::from(self.ls_x);
                        input_sample_l *= 0.5;
                        self.ls_x = input_sample_l as f32;
                    }
                    active |= selector == 29;
                    if active {
                        input_sample_l += f64::from(self.ls_w);
                        input_sample_l *= 0.5;
                        self.ls_w = input_sample_l as f32;
                    }
                    active |= selector == 30;
                    if active {
                        input_sample_l += f64::from(self.ls_v);
                        input_sample_l *= 0.5;
                        self.ls_v = input_sample_l as f32;
                    }
                    active |= selector == 31;
                    if active {
                        input_sample_l += f64::from(self.ls_u);
                        input_sample_l *= 0.5;
                        self.ls_u = input_sample_l as f32;
                    }
                    active |= selector == 32;
                    if active {
                        input_sample_l += f64::from(self.ls_t);
                        input_sample_l *= 0.5;
                        self.ls_t = input_sample_l as f32;
                    }
                    active |= selector == 33;
                    if active {
                        input_sample_l += f64::from(self.ls_s);
                        input_sample_l *= 0.5;
                        self.ls_s = input_sample_l as f32;
                    }
                    active |= selector == 34;
                    if active {
                        input_sample_l += f64::from(self.ls_r);
                        input_sample_l *= 0.5;
                        self.ls_r = input_sample_l as f32;
                    }
                    active |= selector == 35;
                    if active {
                        input_sample_l += f64::from(self.ls_q);
                        input_sample_l *= 0.5;
                        self.ls_q = input_sample_l as f32;
                    }
                    active |= selector == 36;
                    if active {
                        input_sample_l += f64::from(self.ls_p);
                        input_sample_l *= 0.5;
                        self.ls_p = input_sample_l as f32;
                    }
                    active |= selector == 37;
                    if active {
                        input_sample_l += f64::from(self.ls_o);
                        input_sample_l *= 0.5;
                        self.ls_o = input_sample_l as f32;
                    }
                    active |= selector == 38;
                    if active {
                        input_sample_l += f64::from(self.ls_n);
                        input_sample_l *= 0.5;
                        self.ls_n = input_sample_l as f32;
                    }
                    active |= selector == 39;
                    if active {
                        input_sample_l += f64::from(self.ls_m);
                        input_sample_l *= 0.5;
                        self.ls_m = input_sample_l as f32;
                    }
                    active |= selector == 40;
                    if active {
                        input_sample_l += f64::from(self.ls_l);
                        input_sample_l *= 0.5;
                        self.ls_l = input_sample_l as f32;
                    }
                    active |= selector == 41;
                    if active {
                        input_sample_l += f64::from(self.ls_k);
                        input_sample_l *= 0.5;
                        self.ls_k = input_sample_l as f32;
                    }
                    active |= selector == 42;
                    if active {
                        input_sample_l += f64::from(self.ls_j);
                        input_sample_l *= 0.5;
                        self.ls_j = input_sample_l as f32;
                    }
                    active |= selector == 43;
                    if active {
                        input_sample_l += f64::from(self.ls_i);
                        input_sample_l *= 0.5;
                        self.ls_i = input_sample_l as f32;
                    }
                    active |= selector == 44;
                    if active {
                        input_sample_l += f64::from(self.ls_h);
                        input_sample_l *= 0.5;
                        self.ls_h = input_sample_l as f32;
                    }
                    active |= selector == 45;
                    if active {
                        input_sample_l += f64::from(self.ls_g);
                        input_sample_l *= 0.5;
                        self.ls_g = input_sample_l as f32;
                    }
                    active |= selector == 46;
                    if active {
                        input_sample_l += f64::from(self.ls_f);
                        input_sample_l *= 0.5;
                        self.ls_f = input_sample_l as f32;
                    }
                    active |= selector == 47;
                    if active {
                        input_sample_l += f64::from(self.ls_e);
                        input_sample_l *= 0.5;
                        self.ls_e = input_sample_l as f32;
                    }
                    active |= selector == 48;
                    if active {
                        input_sample_l += f64::from(self.ls_d);
                        input_sample_l *= 0.5;
                        self.ls_d = input_sample_l as f32;
                    }
                    active |= selector == 49;
                    if active {
                        input_sample_l += f64::from(self.ls_c);
                        input_sample_l *= 0.5;
                        self.ls_c = input_sample_l as f32;
                    }
                    active |= selector == 50;
                    if active {
                        input_sample_l += f64::from(self.ls_b);
                        input_sample_l *= 0.5;
                        self.ls_b = input_sample_l as f32;
                    }
                    active |= selector == 51;
                    if active {
                        input_sample_l += f64::from(self.ls_a);
                        input_sample_l *= 0.5;
                        self.ls_a = input_sample_l as f32;
                    }
                }
                self.first_dry_r = input_sample_r as f32;
                input_sample_r += f64::from(self.first_avg_r);
                input_sample_r *= f64::from(0.5f32);
                self.first_avg_r = input_sample_r as f32;
                input_sample_r = f64::from(self.first_dry_r * (1.0f32 - distance))
                    + input_sample_r * f64::from(distance);
                if self.prev_distance < distance_steps {
                    {
                        let selector = self.prev_distance;
                        let mut active = false;
                        active |= selector == 0;
                        if active {
                            self.rs_a = input_sample_r as f32;
                        }
                        active |= selector == 1;
                        if active {
                            self.rs_b = input_sample_r as f32;
                        }
                        active |= selector == 2;
                        if active {
                            self.rs_c = input_sample_r as f32;
                        }
                        active |= selector == 3;
                        if active {
                            self.rs_d = input_sample_r as f32;
                        }
                        active |= selector == 4;
                        if active {
                            self.rs_e = input_sample_r as f32;
                        }
                        active |= selector == 5;
                        if active {
                            self.rs_f = input_sample_r as f32;
                        }
                        active |= selector == 6;
                        if active {
                            self.rs_g = input_sample_r as f32;
                        }
                        active |= selector == 7;
                        if active {
                            self.rs_h = input_sample_r as f32;
                        }
                        active |= selector == 8;
                        if active {
                            self.rs_i = input_sample_r as f32;
                        }
                        active |= selector == 9;
                        if active {
                            self.rs_j = input_sample_r as f32;
                        }
                        active |= selector == 10;
                        if active {
                            self.rs_k = input_sample_r as f32;
                        }
                        active |= selector == 11;
                        if active {
                            self.rs_l = input_sample_r as f32;
                        }
                        active |= selector == 12;
                        if active {
                            self.rs_m = input_sample_r as f32;
                        }
                        active |= selector == 13;
                        if active {
                            self.rs_n = input_sample_r as f32;
                        }
                        active |= selector == 14;
                        if active {
                            self.rs_o = input_sample_r as f32;
                        }
                        active |= selector == 15;
                        if active {
                            self.rs_p = input_sample_r as f32;
                        }
                        active |= selector == 16;
                        if active {
                            self.rs_q = input_sample_r as f32;
                        }
                        active |= selector == 17;
                        if active {
                            self.rs_r = input_sample_r as f32;
                        }
                        active |= selector == 18;
                        if active {
                            self.rs_s = input_sample_r as f32;
                        }
                        active |= selector == 19;
                        if active {
                            self.rs_t = input_sample_r as f32;
                        }
                        active |= selector == 20;
                        if active {
                            self.rs_u = input_sample_r as f32;
                        }
                        active |= selector == 21;
                        if active {
                            self.rs_v = input_sample_r as f32;
                        }
                        active |= selector == 22;
                        if active {
                            self.rs_w = input_sample_r as f32;
                        }
                        active |= selector == 23;
                        if active {
                            self.rs_x = input_sample_r as f32;
                        }
                        active |= selector == 24;
                        if active {
                            self.rs_y = input_sample_r as f32;
                        }
                        active |= selector == 25;
                        if active {
                            self.rs_z = input_sample_r as f32;
                        }
                        active |= selector == 26;
                        if active {
                            self.rsa = input_sample_r as f32;
                        }
                        active |= selector == 27;
                        if active {
                            self.rsb = input_sample_r as f32;
                        }
                        active |= selector == 28;
                        if active {
                            self.rsc = input_sample_r as f32;
                        }
                        active |= selector == 29;
                        if active {
                            self.rsd = input_sample_r as f32;
                        }
                        active |= selector == 30;
                        if active {
                            self.rse = input_sample_r as f32;
                        }
                        active |= selector == 31;
                        if active {
                            self.rsf = input_sample_r as f32;
                        }
                        active |= selector == 32;
                        if active {
                            self.rsg = input_sample_r as f32;
                        }
                        active |= selector == 33;
                        if active {
                            self.rsh = input_sample_r as f32;
                        }
                        active |= selector == 34;
                        if active {
                            self.rsi = input_sample_r as f32;
                        }
                        active |= selector == 35;
                        if active {
                            self.rsj = input_sample_r as f32;
                        }
                        active |= selector == 36;
                        if active {
                            self.rsk = input_sample_r as f32;
                        }
                        active |= selector == 37;
                        if active {
                            self.rsl = input_sample_r as f32;
                        }
                        active |= selector == 38;
                        if active {
                            self.rsm = input_sample_r as f32;
                        }
                        active |= selector == 39;
                        if active {
                            self.rsn = input_sample_r as f32;
                        }
                        active |= selector == 40;
                        if active {
                            self.rso = input_sample_r as f32;
                        }
                        active |= selector == 41;
                        if active {
                            self.rsp = input_sample_r as f32;
                        }
                        active |= selector == 42;
                        if active {
                            self.rsq = input_sample_r as f32;
                        }
                        active |= selector == 43;
                        if active {
                            self.rsr = input_sample_r as f32;
                        }
                        active |= selector == 44;
                        if active {
                            self.rss = input_sample_r as f32;
                        }
                        active |= selector == 45;
                        if active {
                            self.rst = input_sample_r as f32;
                        }
                        active |= selector == 46;
                        if active {
                            self.rsu = input_sample_r as f32;
                        }
                        active |= selector == 47;
                        if active {
                            self.rsv = input_sample_r as f32;
                        }
                        active |= selector == 48;
                        if active {
                            self.rsw = input_sample_r as f32;
                        }
                        active |= selector == 49;
                        if active {
                            self.rsx = input_sample_r as f32;
                        }
                        active |= selector == 50;
                        if active {
                            self.rsy = input_sample_r as f32;
                        }
                        active |= selector == 51;
                        if active {
                            self.rsz = input_sample_r as f32;
                        }
                        active |= selector == 52;
                        if active {
                            self.prev_distance = distance_steps;
                        }
                    }
                }
                {
                    let selector = 52 - distance_steps;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        input_sample_r += f64::from(self.rsz);
                        input_sample_r *= 0.5;
                        self.rsz = input_sample_r as f32;
                    }
                    active |= selector == 1;
                    if active {
                        input_sample_r += f64::from(self.rsy);
                        input_sample_r *= 0.5;
                        self.rsy = input_sample_r as f32;
                    }
                    active |= selector == 2;
                    if active {
                        input_sample_r += f64::from(self.rsx);
                        input_sample_r *= 0.5;
                        self.rsx = input_sample_r as f32;
                    }
                    active |= selector == 3;
                    if active {
                        input_sample_r += f64::from(self.rsw);
                        input_sample_r *= 0.5;
                        self.rsw = input_sample_r as f32;
                    }
                    active |= selector == 4;
                    if active {
                        input_sample_r += f64::from(self.rsv);
                        input_sample_r *= 0.5;
                        self.rsv = input_sample_r as f32;
                    }
                    active |= selector == 5;
                    if active {
                        input_sample_r += f64::from(self.rsu);
                        input_sample_r *= 0.5;
                        self.rsu = input_sample_r as f32;
                    }
                    active |= selector == 6;
                    if active {
                        input_sample_r += f64::from(self.rst);
                        input_sample_r *= 0.5;
                        self.rst = input_sample_r as f32;
                    }
                    active |= selector == 7;
                    if active {
                        input_sample_r += f64::from(self.rss);
                        input_sample_r *= 0.5;
                        self.rss = input_sample_r as f32;
                    }
                    active |= selector == 8;
                    if active {
                        input_sample_r += f64::from(self.rsr);
                        input_sample_r *= 0.5;
                        self.rsr = input_sample_r as f32;
                    }
                    active |= selector == 9;
                    if active {
                        input_sample_r += f64::from(self.rsq);
                        input_sample_r *= 0.5;
                        self.rsq = input_sample_r as f32;
                    }
                    active |= selector == 10;
                    if active {
                        input_sample_r += f64::from(self.rsp);
                        input_sample_r *= 0.5;
                        self.rsp = input_sample_r as f32;
                    }
                    active |= selector == 11;
                    if active {
                        input_sample_r += f64::from(self.rso);
                        input_sample_r *= 0.5;
                        self.rso = input_sample_r as f32;
                    }
                    active |= selector == 12;
                    if active {
                        input_sample_r += f64::from(self.rsn);
                        input_sample_r *= 0.5;
                        self.rsn = input_sample_r as f32;
                    }
                    active |= selector == 13;
                    if active {
                        input_sample_r += f64::from(self.rsm);
                        input_sample_r *= 0.5;
                        self.rsm = input_sample_r as f32;
                    }
                    active |= selector == 14;
                    if active {
                        input_sample_r += f64::from(self.rsl);
                        input_sample_r *= 0.5;
                        self.rsl = input_sample_r as f32;
                    }
                    active |= selector == 15;
                    if active {
                        input_sample_r += f64::from(self.rsk);
                        input_sample_r *= 0.5;
                        self.rsk = input_sample_r as f32;
                    }
                    active |= selector == 16;
                    if active {
                        input_sample_r += f64::from(self.rsj);
                        input_sample_r *= 0.5;
                        self.rsj = input_sample_r as f32;
                    }
                    active |= selector == 17;
                    if active {
                        input_sample_r += f64::from(self.rsi);
                        input_sample_r *= 0.5;
                        self.rsi = input_sample_r as f32;
                    }
                    active |= selector == 18;
                    if active {
                        input_sample_r += f64::from(self.rsh);
                        input_sample_r *= 0.5;
                        self.rsh = input_sample_r as f32;
                    }
                    active |= selector == 19;
                    if active {
                        input_sample_r += f64::from(self.rsg);
                        input_sample_r *= 0.5;
                        self.rsg = input_sample_r as f32;
                    }
                    active |= selector == 20;
                    if active {
                        input_sample_r += f64::from(self.rsf);
                        input_sample_r *= 0.5;
                        self.rsf = input_sample_r as f32;
                    }
                    active |= selector == 21;
                    if active {
                        input_sample_r += f64::from(self.rse);
                        input_sample_r *= 0.5;
                        self.rse = input_sample_r as f32;
                    }
                    active |= selector == 22;
                    if active {
                        input_sample_r += f64::from(self.rsd);
                        input_sample_r *= 0.5;
                        self.rsd = input_sample_r as f32;
                    }
                    active |= selector == 23;
                    if active {
                        input_sample_r += f64::from(self.rsc);
                        input_sample_r *= 0.5;
                        self.rsc = input_sample_r as f32;
                    }
                    active |= selector == 24;
                    if active {
                        input_sample_r += f64::from(self.rsb);
                        input_sample_r *= 0.5;
                        self.rsb = input_sample_r as f32;
                    }
                    active |= selector == 25;
                    if active {
                        input_sample_r += f64::from(self.rsa);
                        input_sample_r *= 0.5;
                        self.rsa = input_sample_r as f32;
                    }
                    active |= selector == 26;
                    if active {
                        input_sample_r += f64::from(self.rs_z);
                        input_sample_r *= 0.5;
                        self.rs_z = input_sample_r as f32;
                    }
                    active |= selector == 27;
                    if active {
                        input_sample_r += f64::from(self.rs_y);
                        input_sample_r *= 0.5;
                        self.rs_y = input_sample_r as f32;
                    }
                    active |= selector == 28;
                    if active {
                        input_sample_r += f64::from(self.rs_x);
                        input_sample_r *= 0.5;
                        self.rs_x = input_sample_r as f32;
                    }
                    active |= selector == 29;
                    if active {
                        input_sample_r += f64::from(self.rs_w);
                        input_sample_r *= 0.5;
                        self.rs_w = input_sample_r as f32;
                    }
                    active |= selector == 30;
                    if active {
                        input_sample_r += f64::from(self.rs_v);
                        input_sample_r *= 0.5;
                        self.rs_v = input_sample_r as f32;
                    }
                    active |= selector == 31;
                    if active {
                        input_sample_r += f64::from(self.rs_u);
                        input_sample_r *= 0.5;
                        self.rs_u = input_sample_r as f32;
                    }
                    active |= selector == 32;
                    if active {
                        input_sample_r += f64::from(self.rs_t);
                        input_sample_r *= 0.5;
                        self.rs_t = input_sample_r as f32;
                    }
                    active |= selector == 33;
                    if active {
                        input_sample_r += f64::from(self.rs_s);
                        input_sample_r *= 0.5;
                        self.rs_s = input_sample_r as f32;
                    }
                    active |= selector == 34;
                    if active {
                        input_sample_r += f64::from(self.rs_r);
                        input_sample_r *= 0.5;
                        self.rs_r = input_sample_r as f32;
                    }
                    active |= selector == 35;
                    if active {
                        input_sample_r += f64::from(self.rs_q);
                        input_sample_r *= 0.5;
                        self.rs_q = input_sample_r as f32;
                    }
                    active |= selector == 36;
                    if active {
                        input_sample_r += f64::from(self.rs_p);
                        input_sample_r *= 0.5;
                        self.rs_p = input_sample_r as f32;
                    }
                    active |= selector == 37;
                    if active {
                        input_sample_r += f64::from(self.rs_o);
                        input_sample_r *= 0.5;
                        self.rs_o = input_sample_r as f32;
                    }
                    active |= selector == 38;
                    if active {
                        input_sample_r += f64::from(self.rs_n);
                        input_sample_r *= 0.5;
                        self.rs_n = input_sample_r as f32;
                    }
                    active |= selector == 39;
                    if active {
                        input_sample_r += f64::from(self.rs_m);
                        input_sample_r *= 0.5;
                        self.rs_m = input_sample_r as f32;
                    }
                    active |= selector == 40;
                    if active {
                        input_sample_r += f64::from(self.rs_l);
                        input_sample_r *= 0.5;
                        self.rs_l = input_sample_r as f32;
                    }
                    active |= selector == 41;
                    if active {
                        input_sample_r += f64::from(self.rs_k);
                        input_sample_r *= 0.5;
                        self.rs_k = input_sample_r as f32;
                    }
                    active |= selector == 42;
                    if active {
                        input_sample_r += f64::from(self.rs_j);
                        input_sample_r *= 0.5;
                        self.rs_j = input_sample_r as f32;
                    }
                    active |= selector == 43;
                    if active {
                        input_sample_r += f64::from(self.rs_i);
                        input_sample_r *= 0.5;
                        self.rs_i = input_sample_r as f32;
                    }
                    active |= selector == 44;
                    if active {
                        input_sample_r += f64::from(self.rs_h);
                        input_sample_r *= 0.5;
                        self.rs_h = input_sample_r as f32;
                    }
                    active |= selector == 45;
                    if active {
                        input_sample_r += f64::from(self.rs_g);
                        input_sample_r *= 0.5;
                        self.rs_g = input_sample_r as f32;
                    }
                    active |= selector == 46;
                    if active {
                        input_sample_r += f64::from(self.rs_f);
                        input_sample_r *= 0.5;
                        self.rs_f = input_sample_r as f32;
                    }
                    active |= selector == 47;
                    if active {
                        input_sample_r += f64::from(self.rs_e);
                        input_sample_r *= 0.5;
                        self.rs_e = input_sample_r as f32;
                    }
                    active |= selector == 48;
                    if active {
                        input_sample_r += f64::from(self.rs_d);
                        input_sample_r *= 0.5;
                        self.rs_d = input_sample_r as f32;
                    }
                    active |= selector == 49;
                    if active {
                        input_sample_r += f64::from(self.rs_c);
                        input_sample_r *= 0.5;
                        self.rs_c = input_sample_r as f32;
                    }
                    active |= selector == 50;
                    if active {
                        input_sample_r += f64::from(self.rs_b);
                        input_sample_r *= 0.5;
                        self.rs_b = input_sample_r as f32;
                    }
                    active |= selector == 51;
                    if active {
                        input_sample_r += f64::from(self.rs_a);
                        input_sample_r *= 0.5;
                        self.rs_a = input_sample_r as f32;
                    }
                }
                self.point_al = self.point_bl;
                self.point_bl = input_sample_l as f32;
                self.point_ar = self.point_br;
                self.point_br = input_sample_r as f32;
                self.point_cycle = 0.0f32;
            }
            input_sample_l =
                f64::from(self.point_al + (self.point_bl - self.point_al) * self.point_cycle);
            input_sample_r =
                f64::from(self.point_ar + (self.point_br - self.point_ar) * self.point_cycle);
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}

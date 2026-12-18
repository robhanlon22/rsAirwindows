//! Exercise both VST3 precisions on every platform. On macOS also compare
//! each float render with the AU, registering each component once.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use airwindows_dsp::Metadata;
use airwindows_host::Vst3;
#[cfg(target_os = "macos")]
use airwindows_host::{AuStream, AudioUnit};

mod amps;
mod automation;
mod de_rez;
mod desk;
mod detectors;
mod dynamics;
mod feedback;
mod filters;
mod history;
mod pop;
mod quantization;
mod reverb;

struct Offline<'a> {
    desc: &'a Metadata,
    rate: f64,
    single: bool,
    #[cfg(target_os = "macos")]
    au: Option<AuStream<'a>>,
    vst: Vst3<'a>,
}

impl Offline<'_> {
    fn reset(&mut self) {
        self.vst.reset();
        #[cfg(target_os = "macos")]
        if let Some(au) = &mut self.au {
            au.reset().expect("reset AU");
        }
    }

    fn render(&mut self, params: &[f32], l: &mut [f64], r: &mut [f64]) {
        let name = self.desc.name;
        if self.single {
            #[cfg(target_os = "macos")]
            let [mut left, mut right] = [[0.; 1024]; 2];
            #[cfg(target_os = "macos")]
            let (a, b) = {
                let (a, b) = (&mut left[..l.len()], &mut right[..r.len()]);
                a.copy_from_slice(l);
                b.copy_from_slice(r);
                let au = self.au.as_mut().expect("single-precision AU");
                au.process(params, a, b).expect("render AU");
                (a, b)
            };
            self.vst.process_f32(self.rate, params, l, r);
            #[cfg(target_os = "macos")]
            {
                assert_eq!(a, l, "{name} AU left at {} Hz", self.rate);
                assert_eq!(b, r, "{name} AU right at {} Hz", self.rate);
            }
        } else {
            self.vst.process(self.rate, params, l, r);
        }
        assert!(
            l.iter().chain(r.iter()).all(|x| x.is_finite()),
            "{name} at {} Hz",
            self.rate
        );
    }
}

fn check_formats(name: &str, check: impl FnMut(&mut Offline<'_>)) {
    check_rates(name, &[44_100., 192_000.], check);
}

fn check_rates(name: &str, rates: &[f64], mut check: impl FnMut(&mut Offline<'_>)) {
    let d = CATALOG
        .iter()
        .find(|d| d.name == name)
        .expect("registered effect");
    #[cfg(target_os = "macos")]
    let unit = AudioUnit::load(d).expect("load AU");
    for &rate in rates {
        for single in [false, true] {
            let mut host = Offline {
                desc: d,
                rate,
                single,
                #[cfg(target_os = "macos")]
                au: single.then(|| unit.start(rate).expect("start AU")),
                vst: Vst3::with_capacity(d, 1024).expect("load VST3"),
            };
            check(&mut host);
            #[cfg(target_os = "macos")]
            if let Some(au) = host.au {
                au.close().expect("close AU");
            }
        }
    }
}

fn constant(host: &mut Offline<'_>, settings: &[f32], level: f64, frames: usize) -> f64 {
    let mut last = 0.;
    for start in (0..frames).step_by(1024) {
        let n = (frames - start).min(1024);
        let mut left = [level; 1024];
        host.render(settings, &mut left[..n], &mut [-level; 1024][..n]);
        last = left[n - 1];
    }
    last
}

// Measure a single DFT bin over an integer number of input periods.
fn amplitude(samples: &[f64], bin: usize) -> f64 {
    let step = std::f64::consts::TAU * bin as f64 / samples.len() as f64;
    let mut re = 0.;
    let mut im = 0.;
    for (i, &sample) in samples.iter().enumerate() {
        let (sin, cos) = (step * i as f64).sin_cos();
        re += sample * cos;
        im -= sample * sin;
    }
    2. * re.hypot(im) / samples.len() as f64
}

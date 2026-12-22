use gpui::{px, Pixels};

/// The two independently timed translations and rotations of the logo.
pub struct LogoPose {
    pub rise: Pixels,
    pub radians: f32,
}

impl LogoPose {
    pub fn at(elapsed: Option<f64>, height: Pixels, lift: f32, delay: f64) -> Self {
        Self {
            rise: Self::rise_at(elapsed, height, lift, delay),
            radians: elapsed
                .map_or(0., |elapsed| (-2. + 4. * swing(elapsed - delay, 7.3)).to_radians()),
        }
    }

    pub(crate) fn rise_at(elapsed: Option<f64>, height: Pixels, lift: f32, delay: f64) -> Pixels {
        elapsed.map_or(px(0.), |elapsed| height * (-lift * swing(elapsed - delay, 6.)))
    }
}

fn swing(time: f64, period: f64) -> f32 {
    let phase = time.rem_euclid(period) / period;
    let progress = 1. - (2. * phase - 1.).abs();
    let mut low = 0.;
    let mut high = 1.;
    for _ in 0..22 {
        let t = (low + high) / 2.;
        let u = 1. - t;
        let x = 3. * u * u * t * 0.3642 + 3. * u * t * t * 0.6358 + t * t * t;
        if x < progress {
            low = t;
        } else {
            high = t;
        }
    }
    let t = (low + high) / 2.;
    (t * t * (3. - 2. * t)) as f32
}

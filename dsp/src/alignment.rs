//! Fractional sample alignment. The selected channel can change under
//! automation and both directions use the same delay history.
const LENGTH: usize = 2048;

#[derive(Debug)]
pub struct Delay<const N: usize> {
    history: Box<[[f64; N]]>,
    cursor: usize,
}

impl<const N: usize> Default for Delay<N> {
    fn default() -> Self {
        Self {
            history: vec![[0.0; N]; LENGTH].into_boxed_slice(),
            cursor: 0,
        }
    }
}

impl<const N: usize> Delay<N> {
    pub fn clear(&mut self) {
        self.history.fill([0.0; N]);
        self.cursor = 0;
    }

    fn advance(&mut self) {
        self.cursor = (self.cursor + LENGTH - 1) % LENGTH;
    }

    pub fn delay(&mut self, input: [f64; N], offset: f64) -> [f64; N] {
        self.history[self.cursor] = input;
        if offset == 0. {
            self.advance();
            return input;
        }
        let near = (self.cursor + offset as usize) % LENGTH;
        let far = (near + 1) % LENGTH;
        let fraction = offset.fract();
        self.advance();
        std::array::from_fn(|i| {
            self.history[near][i] * (1.0 - fraction) + self.history[far][i] * fraction
        })
    }
}

impl Delay<1> {
    pub fn align(&mut self, mut pair: [f64; 2], offset: f64) -> [f64; 2] {
        if offset == 0.0 {
            // The original cursor advances without recording at zero offset.
            self.advance();
        } else {
            let ch = usize::from(offset < 0.0);
            pair[ch] = self.delay([pair[ch]], offset.abs())[0];
        }
        pair
    }
}

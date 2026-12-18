// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Tools of the analytic circuit models of `circuits_analytic.rs`: complex
//! arithmetic, linear solver, nodal analysis, bilinear map, z-transform of a
//! response.

// ── Analytic models of the circuits (complex arithmetic, nodal analysis) ──

/// Complex number for the analytic models (no external dependency).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cx {
    pub re: f64,
    pub im: f64,
}

impl Cx {
    pub const ZERO: Cx = Cx { re: 0.0, im: 0.0 };
    pub const ONE: Cx = Cx { re: 1.0, im: 0.0 };

    pub const fn new(re: f64, im: f64) -> Self {
        Cx { re, im }
    }

    pub const fn real(re: f64) -> Self {
        Cx { re, im: 0.0 }
    }

    /// Modulus.
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// Modulus in dB.
    pub fn db(self) -> f64 {
        20.0 * self.abs().log10()
    }

    /// `e^{jθ}`.
    pub fn expj(theta: f64) -> Self {
        let (s, c) = theta.sin_cos();
        Cx { re: c, im: s }
    }
}

impl std::ops::Add for Cx {
    type Output = Cx;
    fn add(self, o: Cx) -> Cx {
        Cx::new(self.re + o.re, self.im + o.im)
    }
}

impl std::ops::Sub for Cx {
    type Output = Cx;
    fn sub(self, o: Cx) -> Cx {
        Cx::new(self.re - o.re, self.im - o.im)
    }
}

impl std::ops::Mul for Cx {
    type Output = Cx;
    fn mul(self, o: Cx) -> Cx {
        Cx::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
}

impl std::ops::Div for Cx {
    type Output = Cx;
    fn div(self, o: Cx) -> Cx {
        let d = o.re * o.re + o.im * o.im;
        Cx::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        )
    }
}

impl std::ops::Neg for Cx {
    type Output = Cx;
    fn neg(self) -> Cx {
        Cx::new(-self.re, -self.im)
    }
}

/// Solve the complex linear system `m·x = rhs` (`m` square, `n × n`) by
/// Gaussian elimination with partial pivoting (largest modulus).
pub fn solve_complex(mut m: Vec<Vec<Cx>>, mut rhs: Vec<Cx>) -> Vec<Cx> {
    let n = rhs.len();
    assert!(m.len() == n && m.iter().all(|row| row.len() == n));
    for k in 0..n {
        let p = (k..n)
            .max_by(|&i, &j| m[i][k].abs().total_cmp(&m[j][k].abs()))
            .unwrap();
        assert!(m[p][k].abs() > 0.0, "singular matrix at column {k}");
        m.swap(k, p);
        rhs.swap(k, p);
        let (top, bottom) = m.split_at_mut(k + 1);
        let pivot = &top[k];
        for (i, row) in bottom.iter_mut().enumerate() {
            let f = row[k] / pivot[k];
            for (mij, &mkj) in row[k..].iter_mut().zip(&pivot[k..]) {
                *mij = *mij - f * mkj;
            }
            rhs[k + 1 + i] = rhs[k + 1 + i] - f * rhs[k];
        }
    }
    let mut x = vec![Cx::ZERO; n];
    for k in (0..n).rev() {
        let mut acc = rhs[k];
        for j in k + 1..n {
            acc = acc - m[k][j] * x[j];
        }
        x[k] = acc / m[k][k];
    }
    x
}

/// Ground node of a [`Nodal`] network.
pub const GND: usize = usize::MAX;
/// Input node of a [`Nodal`] network: ideal source of 1 V to ground.
pub const VIN: usize = usize::MAX - 1;

/// Nodal analysis at one complex frequency: `n` unknown node voltages
/// (`0..n`), plus [`GND`] and the 1 V input [`VIN`]. Branches are
/// admittances between two nodes.
pub struct Nodal {
    y: Vec<Vec<Cx>>,
    rhs: Vec<Cx>,
}

impl Nodal {
    pub fn new(n: usize) -> Self {
        Nodal {
            y: vec![vec![Cx::ZERO; n]; n],
            rhs: vec![Cx::ZERO; n],
        }
    }

    /// Admittance `y` between nodes `a` and `b`.
    pub fn branch(&mut self, a: usize, b: usize, y: Cx) -> &mut Self {
        let n = self.rhs.len();
        for (p, q) in [(a, b), (b, a)] {
            if p < n {
                self.y[p][p] = self.y[p][p] + y;
                if q < n {
                    self.y[p][q] = self.y[p][q] - y;
                } else if q == VIN {
                    self.rhs[p] = self.rhs[p] + y;
                }
            }
        }
        self
    }

    /// Node voltages for a 1 V input.
    pub fn solve(self) -> Vec<Cx> {
        solve_complex(self.y, self.rhs)
    }
}

/// Bilinear map `s = 2·fs·(z − 1)/(z + 1)` (the discretisation of the
/// reactive elements, without prewarping).
pub fn bilinear_s(z: Cx, fs: f64) -> Cx {
    Cx::real(2.0 * fs) * (z - Cx::ONE) / (z + Cx::ONE)
}

/// Point `z = ρ·e^{j·2π·f/fs}`.
pub fn z_at(f: f64, fs: f64, rho: f64) -> Cx {
    Cx::real(rho) * Cx::expj(2.0 * std::f64::consts::PI * f / fs)
}

/// Truncated z-transform `Σ x[n]·z⁻ⁿ` at `z = ρ·e^{j·2π·f/fs}`: the DFT at
/// `f` for `ρ = 1`; with `ρ > 1` it converges also for an undamped
/// response, with truncation error of order `ρ^(−len)`.
pub fn z_transform(x: &[f64], f: f64, fs: f64, rho: f64) -> Cx {
    let w = -2.0 * std::f64::consts::PI * f / fs;
    x.iter().enumerate().fold(Cx::ZERO, |acc, (n, &v)| {
        let (s, c) = (w * n as f64).sin_cos();
        let g = v * rho.powi(-(n as i32));
        acc + Cx::new(g * c, g * s)
    })
}

/// DFT of `x` at `f` Hz (sample rate `fs`).
pub fn dft(x: &[f64], f: f64, fs: f64) -> Cx {
    z_transform(x, f, fs, 1.0)
}

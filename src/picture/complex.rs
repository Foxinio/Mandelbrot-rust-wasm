use ::std::ops;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Clone, Copy, Debug)]
pub struct Complex {
    pub real: f32,
    pub imag: f32,
}

#[wasm_bindgen]
impl Complex {
    pub fn new(real: f32, imag: f32) -> Complex {
        Complex{real, imag}
    }
    pub fn mag_sq(&self) -> f32 {
        self.real*self.real + self.imag*self.imag
    }
    pub fn mag(&self) -> f32 {
        self.mag_sq().sqrt()
    }
    pub fn conj(&self) -> Complex {
        Complex{ real: self.real, imag: -self.imag }
    }
}

impl Complex {
    pub const ZERO: Complex = Complex{real: 0f32, imag: 0f32};
}

impl ops::Add<Complex> for Complex {
    type Output = Complex;
    fn add(self, rhs: Complex) -> Self::Output {
        Complex{ real: self.real + rhs.real, imag: self.imag + rhs.imag }
    }
}
impl ops::Add<f32> for Complex {
    type Output = Complex;
    fn add(self, rhs: f32) -> Self::Output {
        Complex{ real: self.real + rhs, imag: self.imag }
    }
}
impl ops::Add<Complex> for f32 {
    type Output = Complex;
    fn add(self, rhs: Complex) -> Self::Output {
        Complex{ real: self + rhs.real, imag: rhs.imag }
    }
}


impl ops::Mul<Complex> for Complex {
    type Output = Complex;
    fn mul(self, rhs: Complex) -> Self::Output {
        Complex{ real: self.real*rhs.real - self.imag*rhs.imag, imag: self.real*rhs.imag + self.imag*rhs.real }
    }
}
impl ops::Mul<f32> for Complex {
    type Output = Complex;
    fn mul(self, rhs: f32) -> Self::Output {
        Complex{ real: self.real*rhs, imag: self.imag*rhs }
    }
}
impl ops::Mul<Complex> for f32 {
    type Output = Complex;
    fn mul(self, rhs: Complex) -> Self::Output {
        Complex{ real: self*rhs.real, imag: self*rhs.imag }
    }
}

impl ops::Neg<> for Complex {
    type Output = Complex;
    fn neg(self) -> Self::Output {
        Complex{ real: -self.real, imag: -self.imag }
    }
}

impl ops::Sub<Complex> for Complex {
    type Output = Complex;
    fn sub(self, rhs: Complex) -> Self::Output {
        self + -rhs
    }
}
impl ops::Sub<f32> for Complex {
    type Output = Complex;
    fn sub(self, rhs: f32) -> Self::Output {
        self + -rhs
    }
}
impl ops::Sub<Complex> for f32 {
    type Output = Complex;
    fn sub(self, rhs: Complex) -> Self::Output {
        self + -rhs
    }
}

impl ops::Div<Complex> for Complex {
    type Output = Complex;
    fn div(self, rhs: Complex) -> Self::Output {
        self*(1f32/rhs)
    }
}
impl ops::Div<f32> for Complex {
    type Output = Complex;
    fn div(self, rhs: f32) -> Self::Output {
        Complex{ real: self.real/rhs, imag: self.imag/rhs }
    }
}
impl ops::Div<Complex> for f32 {
    type Output = Complex;
    fn div(self, rhs: Complex) -> Self::Output {
        rhs.conj()*self/rhs.mag_sq()
    }
}

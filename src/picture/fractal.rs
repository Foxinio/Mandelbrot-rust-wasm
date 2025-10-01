use crate::picture::complex::Complex;
use crate::picture::picture::Picture;
use crate::picture::pixel::Pixel;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Debug)]
pub struct Bounds {
    pub upper_left: Complex,
    pub width: f32,
    pub height: f32,
}

#[wasm_bindgen]
impl Bounds {
    pub fn new(upper_left: Complex, width: f32, height: f32) -> Bounds {
        Bounds {
            upper_left,
            width,
            height,
        }
    }
}

fn wiki_coloring(i: i32, c: Complex) -> Option<Pixel> {
    if c.mag() > 1000f32 {
        #[allow(unused_variables)]
        let map2 = |i: i32| match i {
            0..=1 => Pixel::BLACK,
            2..=4 => Pixel::from_html(0x001575),
            5..=8 => Pixel::from_html(0x3555E9),
            9..=16 => Pixel::from_html(0x869CFF),
            _ => Pixel::BLACK,
        };

        let map = |i: i32| match i % 16 {
            0 => Pixel::new(66, 30, 15),
            1 => Pixel::new(25, 7, 26),
            2 => Pixel::new(9, 1, 47),
            3 => Pixel::new(4, 4, 73),
            4 => Pixel::new(0, 7, 100),
            5 => Pixel::new(12, 44, 138),
            6 => Pixel::new(24, 82, 177),
            7 => Pixel::new(57, 125, 209),
            8 => Pixel::new(134, 181, 229),
            9 => Pixel::new(211, 236, 248),
            10 => Pixel::new(241, 233, 191),
            11 => Pixel::new(248, 201, 95),
            12 => Pixel::new(255, 170, 0),
            13 => Pixel::new(204, 128, 0),
            14 => Pixel::new(153, 87, 0),
            15 => Pixel::new(106, 52, 3),
            _ => Pixel::WHITE,
        };
        let log_zn = c.mag().log2();
        let nu = (log_zn / 2f32.log2()).log2() / 2f32.log2();
        let iter = (i as f32) + 1f32 - nu;
        let color1 = map(iter.floor() as i32);
        let color2 = map(iter.floor() as i32 + 1);
        Some(Pixel::lerp(&color1, &color2, iter.rem_euclid(1.0f32)))
    } else if i > 255 {
        Some(Pixel::WHITE)

    } else {
        None
    }
}

#[wasm_bindgen]
pub fn generate_mandelbrot(bounds: Bounds, width: usize, height: usize) -> Picture {
    FractalGen::generate_fractal(bounds, (width, height), mandelbrot_iter, wiki_coloring)
}

struct FractalGen {
    bounds: Bounds,
    resolution: (usize, usize),
    frc_iter: fn(Complex, Complex) -> Complex,
    color_map: fn(i32, Complex) -> Option<Pixel>,
}
impl FractalGen {
    fn inv_lerp(upper: usize, by: usize) -> f32 {
        by as f32 / upper as f32
    }

    fn lerp(lower: f32, upper: f32, by: f32) -> f32 {
        (1.0f32 - by) * lower + by * upper
    }

    fn get_position(&self, px: usize, py: usize) -> Complex {
        Complex {
            real: Self::lerp(
                self.bounds.upper_left.real,
                self.bounds.upper_left.real + self.bounds.width,
                Self::inv_lerp(self.resolution.0, px),
            ),
            imag: Self::lerp(
                self.bounds.upper_left.imag,
                self.bounds.upper_left.imag - self.bounds.height,
                Self::inv_lerp(self.resolution.1, py),
            ),
        }
    }

    fn generator(&self, px: usize, py: usize) -> Pixel {
        let position = self.get_position(px, py);
        let mut acc = Complex::ZERO;
        let mut i = 0;
        let iter = &self.frc_iter;
        let color = &self.color_map;
        while acc.mag() < 10000.0f32 && i < 256 {
            match color(i, acc) {
                Some(c) => return c,
                None => {
                    acc = iter(acc, position);
                    i += 1;
                }
            }
        }
        Pixel::BLACK
    }

    pub fn generate_fractal(
        bounds: Bounds,
        resolution: (usize, usize),
        frc_iter: fn(Complex, Complex) -> Complex,
        color_map: fn(i32, Complex) -> Option<Pixel>,
    ) -> Picture {
        let operator: Self = Self {
            bounds,
            resolution,
            frc_iter,
            color_map,
        };
        Picture::generate(operator.resolution.0, operator.resolution.1, |px, py| {
            operator.generator(px, py)
        })
    }
}

pub fn mandelbrot_iter(acc: Complex, position: Complex) -> Complex {
    acc * acc + position
}

pub fn default_coloring(i: i32, position: Complex) -> Option<Pixel> {
    if position.mag() > 100f32 {
        return match i {
            0..=1 => Some(Pixel::BLACK),
            2..=4 => Some(Pixel::from_html(0x001575)),
            5..=8 => Some(Pixel::from_html(0x3555E9)),
            9..=16 => Some(Pixel::from_html(0x869CFF)),
            _ => Some(Pixel::BLACK),
        };
    } else if i >= 16 {
        return Some(Pixel::WHITE);
    } else {
        return None;
    }
}

use crate::picture::pixel::Pixel;
use wasm_bindgen::prelude::*;
use js_sys::Uint8ClampedArray;

#[wasm_bindgen]
pub struct Picture {
    buffer: Vec<Pixel>,
    #[allow(dead_code)]
    width: usize,
    #[allow(dead_code)]
    height: usize,
}

#[wasm_bindgen]
impl Picture {
    pub fn get_array(&self) -> Uint8ClampedArray {
        let content: Vec<u8> = self
            .buffer
            .iter()
            .fold(Vec::new(), |mut a, p: &Pixel| -> Vec<u8> {
                let mut f: Vec<u8> = p.into_u8_slice().to_vec();
                a.append(&mut f);
                a
            });
        Uint8ClampedArray::from(content.as_slice())
    }
}

impl Picture {
    pub fn new(width: usize, height: usize) -> Picture {
        let buffer = vec![Pixel::WHITE; width * height];
        println!("buffer len: {}\n", buffer.len());
        Picture {
            buffer,
            width,
            height,
        }
    }

    pub fn generate<F>(width: usize, height: usize, generator: F) -> Picture
    where
        F: Fn(usize, usize) -> Pixel,
    {
        println!("Generating Image");
        let gen = generator;
        let buffer = (0..width*height)
            .into_iter()
            .map(|i| {
                gen(i % width, i / width)
            })
            .collect::<Vec<Pixel>>();
        Picture {
            buffer,
            width,
            height,
        }
    }

}

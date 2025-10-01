use std::fmt;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Copy, Clone, Debug)]
pub struct Pixel {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

//#[wasm_bindgen]
//extern "C" {
//    fn log(text: &str);
//}

impl Pixel {
    pub fn from_html(code: u32) -> Pixel {
        let mut code = code;
        if code > 0xFFFFFF {
            panic!("given color code is beyond range");
        }
        let blue = code as u8;
        code = code >> 8;
        let green = code as u8;
        code = code >> 8;
        let red = code as u8;
        Pixel {
            red,
            green,
            blue,
            alpha: 255,
        }
    }

    pub fn new(red: u8, green: u8, blue: u8) -> Pixel {
        Pixel {
            red,
            green,
            blue,
            alpha: 255,
        }
    }

    pub fn into_u8_slice(&self) -> [u8; 4] {
        [self.red, self.green, self.blue, self.alpha]
    }

    pub fn lerp(p1: &Pixel, p2: &Pixel, by: f32) -> Pixel {
        fn lerp(lower: u8, upper: u8, by: f32) -> u8 {
            ((1.0f32 - by) * (lower as f32) + by * (upper as f32)) as u8
        }
        let result = Pixel {
            red: lerp(p1.red, p2.red, by),
            green: lerp(p1.green, p2.green, by),
            blue: lerp(p1.blue, p2.blue, by),
            alpha: lerp(p1.alpha, p2.alpha, by),
        };
//        static mut I: i32 = 0;
//        unsafe {
//            if I < 50 {
//                format!("lerp({p1}, {p2}, {by}) = {result}").as_str());
//                I += 1;
//            }
//        }
        result
    }

    pub const BLACK: Pixel = Pixel {
        red: 0x00,
        green: 0x00,
        blue: 0x00,
        alpha: 255,
    };
    pub const RED: Pixel = Pixel {
        red: 0xFF,
        green: 0x00,
        blue: 0x00,
        alpha: 255,
    };
    pub const GREEN: Pixel = Pixel {
        red: 0x00,
        green: 0xFF,
        blue: 0x00,
        alpha: 255,
    };
    pub const BLUE: Pixel = Pixel {
        red: 0x00,
        green: 0x00,
        blue: 0xFF,
        alpha: 255,
    };
    pub const YELLOW: Pixel = Pixel {
        red: 0xFF,
        green: 0xFF,
        blue: 0x00,
        alpha: 255,
    };
    pub const MAGENTA: Pixel = Pixel {
        red: 0xFF,
        green: 0x00,
        blue: 0xFF,
        alpha: 255,
    };
    pub const CYAN: Pixel = Pixel {
        red: 0x00,
        green: 0xFF,
        blue: 0xFF,
        alpha: 255,
    };
    pub const WHITE: Pixel = Pixel {
        red: 0xFF,
        green: 0xFF,
        blue: 0xFF,
        alpha: 255,
    };
}

impl fmt::Display for Pixel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{{{}, {}, {}, {}}}",
            self.red, self.green, self.blue, self.alpha
        )
    }
}

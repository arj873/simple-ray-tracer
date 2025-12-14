use std::sync::Arc;

use crate::perlin::Perlin;
use crate::vec3::{Color, Point3};

pub trait Texture: Send + Sync {
    fn value(&self, u: f64, v: f64, p: &Point3) -> Color;
}

pub struct SolidColor {
    albedo: Color,
}

impl SolidColor {
    pub fn new(albedo: Color) -> Self {
        Self { albedo }
    }

    pub fn new_rgb(red: f64, green: f64, blue: f64) -> Self {
        Self {
            albedo: Color::new(red, green, blue),
        }
    }
}

impl Texture for SolidColor {
    fn value(&self, _u: f64, _v: f64, _p: &Point3) -> Color {
        self.albedo
    }
}

pub struct CheckerTexture {
    inv_scale: f64,
    even: Arc<dyn Texture>,
    odd: Arc<dyn Texture>,
}

impl CheckerTexture {
    pub fn new(scale: f64, even: Arc<dyn Texture>, odd: Arc<dyn Texture>) -> Self {
        Self {
            inv_scale: 1.0 / scale,
            even,
            odd,
        }
    }

    pub fn new_colors(scale: f64, c1: Color, c2: Color) -> Self {
        Self {
            inv_scale: 1.0 / scale,
            even: Arc::new(SolidColor::new(c1)),
            odd: Arc::new(SolidColor::new(c2)),
        }
    }
}

impl Texture for CheckerTexture {
    fn value(&self, u: f64, v: f64, p: &Point3) -> Color {
        let x_integer = (self.inv_scale * p.x()).floor() as i32;
        let y_integer = (self.inv_scale * p.y()).floor() as i32;
        let z_integer = (self.inv_scale * p.z()).floor() as i32;

        let is_even = (x_integer + y_integer + z_integer) % 2 == 0;

        if is_even {
            self.even.value(u, v, p)
        } else {
            self.odd.value(u, v, p)
        }
    }
}

pub struct ImageTexture {
    image_data: Vec<u8>,
    width: u32,
    height: u32,
}

impl ImageTexture {
    pub fn new(filename: &str) -> Self {
        match image::open(filename) {
            Ok(img) => {
                let rgb_image = img.to_rgb8();
                let width = rgb_image.width();
                let height = rgb_image.height();
                let image_data = rgb_image.into_raw();
                // eprintln!("{}x{}", width, height);
                Self {
                    image_data,
                    width,
                    height,
                }
            }
            Err(e) => {
                eprintln!("No image file");
                Self {
                    image_data: Vec::new(),
                    width: 0,
                    height: 0,
                }
            }
        }
    }

    fn pixel_data(&self, x: u32, y: u32) -> (u8, u8, u8) {
        if self.image_data.is_empty() {
            return (255, 0, 255);
        }

        let x = x.min(self.width.saturating_sub(1));
        let y = y.min(self.height.saturating_sub(1));

        let idx = ((y * self.width + x) * 3) as usize;
        (
            self.image_data[idx],
            self.image_data[idx + 1],
            self.image_data[idx + 2],
        )
    }
}

impl Texture for ImageTexture {
    fn value(&self, u: f64, v: f64, _p: &Point3) -> Color {
        if self.height == 0 {
            eprintln!("No image");
            return Color::new(0.0, 1.0, 1.0);
        }

        let u = u.clamp(0.0, 1.0);
        let v = 1.0 - v.clamp(0.0, 1.0);

        let i = (u * self.width as f64) as u32;
        let j = (v * self.height as f64) as u32;

        let (r, g, b) = self.pixel_data(i, j);

        let color_scale = 1.0 / 255.0;
        Color::new(color_scale * r as f64, color_scale * g as f64, color_scale * b as f64)
    }
}

pub struct NoiseTexture {
    noise: Perlin,
    scale: f64,
    albedo: Color,
}

impl NoiseTexture {
    pub fn new(scale: f64, albedo: Color) -> Self {
        Self {
            noise: Perlin::new(),
            scale,
            albedo,
        }
    }
}

impl Texture for NoiseTexture {
    fn value(&self, _u: f64, _v: f64, p: &Point3) -> Color {
        self.albedo * (1.0 + (self.scale * p.z() + 10.0 * self.noise.turb(p, 7)).sin())
    }
}

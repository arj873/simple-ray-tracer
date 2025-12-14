use std::io::Write;
use std::sync::Arc;

use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::ray::Ray;
use rand::Rng;
use crate::vec3::{cross, random_in_unit_disk, Point3, Vec3};

pub type Color = Vec3;

pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: i32,
    pub samples_per_pixel: i32,
    pub max_depth: i32,
    pub vfov: f64,
    pub lookfrom: Point3,
    pub lookat: Point3,
    pub vup: Vec3,
    pub defocus_angle: f64,
    pub focus_dist: f64,
    pub background: Color,
    pub min_samples: i32,
    pub adaptive_threshold: f64,

    image_height: i32,
    pixel_samples_scale: f64,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
    defocus_disk_u: Vec3,
    defocus_disk_v: Vec3,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            aspect_ratio: 1.0,
            image_width: 100,
            samples_per_pixel: 10,
            max_depth: 10,
            vfov: 90.0,
            lookfrom: Point3::new(0.0, 0.0, 0.0),
            lookat: Point3::new(0.0, 0.0, -1.0),
            vup: Vec3::new(0.0, 1.0, 0.0),
            defocus_angle: 0.0,
            focus_dist: 10.0,
            background: Color::new(0.7, 0.8, 1.0),
            min_samples: 10,
            adaptive_threshold: 0.01,
            image_height: 0,
            pixel_samples_scale: 0.0,
            center: Point3::default(),
            pixel00_loc: Point3::default(),
            pixel_delta_u: Vec3::default(),
            pixel_delta_v: Vec3::default(),
            u: Vec3::default(),
            v: Vec3::default(),
            w: Vec3::default(),
            defocus_disk_u: Vec3::default(),
            defocus_disk_v: Vec3::default(),
        }
    }

    pub async fn render<W: Hittable + Sync + Send + 'static>(&mut self, world: Arc<W>) {
        self.initialize();

        let num_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);

        let rows_per_thread = (self.image_height as usize + num_threads - 1) / num_threads;

        let mut handles = Vec::new();

        let height = self.image_height as usize;
        let scanlines_remaining = Arc::new(std::sync::atomic::AtomicUsize::new(height));

        for thread_id in 0..num_threads {
            let start_row = thread_id * rows_per_thread;
            let end_row = ((thread_id + 1) * rows_per_thread).min(self.image_height as usize);

            if start_row >= self.image_height as usize {
                break;
            }

            let world = Arc::clone(&world);
            let image_width = self.image_width;
            let _image_height = self.image_height;
            let samples_per_pixel = self.samples_per_pixel;
            let max_depth = self.max_depth;
            let _pixel_samples_scale = self.pixel_samples_scale;
            let pixel00_loc = self.pixel00_loc;
            let pixel_delta_u = self.pixel_delta_u;
            let pixel_delta_v = self.pixel_delta_v;
            let center = self.center;
            let defocus_angle = self.defocus_angle;
            let defocus_disk_u = self.defocus_disk_u;
            let defocus_disk_v = self.defocus_disk_v;
            let scanlines_remaining = Arc::clone(&scanlines_remaining);
            let background = self.background;
            let min_samples = self.min_samples;
            let adaptive_threshold = self.adaptive_threshold;

            let handle = tokio::task::spawn_blocking(move || {
                let mut rows: Vec<Vec<Color>> = Vec::new();

                for j in start_row..end_row {
                    let mut row: Vec<Color> = Vec::new();
                    for i in 0..image_width {
                        let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                        let mut sum_sq_color = Color::new(0.0, 0.0, 0.0);
                        let mut samples_taken = 0;

                        for _s in 0..samples_per_pixel {
                            let r = get_ray_static(i, j as i32, pixel00_loc, pixel_delta_u, pixel_delta_v, center, defocus_angle, defocus_disk_u, defocus_disk_v);
                            let sample_color = ray_color_static(&r, max_depth, world.as_ref(), background);
                            pixel_color += sample_color;
                            sum_sq_color += sample_color * sample_color;
                            samples_taken += 1;

                            if samples_taken >= min_samples && samples_taken % 10 == 0 {
                                let n = samples_taken as f64;
                                let mean = pixel_color / n;
                                let variance = (sum_sq_color / n) - (mean * mean);
                                
                                let max_variance = variance.x().max(variance.y()).max(variance.z()).max(0.0);
                                let std_dev = max_variance.sqrt();
                                let std_err = std_dev / n.sqrt();

                                if std_err < adaptive_threshold {
                                    break;
                                }
                            }
                        }
                        row.push(pixel_color / samples_taken as f64);
                    }
                    rows.push(row);

                    let remaining = scanlines_remaining.fetch_sub(1, std::sync::atomic::Ordering::Relaxed) - 1;
                    eprint!("\rScanlines remaining: {} ", remaining);

                }

                (start_row, rows)
            });

            handles.push(handle);
        }

        let mut all_rows: Vec<(usize, Vec<Vec<Color>>)> = Vec::new();
        for handle in handles {
            all_rows.push(handle.await.unwrap());
        }

        all_rows.sort_by_key(|(start, _)| *start);

        println!("P3\n{} {}\n255", self.image_width, self.image_height);
        for (_, rows) in all_rows {
            for row in rows {
                for pixel_color in row {
                    write_color(pixel_color);
                }
            }
        }

        eprintln!("\rDone");
    }

    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as i32;
        if self.image_height < 1 {
            self.image_height = 1;
        }

        self.pixel_samples_scale = 1.0 / self.samples_per_pixel as f64;

        self.center = self.lookfrom;

        let theta = self.vfov * std::f64::consts::PI / 180.0;
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * self.focus_dist;
        let viewport_width = viewport_height * (self.image_width as f64 / self.image_height as f64);

        self.w = (self.lookfrom - self.lookat).unit_vector();
        self.u = cross(self.vup, self.w).unit_vector();
        self.v = cross(self.w, self.u);

        let viewport_u = viewport_width * self.u;
        let viewport_v = viewport_height * (-self.v);

        self.pixel_delta_u = viewport_u / self.image_width as f64;
        self.pixel_delta_v = viewport_v / self.image_height as f64;

        let viewport_upper_left = self.center - (self.focus_dist * self.w) - viewport_u / 2.0 - viewport_v / 2.0;
        self.pixel00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);

        let defocus_radius = self.focus_dist * (self.defocus_angle / 2.0 * std::f64::consts::PI / 180.0).tan();
        self.defocus_disk_u = self.u * defocus_radius;
        self.defocus_disk_v = self.v * defocus_radius;
    }

    fn get_ray(&self, i: i32, j: i32) -> Ray {
        let offset = self.sample_square();
        let pixel_sample = self.pixel00_loc + ((i as f64 + offset.x()) * self.pixel_delta_u) + ((j as f64 + offset.y()) * self.pixel_delta_v);

        let ray_origin = if self.defocus_angle <= 0.0 {
            self.center
        } else {
            self.defocus_disk_sample()
        };
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }

    fn defocus_disk_sample(&self) -> Point3 {
        let p = random_in_unit_disk();
        self.center + (p.x() * self.defocus_disk_u) + (p.y() * self.defocus_disk_v)
    }

    fn sample_square(&self) -> Vec3 {
        Vec3::new(rand::rng().random::<f64>() - 0.5, rand::rng().random::<f64>() - 0.5, 0.0)
    }

    fn ray_color(&self, r: &Ray, depth: i32, world: &dyn Hittable) -> Color {
        if depth <= 0 {
            return Color::new(0.0, 0.0, 0.0);
        }

        let mut rec = HitRecord::default();

        if world.hit(r, Interval::new(0.001, f64::INFINITY), &mut rec) {
            let mut scattered = Ray::default();
            let mut attenuation = Color::default();
            if let Some(mat) = &rec.mat {
                if mat.scatter(r, &rec, &mut attenuation, &mut scattered) {
                    return attenuation * self.ray_color(&scattered, depth - 1, world);
                }
            }
            return Color::new(0.0, 0.0, 0.0);
        }

        let unit_direction = r.direction().unit_vector();
        let a = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self::new()
    }
}

fn get_ray_static(
    i: i32,
    j: i32,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    center: Point3,
    defocus_angle: f64,
    defocus_disk_u: Vec3,
    defocus_disk_v: Vec3,
) -> Ray {
    let offset = Vec3::new(rand::rng().random::<f64>() - 0.5, rand::rng().random::<f64>() - 0.5, 0.0);
    let pixel_sample = pixel00_loc
        + ((i as f64 + offset.x()) * pixel_delta_u)
+ ((j as f64 + offset.y()) * pixel_delta_v);

    let ray_origin = if defocus_angle <= 0.0 {
        center
    } else {
        let p = random_in_unit_disk();
        center + (p.x() * defocus_disk_u) + (p.y() * defocus_disk_v)
    };
    let ray_direction = pixel_sample - ray_origin;

    Ray::new(ray_origin, ray_direction)
}

fn ray_color_static(r: &Ray, depth: i32, world: &dyn Hittable, background: Color) -> Color {
    if depth <= 0 {
        return Color::new(0.0, 0.0, 0.0);
    }

    let mut rec = HitRecord::default();

    if !world.hit(r, Interval::new(0.001, f64::INFINITY), &mut rec) {
        return background;
    }

    let mut scattered = Ray::default();
    let mut attenuation = Color::default();

    let color_from_emission = if let Some(mat) = &rec.mat {
        mat.emitted(rec.u, rec.v, &rec.p)
    } else {
        Color::new(0.0, 0.0, 0.0)
    };

    if let Some(mat) = &rec.mat {
        if !mat.scatter(r, &rec, &mut attenuation, &mut scattered) {
            return color_from_emission;
        }
        let color_from_scatter = attenuation * ray_color_static(&scattered, depth - 1, world, background);
        return color_from_emission + color_from_scatter;
    }

    color_from_emission
}

fn linear_to_gamma(linear_component: f64) -> f64 {
    if linear_component > 0.0 {
        linear_component.sqrt()
    } else {
        0.0
    }
}

fn write_color(pixel_color: Color) {
    let mut r = pixel_color.x();
    let mut g = pixel_color.y();
    let mut b = pixel_color.z();

    r = linear_to_gamma(r);
    g = linear_to_gamma(g);
    b = linear_to_gamma(b);

    let intensity = Interval::new(0.000, 0.999);
    let rbyte = (256.0 * intensity.clamp(r)) as i32;
    let gbyte = (256.0 * intensity.clamp(g)) as i32;
    let bbyte = (256.0 * intensity.clamp(b)) as i32;

    println!("{} {} {}", rbyte, gbyte, bbyte);
}

mod aabb;
mod bvh;
mod camera;
mod hittable;
mod hittable_list;
mod instance;
mod interval;
mod material;
mod ray;

mod sphere;
mod perlin;
mod texture;
mod triangle;
mod vec3;

use std::sync::Arc;

use bvh::BvhNode;
use camera::Camera;
use hittable_list::HittableList;
use instance::{Translate, RotateY};
use material::{Dielectric, DiffuseLight, Lambertian, Metal};
use rand::Rng;
use sphere::Sphere;
use texture::CheckerTexture;
use texture::ImageTexture;
use texture::NoiseTexture;
use triangle::Triangle;
use vec3::{Color, Point3, Vec3};

#[tokio::main]
async fn main() {
    let mut world = HittableList::new();

    let checker = Arc::new(CheckerTexture::new_colors(
        0.5,
        Color::new(0.1, 0.1, 0.1),
        Color::new(0.9, 0.9, 0.9),
    ));
    let ground_material = Arc::new(Lambertian::new_texture(checker));
    world.add(Arc::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    let glass = Arc::new(Dielectric::new(1.5));
    world.add(Arc::new(Sphere::new(
        Point3::new(0.0, 1.0, 0.0),
        1.0,
        glass.clone(),
    )));
    world.add(Arc::new(Sphere::new(
        Point3::new(0.0, 1.0, 0.0),
        0.8,
        glass.clone(),
    )));

    let earth_texture = Arc::new(ImageTexture::new(
        "/home/blop/Desktop/classes/computer_graphics/renderer/earthmap.jpg",
    ));
    let earth_surface = Arc::new(Lambertian::new_texture(earth_texture));
    world.add(Arc::new(Sphere::new(
        Point3::new(-4.0, 1.0, 0.0),
        1.0,
        earth_surface,
    )));

    let metal_gold = Arc::new(Metal::new(Color::new(0.8, 0.6, 0.2), 0.0));
    world.add(Arc::new(Sphere::new(
        Point3::new(4.0, 1.0, 0.0),
        1.0,
        metal_gold,
    )));

    let perlin_texture = Arc::new(NoiseTexture::new(4.0, Color::new(0.8, 0.8, 0.9)));
    let perlin_material = Arc::new(Lambertian::new_texture(perlin_texture));
    world.add(Arc::new(Sphere::new(
        Point3::new(-2.0, 1.0, -3.0),
        1.0,
        perlin_material.clone(),
    )));

    let metal_fuzzy = Arc::new(Metal::new(Color::new(0.7, 0.7, 0.8), 0.3));
    world.add(Arc::new(Sphere::new(
        Point3::new(2.0, 1.0, -3.0),
        1.0,
        metal_fuzzy,
    )));

    let light = Arc::new(DiffuseLight::new_color(Color::new(8.0, 8.0, 6.0)));
    world.add(Arc::new(Sphere::new(
        Point3::new(0.0, 4.0, 2.0),
        0.8,
        light.clone(),
    )));

    let t_top = Point3::new(6.0, 2.5, -1.0);
    let t_front = Point3::new(5.2, 0.5, 0.0);
    let t_left = Point3::new(6.8, 0.5, 0.0);
    let t_back = Point3::new(6.0, 0.5, -1.5);

    world.add(Arc::new(Triangle::new(t_top, t_front, t_left, Arc::new(Lambertian::new(Color::new(0.9, 0.1, 0.1))))));
    world.add(Arc::new(Triangle::new(t_top, t_left, t_back, Arc::new(Lambertian::new(Color::new(0.1, 0.9, 0.1))))));
    world.add(Arc::new(Triangle::new(t_top, t_back, t_front, Arc::new(Lambertian::new(Color::new(0.1, 0.1, 0.9))))));
    world.add(Arc::new(Triangle::new(t_front, t_back, t_left, Arc::new(Metal::new(Color::new(0.9, 0.9, 0.1), 0.1)))));

    let instance_mat = Arc::new(Lambertian::new(Color::new(0.9, 0.4, 0.7)));
    let base_sphere = Arc::new(Sphere::new(Point3::new(0.0, 0.0, 0.0), 0.4, instance_mat));

    let translated1 = Arc::new(Translate::new(base_sphere.clone(), Vec3::new(-6.0, 0.4, 2.0)));
    world.add(translated1);

    let translated2 = Arc::new(Translate::new(base_sphere.clone(), Vec3::new(-5.0, 0.4, 2.0)));
    world.add(translated2);

    let translated3 = Arc::new(Translate::new(base_sphere.clone(), Vec3::new(-4.0, 0.4, 2.0)));
    world.add(translated3);

    let rotated_base = Arc::new(Sphere::new(Point3::new(0.0, 0.0, 0.0), 0.5, perlin_material));
    let rotated = Arc::new(RotateY::new(rotated_base, 45.0));
    let rotated_translated = Arc::new(Translate::new(rotated, Vec3::new(-6.0, 0.5, -2.0)));
    world.add(rotated_translated);

    for a in -3..3 {
        for b in -3..3 {
            let choose_mat = rand::rng().random::<f64>();
            let center = Point3::new(
                a as f64 * 1.5 + 0.7 * rand::rng().random::<f64>(),
                0.2,
                b as f64 * 1.5 + 4.0 + 0.7 * rand::rng().random::<f64>(),
            );

            if choose_mat < 0.5 {
                let albedo = Vec3::random() * Vec3::random();
                let sphere_material = Arc::new(Lambertian::new(albedo));
                world.add(Arc::new(Sphere::new(center, 0.2, sphere_material)));
            } else if choose_mat < 0.8 {
                let albedo = Vec3::random_range(0.5, 1.0);
                let fuzz = rand::rng().random_range(0.0..0.3);
                let sphere_material = Arc::new(Metal::new(albedo, fuzz));
                world.add(Arc::new(Sphere::new(center, 0.2, sphere_material)));
            } else {
                let sphere_material = Arc::new(Dielectric::new(1.5));
                world.add(Arc::new(Sphere::new(center, 0.2, sphere_material)));
            }
        }
    }

    let bvh = BvhNode::from_list(&mut world.objects);

    let mut cam = Camera::new();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 1200;
    cam.samples_per_pixel = 100;
    cam.max_depth = 50;

    cam.vfov = 25.0;
    cam.lookfrom = Point3::new(13.0, 3.0, 6.0);
    cam.lookat = Point3::new(0.0, 1.0, 0.0);
    cam.vup = Vec3::new(0.0, 1.0, 0.0);

    cam.defocus_angle = 0.4;
    cam.focus_dist = 13.0;

    cam.background = Color::new(0.7, 0.8, 1.0);

    cam.render(Arc::new(bvh)).await;
}

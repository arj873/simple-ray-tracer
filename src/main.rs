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
        0.32,
        Color::new(0.2, 0.3, 0.1),
        Color::new(0.9, 0.9, 0.9),
    ));
    let ground_material = Arc::new(Lambertian::new_texture(checker.clone()));
    world.add(Arc::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = rand::rng().random::<f64>();
            let center = Point3::new(a as f64 + 0.9 * rand::rng().random::<f64>(), 0.2, b as f64 + 0.9 * rand::rng().random::<f64>());

            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {

                if choose_mat < 0.8 {
                    let albedo = Vec3::random() * Vec3::random();
                    let sphere_material = Arc::new(Lambertian::new(albedo));
                    let sphere = Arc::new(Sphere::new(Point3::new(0.0, 0.0, 0.0), 0.2, sphere_material));
                    world.add(Arc::new(Translate::new(sphere, center)));
                } else if choose_mat < 0.95 {
                    let albedo = Vec3::random_range(0.5, 1.0);
                    let fuzz = rand::rng().random_range(0.0..0.5);
                    let sphere_material = Arc::new(Metal::new(albedo, fuzz));
                    let sphere = Arc::new(Sphere::new(Point3::new(0.0, 0.0, 0.0), 0.2, sphere_material));
                    world.add(Arc::new(Translate::new(sphere, center)));
                } else {
                    let sphere_material = Arc::new(Dielectric::new(1.5));
                    let sphere = Arc::new(Sphere::new(Point3::new(0.0, 0.0, 0.0), 0.2, sphere_material));
                    world.add(Arc::new(Translate::new(sphere, center)));
                }
            }
        }
    }

    let earth_texture = Arc::new(ImageTexture::new("/home/blop/Desktop/classes/computer_graphics/renderer/earthmap.jpg"));
    let earth_surface = Arc::new(Lambertian::new_texture(earth_texture));
    world.add(Arc::new(Sphere::new(
        Point3::new(4.0, 1.0, 0.0),
        1.0,
        earth_surface,
    )));

    let material1 = Arc::new(Dielectric::new(1.5));
    world.add(Arc::new(Sphere::new(
        Point3::new(0.0, 1.0, 0.0),
        1.0,
        material1,
    )));

    let material2 = Arc::new(Lambertian::new(Vec3::new(0.4, 0.2, 0.1)));
    world.add(Arc::new(Sphere::new(
        Point3::new(-4.0, 1.0, 0.0),
        1.0,
        material2,
    )));

     let material3 = Arc::new(Lambertian::new_texture(checker));
    world.add(Arc::new(Sphere::new(
        Point3::new(4.0, 1.0, 0.0),
        1.0,
        material3.clone(),
    )));

    world.add(Arc::new(Triangle::new(
        Point3::new(4.0, 1.0, 0.0),
        Point3::new(4.0, 2.0, 0.0),
        Point3::new(4.0, 0.0, 2.0),
        material3,
    )));

    let light = Arc::new(DiffuseLight::new_color(Color::new(4.0, 4.0, 4.0)));
    world.add(Arc::new(Sphere::new(
        Point3::new(1.0, 3.0, 2.0),
        1.0,
        light,
    )));

    let perlin_texture = Arc::new(NoiseTexture::new(1.0, Color::new(1.0, 0.0, 0.0)));
    let perlin_material = Arc::new(Lambertian::new_texture(perlin_texture));
    world.add(Arc::new(Sphere::new(
        Point3::new(-2.0, 1.0, 2.0),
        1.0,
        perlin_material.clone(),
    )));

    let base_sphere = Arc::new(Sphere::new(
        Point3::new(0.0, 0.0, 0.0),
        0.5,
        perlin_material,
    ));
    let rotated = Arc::new(RotateY::new(base_sphere, 45.0));
    let translated = Arc::new(Translate::new(rotated, Vec3::new(6.0, 0.5, -2.0)));
    world.add(translated);

    let bvh = BvhNode::from_list(&mut world.objects);

    let mut cam = Camera::new();
    cam.aspect_ratio = 16.0 / 9.0;
    cam.image_width = 400;
    cam.samples_per_pixel = 10;
    cam.max_depth = 3;

    cam.vfov = 20.0;
    cam.lookfrom = Point3::new(13.0, 2.0, 3.0);
    cam.lookat = Point3::new(0.0, 0.0, 0.0);
    cam.vup = Vec3::new(0.0, 1.0, 0.0);

    cam.defocus_angle = 0.6;
    cam.focus_dist = 10.0;

    cam.render(Arc::new(bvh)).await;
}

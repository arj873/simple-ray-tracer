use std::sync::Arc;

use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

pub struct Translate {
    object: Arc<dyn Hittable>,
    offset: Vec3,
    bbox: Aabb,
}

impl Translate {
    pub fn new(object: Arc<dyn Hittable>, offset: Vec3) -> Self {
        let bbox = object.bounding_box();
        let bbox = Aabb::new_points(
            Point3::new(bbox.x.min + offset.x(), bbox.y.min + offset.y(), bbox.z.min + offset.z()),
            Point3::new(bbox.x.max + offset.x(), bbox.y.max + offset.y(), bbox.z.max + offset.z()),
        );
        Self { object, offset, bbox }
    }
}

impl Hittable for Translate {
    fn hit(&self, r: &Ray, ray_t: Interval, rec: &mut HitRecord) -> bool {
        let offset_ray = Ray::new(r.origin() - self.offset, r.direction());

        if !self.object.hit(&offset_ray, ray_t, rec) {
            return false;
        }

        rec.p = rec.p + self.offset;
        true
    }

    fn bounding_box(&self) -> Aabb {
        self.bbox
    }
}

pub struct RotateY {
    object: Arc<dyn Hittable>,
    sin_theta: f64,
    cos_theta: f64,
    bbox: Aabb,
}

impl RotateY {
    pub fn new(object: Arc<dyn Hittable>, angle: f64) -> Self {
        let radians = angle.to_radians();
        let sin_theta = radians.sin();
        let cos_theta = radians.cos();

        let bbox = object.bounding_box();

        let mut min = Point3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut max = Point3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

        for i in 0..2 {
            for j in 0..2 {
                for k in 0..2 {
                    let x = i as f64 * bbox.x.max + (1 - i) as f64 * bbox.x.min;
                    let y = j as f64 * bbox.y.max + (1 - j) as f64 * bbox.y.min;
                    let z = k as f64 * bbox.z.max + (1 - k) as f64 * bbox.z.min;

                    let new_x = cos_theta * x + sin_theta * z;
                    let new_z = -sin_theta * x + cos_theta * z;

                    let tester = Vec3::new(new_x, y, new_z);

                    for c in 0..3 {
                        min[c] = min[c].min(tester[c]);
                        max[c] = max[c].max(tester[c]);
                    }
                }
            }
        }

        let bbox = Aabb::new_points(min, max);

        Self {
            object,
            sin_theta,
            cos_theta,
            bbox,
        }
    }
}

impl Hittable for RotateY {
    fn hit(&self, r: &Ray, ray_t: Interval, rec: &mut HitRecord) -> bool {
        let origin = Point3::new(self.cos_theta * r.origin().x() - self.sin_theta * r.origin().z(), r.origin().y(), self.sin_theta * r.origin().x() + self.cos_theta * r.origin().z());
        let direction = Vec3::new(self.cos_theta * r.direction().x() - self.sin_theta * r.direction().z(), r.direction().y(), self.sin_theta * r.direction().x() + self.cos_theta * r.direction().z());

        let rotated_ray = Ray::new(origin, direction);

        if !self.object.hit(&rotated_ray, ray_t, rec) {
            return false;
        }

        let p = Point3::new(self.cos_theta * rec.p.x() + self.sin_theta * rec.p.z(), rec.p.y(), -self.sin_theta * rec.p.x() + self.cos_theta * rec.p.z());
        let normal = Vec3::new(self.cos_theta * rec.normal.x() + self.sin_theta * rec.normal.z(), rec.normal.y(), -self.sin_theta * rec.normal.x() + self.cos_theta * rec.normal.z());

        rec.p = p;
        rec.normal = normal;

        true
    }

    fn bounding_box(&self) -> Aabb {
        self.bbox
    }
}

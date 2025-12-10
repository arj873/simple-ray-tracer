use std::sync::Arc;

use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{cross, dot, Point3, Vec3};

pub struct Triangle {
    q: Point3,
    u: Vec3,
    v: Vec3,
    mat: Arc<dyn Material>,
    normal: Vec3,
    bbox: Aabb,
}

impl Triangle {
    pub fn new(v0: Point3, v1: Point3, v2: Point3, mat: Arc<dyn Material>) -> Self {
        let q = v0;
        let u = v1 - v0;
        let v = v2 - v0;

        let n = cross(u, v);
        let normal = n.unit_vector();

        let bbox = Aabb::new_points(v0, v1);
        let bbox = Aabb::new_merged(bbox, Aabb::new_points(v1, v2));

        Self {
            q,
            u,
            v,
            mat,
            normal,
            bbox,
        }
    }
}

impl Hittable for Triangle {
    fn hit(&self, r: &Ray, ray_t: Interval, rec: &mut HitRecord) -> bool {
        let pvec = cross(r.direction(), self.v);
        let det = dot(self.u, pvec);

        // if det is near zero, ray lies in plane of triangle or is parallel to it
        if det.abs() < 1e-8 {
            return false;
        }

        let inv_det = 1.0 / det;
        let tvec = r.origin() - self.q;
        let u = dot(tvec, pvec) * inv_det;

        if u < 0.0 || u > 1.0 {
            return false;
        }

        let qvec = cross(tvec, self.u);
        let v = dot(r.direction(), qvec) * inv_det;

        if v < 0.0 || u + v > 1.0 {
            return false;
        }

        let t = dot(self.v, qvec) * inv_det;

        if !ray_t.contains(t) {
            return false;
        }

        rec.t = t;
        rec.p = r.at(t);
        rec.set_face_normal(r, self.normal);
        rec.mat = Some(Arc::clone(&self.mat));
        rec.u = u;
        rec.v = v;

        true
    }

    fn bounding_box(&self) -> Aabb {
        self.bbox
    }
}

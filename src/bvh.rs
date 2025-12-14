use std::cmp::Ordering;
use std::sync::Arc;

use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::ray::Ray;
use rand::Rng;

pub struct BvhNode {
    left: Arc<dyn Hittable>,
    right: Arc<dyn Hittable>,
    bbox: Aabb,
}

impl BvhNode {
    pub fn new(objects: &mut [Arc<dyn Hittable>]) -> Self {
        let axis = rand::rng().random_range(0..=2) as usize;

        let comparator = |a: &Arc<dyn Hittable>, b: &Arc<dyn Hittable>| -> Ordering {
            let a_min = a.bounding_box().axis(axis).min;
            let b_min = b.bounding_box().axis(axis).min;
            a_min.partial_cmp(&b_min).unwrap_or(Ordering::Equal)
        };

        let (left, right): (Arc<dyn Hittable>, Arc<dyn Hittable>) = match objects.len() {
            1 => (objects[0].clone(), objects[0].clone()),
            2 => {
                if comparator(&objects[0], &objects[1]) == Ordering::Less {
                    (objects[0].clone(), objects[1].clone())
                } else {
                    (objects[1].clone(), objects[0].clone())
                }
            }
            _ => {
                objects.sort_by(comparator);
                let mid = objects.len() / 2;
                let (left_slice, right_slice) = objects.split_at_mut(mid);
                (
                    Arc::new(BvhNode::new(left_slice)),
                    Arc::new(BvhNode::new(right_slice)),
                )
            }
        };

        let bbox = Aabb::new_merged(left.bounding_box(), right.bounding_box());

        Self { left, right, bbox }
    }

    pub fn from_list(list: &mut Vec<Arc<dyn Hittable>>) -> Self {
        Self::new(list.as_mut_slice())
    }
}

impl Hittable for BvhNode {
    fn hit(&self, r: &Ray, ray_t: Interval, rec: &mut HitRecord) -> bool {
        if !self.bbox.hit(r, ray_t) {
            return false;
        }

        let hit_left = self.left.hit(r, ray_t, rec);
        let hit_right = self.right.hit(
            r,
            Interval::new(ray_t.min, if hit_left { rec.t } else { ray_t.max }),
            rec,
        );

        hit_left || hit_right
    }

    fn bounding_box(&self) -> Aabb {
        self.bbox
    }
}

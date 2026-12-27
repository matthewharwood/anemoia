//! Renderer-independent spatial events in metres. Contains no input, story or
//! animation logic. Each visitor keeps its own latch for each authored volume.
//! Compiled unchanged into the native library and the browser's small WASM kernel.
pub type Point = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Sphere(f32),
    Cylinder { radius: f32, half_height: f32 },
    Box { half: Point, yaw: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volume {
    pub center: Point,
    pub shape: Shape,
    /// How much farther the visitor must go to leave than to enter.
    pub margin: f32,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Events {
    pub entered: bool,
    pub exited: bool,
    pub triggered: bool,
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    pub inside: bool,
    pub fired: bool,
}

impl Volume {
    pub fn valid(&self) -> bool {
        fn positive(v: f32) -> bool {
            v.is_finite() && v > 0.
        }
        self.center.iter().all(|v| v.is_finite())
            && self.margin.is_finite()
            && self.margin >= 0.
            && match self.shape {
                Shape::Sphere(r) => positive(r),
                Shape::Cylinder {
                    radius,
                    half_height,
                } => positive(radius) && positive(half_height),
                Shape::Box { half, yaw } => yaw.is_finite() && half.into_iter().all(positive),
            }
    }
    fn local(&self, p: Point) -> Point {
        let [x, y, z] = std::array::from_fn(|i| p[i] - self.center[i]);
        if let Shape::Box { yaw, .. } = self.shape {
            let (s, c) = yaw.sin_cos();
            [c * x - s * z, y, s * x + c * z]
        } else {
            [x, y, z]
        }
    }
    fn intersects(&self, a: Point, b: Point, margin: f32) -> bool {
        // Clip to the height slab first. Testing horizontal and vertical overlap
        // independently gives false positives when a visitor descends diagonally.
        let mut lo = 0f32;
        let mut hi = 1f32;
        let delta: Point = std::array::from_fn(|i| b[i] - a[i]);
        let mut slab = |axis: usize, half: f32| {
            let d = delta[axis];
            let p = a[axis];
            let r = half + margin;
            if d.abs() <= f32::EPSILON {
                return p.abs() <= r;
            }
            let (u, v) = ((-r - p) / d, (r - p) / d);
            lo = lo.max(u.min(v));
            hi = hi.min(u.max(v));
            lo <= hi
        };
        let (radius, height_factor) = match self.shape {
            Shape::Box { half, .. } => return (0..3).all(|i| slab(i, half[i])),
            Shape::Cylinder {
                radius,
                half_height,
            } => {
                if !slab(1, half_height) {
                    return false;
                }
                (radius, 0.)
            }
            Shape::Sphere(r) => (r, 1.),
        };
        let dot = |p: Point, q: Point| p[0] * q[0] + p[1] * q[1] * height_factor + p[2] * q[2];
        let t = (-dot(a, delta) / dot(delta, delta).max(f32::MIN_POSITIVE)).clamp(lo, hi);
        let nearest = std::array::from_fn(|i| a[i] + delta[i] * t);
        dot(nearest, nearest) <= (radius + margin).powi(2)
    }
}

impl Gate {
    /// Supply the same point twice for a spawn/teleport. A sweep that goes
    /// completely through the gate returns both edges in chronological order.
    /// A cooldown controls eligibility on entry, never fires while standing still.
    pub fn advance(
        &mut self,
        volume: &Volume,
        from: Point,
        to: Point,
        once: bool,
        eligible: bool,
    ) -> Events {
        if !volume.valid() || !from.into_iter().chain(to).all(f32::is_finite) {
            return Events::default();
        }
        let a = volume.local(from);
        let b = volume.local(to);
        let entered = !self.inside && volume.intersects(a, b, 0.);
        let triggered = entered && eligible && !(once && self.fired);
        let exited = (self.inside || entered) && !volume.intersects(b, b, volume.margin);
        self.inside = (self.inside || entered) && !exited;
        self.fired |= triggered;
        Events {
            entered,
            exited,
            triggered,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(shape: Shape) -> Volume {
        Volume {
            center: [0.; 3],
            shape,
            margin: 0.15,
        }
    }
    #[test]
    fn sweep_across_thin_rotated_box_fires_once() {
        let mut gate = Gate::default();
        let shape = v(Shape::Box {
            half: [0.01, 0.75, 3.0],
            yaw: 0.76,
        });
        let a = [-5., 0., 0.];
        let b = [5., 0., 0.];
        assert_eq!(
            gate.advance(&shape, a, b, true, true),
            Events {
                entered: true,
                exited: true,
                triggered: true
            }
        );
        assert!(!gate.inside);
        assert!(!gate.advance(&shape, b, a, true, true).triggered);
        assert!(gate.advance(&shape, a, b, false, true).triggered);
    }
    #[test]
    fn clipping_must_overlap_at_the_same_time() {
        let shape = v(Shape::Cylinder {
            radius: 1.,
            half_height: 0.5,
        });
        let mut gate = Gate::default();
        assert!(
            !gate
                .advance(&shape, [0., 8., 0.], [8., 0., 0.], false, true)
                .entered
        );
        assert!(
            gate.advance(&shape, [0., 4., 0.], [0., -4., 0.], false, true)
                .triggered
        );
    }
    #[test]
    fn jitter_is_not_reentry_and_cooldown_uses_edges() {
        let shape = v(Shape::Sphere(1.));
        let mut gate = Gate::default();
        let mut x = 2.;
        let mut go = |end, ready| {
            let e = gate.advance(&shape, [x, 0., 0.], [end, 0., 0.], false, ready);
            x = end;
            e
        };
        assert!(go(1., true).triggered);
        assert!(!go(1.05, true).exited);
        assert!(!go(0.99, true).entered);
        assert!(go(1.2, true).exited);
        assert!(!go(0., false).triggered);
        assert!(!go(0., true).triggered);
        assert!(go(2., true).exited);
        assert!(go(0., true).triggered);
    }
    #[test]
    fn spawn_reset_and_bad_input() {
        let shape = v(Shape::Sphere(1.));
        let mut gate = Gate::default();
        assert!(!v(Shape::Sphere(f32::NAN)).valid());
        assert!(gate.advance(&shape, [0.; 3], [0.; 3], true, true).triggered);
        assert_eq!(
            gate.advance(&shape, [0.; 3], [f32::NAN; 3], true, true),
            Events::default()
        );
        assert!(gate.inside);
    }
}

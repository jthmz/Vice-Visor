//! Local copy of Joe Martin's E-Moto rig-lab/ride.rs, minus the optional
//! JSON integration. Keep the private runtime independent of the authoring tree.
type V = [f32; 3];
const ZERO: V = [0.; 3];
const X: V = [1., 0., 0.];
const Y: V = [0., 1., 0.];
const Z: V = [0., 0., 1.];

fn add(a: V, b: V) -> V { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
fn mul(v: V, k: f32) -> V { v.map(|t| t*k) }
fn sub(a: V, b: V) -> V { add(a, mul(b, -1.)) }
pub(super) fn dot(a: V, b: V) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn cross([x,y,z]: V, [a,b,c]: V) -> V { [y*c-z*b, z*a-x*c, x*b-y*a] }
fn unit(v: V) -> bool { (dot(v,v)-1.).abs() < 0.0001 }
fn finite(v: V) -> bool { v.iter().all(|x| x.is_finite()) }

#[derive(Clone, Copy)]
pub struct Part {
    pub pivot: V,
    #[cfg(test)]
    pub grounded_offset: V,
    pub radius: Option<f32>,
}

#[derive(Clone, Copy)]
pub struct Parts {
    pub frame: Part,
    pub steering: Part,
    pub front: Part,
    pub rear: Part,
}

#[derive(Clone, Copy)]
pub struct Rig {
    pub schema: u32,
    pub parts: Parts,
    pub steering_axis: V,
}

#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub origin: V,
    pub right: V,
    pub forward: V,
    pub up: V,
    pub scale: f32,
}

impl Placement {
    /// Compose a donor's world placement with fit-axles.cjs's column-major
    /// sourceWorldToDonorWorld. Both local bases use the same glTF convention.
    pub fn calibrated(self, m: [f32;16]) -> Option<Self> {
        if !self.valid() || [m[3],m[7],m[11],m[15]] != [0.,0.,0.,1.] { return None; }
        let x=[m[0],m[1],m[2]];
        let scale=dot(x,x).sqrt();
        if !scale.is_finite() || scale<=0. { return None; }
        let placed=Self {
            origin:self.point([m[12],m[13],m[14]]),
            right:self.direction(mul(x,-1./scale)),
            forward:self.direction(mul([m[8],m[9],m[10]],1./scale)),
            up:self.direction(mul([m[4],m[5],m[6]],1./scale)),
            scale:self.scale*scale,
        };
        placed.valid().then_some(placed)
    }

    /// Maps a point in raw GLB space to its position in the host's world.
    pub fn point(self, local: V) -> V {
        add(self.origin, mul(self.direction(local), self.scale))
    }

    /// Column-major model matrix for raw GLB vertex positions.
    /// The rider's right is local -X. Scale applies only to the basis.
    pub fn column_major(self) -> [f32; 16] {
        let [a,b,c] = mul(self.right, -self.scale);
        let [d,e,f] = mul(self.up, self.scale);
        let [g,h,i] = mul(self.forward, self.scale);
        let [x,y,z] = self.origin;
        [a,b,c,0., d,e,f,0., g,h,i,0., x,y,z,1.]
    }

    fn direction(self, [x,y,z]: V) -> V {
        add(mul(self.right,-x), add(mul(self.forward,z),mul(self.up,y)))
    }

    pub(super) fn valid(self) -> bool {
        let side = cross(self.forward,self.up);
        finite(self.origin) && (0.01..=100.).contains(&self.scale)
            && unit(self.forward) && unit(self.up) && unit(self.right)
            && dot(self.forward,self.up).abs() < 0.0001
            && dot(sub(side,self.right), sub(side,self.right)) < 1e-6
    }
}

#[derive(Clone, Copy)]
pub enum ImportOrigin {
    /// The renderer uses raw mesh positions.
    Pivot,
    /// The importer subtracts each part's XZ midpoint and Y minimum.
    #[cfg(test)]
    CenteredAndGrounded,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Roll {
    /// Radians around local +X. Positive angles roll the bike toward +Z.
    pub front: f32,
    pub rear: f32,
}

impl Rig {
    /// Integrate signed rolling distances in world metres. Use measured
    /// wheel angles instead when either wheel has slip or leaves the ground.
    pub fn advance(&self, roll: Roll, front_m: f32, rear_m: f32, scale: f32) -> Option<Roll> {
        if self.schema!=1 || !(0.01..=100.).contains(&scale) { return None; }
        let wheel = |angle: f32, travelled: f32, radius: f32| {
            if !(0.1..=1.).contains(&radius) { return None; }
            let phase = angle + travelled / (radius * scale);
            phase.is_finite().then(|| phase.rem_euclid(std::f32::consts::TAU))
        };
        Some(Roll {
            front: wheel(roll.front, front_m,self.parts.front.radius?)?,
            rear: wheel(roll.rear, rear_m,self.parts.rear.radius?)?,
        })
    }

    pub(super) fn steer(&self, steering: f32) -> impl Fn(V) -> V + use<> {
        let axis = self.steering_axis;
        let (s, c) = steering.sin_cos();
        move |p| add(add(mul(p,c),mul(cross(axis,p),s)),mul(axis,dot(axis,p)*(1.-c)))
    }

    /// Return frame, steering, front wheel and rear wheel, in that order.
    /// The supplied base locates the model's floor datum, not the seat.
    /// A positive steering angle turns left around the inclined head tube.
    pub fn pose(&self, base: Placement, steering: f32, roll: Roll,
                origin: ImportOrigin) -> Option<[Placement;4]> {
        if self.schema!=1 || !base.valid() || !unit(self.steering_axis)
            || !finite([steering, roll.front, roll.rear]) { return None; }
        let Parts{frame, steering:fork, front, rear}=self.parts;
        let turn=self.steer(steering);
        let mount=|part: Part, steers: bool, spin: f32| {
            let pivot=if steers { add(fork.pivot,turn(sub(part.pivot,fork.pivot))) }
                      else { part.pivot };
            let (sin,cos)=spin.sin_cos();
            let rotate=|[x,y,z]: V| {
                let p=[x,y*cos-z*sin,y*sin+z*cos];
                if steers { turn(p) } else { p }
            };
            let offset=match origin {
                ImportOrigin::Pivot=>ZERO,
                #[cfg(test)]
                ImportOrigin::CenteredAndGrounded=>part.grounded_offset,
            };
            Placement {
                origin:base.point(add(pivot,rotate(offset))),
                right:base.direction(rotate(mul(X,-1.))),
                forward:base.direction(rotate(Z)),
                up:base.direction(rotate(Y)),
                scale:base.scale,
            }
        };
        let result=[mount(frame,false,0.), mount(fork,true,0.),
                    mount(front,true,roll.front), mount(rear,false,roll.rear)];
        result.iter().all(|p| p.valid()).then_some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;
    fn sample() -> (Rig,Placement) {
        let part=|pivot,radius|Part{pivot,grounded_offset:[0.02,-0.3,0.05],radius};
        let rig=Rig{schema:1,steering_axis:[0.,0.8,-0.6],parts:Parts{
            frame:part(ZERO,None),steering:part([0.,0.8,0.35],None),
            front:part([0.,0.3,0.65],Some(0.3)),rear:part([0.,0.35,-0.65],Some(0.35)),
        }};
        (rig,Placement{origin:[10.,-2.,3.],right:X,forward:Y,up:Z,scale:2.})
    }
    fn near(a: V,b: V) {
        let d=sub(a,b);
        assert!(dot(d,d)<1e-10,"{a:?} != {b:?}");
    }
    #[test]
    fn fitting_preserves_uniform_scale_and_rejects_skew() {
        let (_,mut b)=sample();
        b.scale=1.;
        // 90 degrees around +Y, followed by a donor-local translation.
        let mut map=[0.,0.,-2.,0., 0.,2.,0.,0., 2.,0.,0.,0., 1.,2.,3.,1.];
        let f=b.calibrated(map).unwrap();
        near(f.origin,b.point([1.,2.,3.]));
        near(f.point(Z),b.point([3.,2.,3.]));
        near(f.point(X),b.point([1.,2.,1.]));
        map[5]=1.;
        assert!(b.calibrated(map).is_none());
        map[5]=2.;
        map[2]=2.;
        assert!(b.calibrated(map).is_none());
    }
    #[test]
    fn signed_distance_uses_both_radii_and_scale() {
        let (rig,base)=sample();
        let q=rig.advance(Roll::default(),0.6*FRAC_PI_2,-0.7*FRAC_PI_2,base.scale).unwrap();
        let p=rig.pose(base,0.,q,ImportOrigin::Pivot).unwrap();
        near(p[2].origin, [10.,-0.7,3.6]);
        near(p[3].origin, [10.,-3.3,3.7]);
        near(p[2].up,Y);
        near(p[3].up,mul(Y,-1.));
        near(p[2].right,X);
        near(p[0].up,Z);
    }
    #[test]
    fn front_axle_stays_on_the_fork_during_lean_and_steering() {
        let (rig,mut b)=sample();
        b.up=[0.6,0.,0.8]; b.right=[0.8,0.,-0.6];
        for angle in [-0.4,0.,0.4] {
            let [frame,fork,front,rear]=rig.pose(b,angle,Roll{front:1.2,rear:2.3},ImportOrigin::Pivot).unwrap();
            near(front.origin,fork.point(sub(rig.parts.front.pivot,rig.parts.steering.pivot)));
            near(rear.origin,frame.point(rig.parts.rear.pivot));
            near(front.right,fork.right);
            near(fork.direction(rig.steering_axis),b.direction(rig.steering_axis));
            near(frame.right,b.right);
        }
    }
    #[test]
    fn importer_offset_turns_with_the_part() {
        let (rig,b)=sample();
        let roll=Roll{front:1.7,rear:-1.1};
        let raw=rig.pose(b,0.26,roll,ImportOrigin::Pivot).unwrap();
        let centered=rig.pose(b,0.26,roll,ImportOrigin::CenteredAndGrounded).unwrap();
        let point=[0.13,0.18,-0.07];
        for i in 0..4 {
            near(raw[i].point(point),centered[i].point(sub(point,rig.parts.front.grounded_offset)));
        }
    }
    #[test]
    fn malformed_or_reflected_samples_fail_closed() {
        let (mut rig,mut b)=sample();
        assert!(rig.advance(Roll::default(),0.,f32::NAN,1.).is_none());
        assert!(rig.pose(b,f32::NAN,Roll::default(),ImportOrigin::Pivot).is_none());
        b.right=mul(X,-1.);
        assert!(rig.pose(b,0.,Roll::default(),ImportOrigin::Pivot).is_none());
        rig.parts.front.radius=None;
        assert!(rig.advance(Roll::default(),1.,1.,1.).is_none());
    }
}

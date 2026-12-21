use super::*;

fn session(bike: Bike, mode: Mode) -> Session {
    Session::new(bike, 7, Arc::new(pack::tests::fixture(bike, mode)))
}

#[test]
fn brake_signal_is_short_lived_and_consumed_by_one_pose() {
    let start = Instant::now();
    for bike in Bike::ALL {
        let mut s = session(bike, Mode::Manual);
        s.pending_brake = Some(start);
        assert_eq!(s.take_brake(3, start), matches!(bike, Bike::Light | Bike::Ultra));
        assert!(!s.take_brake(3, start));
        s.pending_brake = Some(start);
        assert!(!s.take_brake(2, start));
        assert!(!s.take_brake(3, start));
        s.pending_brake = Some(start);
        assert!(!s.take_brake(3, start + Duration::from_millis(121)));
        s.pending_brake = Some(start);
        s.invalidate();
        assert!(!s.take_brake(3, start));
    }
}

#[test]
fn damaged_chain_is_one_pose_only_never_inherited_by_other_bikes() {
    let t = Instant::now();
    for bike in Bike::ALL {
        let mut s = session(bike, Mode::Manual);
        for cmd in [2, 3, 4, 5] {
            s.pending_chain = Some(t);
            assert_eq!(s.take_chain(cmd, t), bike == Bike::Ember && matches!(cmd, 2 | 3));
            assert!(!s.take_chain(3, t));
        }
        s.pending_chain = Some(t);
        assert!(!s.take_chain(3, t + Duration::from_millis(121)));
        s.pending_chain = Some(t);
        s.invalidate();
        assert!(!s.take_chain(3, t));
    }
}

fn parked() -> Sample {
    Sample {
        bike: [5., 10., 1.],
        right: [1.,0.,0.], forward: [0.,1.,0.], up: [0.,0.,1.],
        camera: [5.,5.,2.], camera_right: [1.,0.,0.],
        camera_forward: [0.,1.,0.], camera_up: [0.,0.,1.],
        fov_deg: 65., steer_rad: 0., travel_m: 0., speed_mps: 0.,
    }
}

fn viewport(sample: Sample) -> crate::dlssfg::Camera {
    let axis = |[x,y,z]: [f32; 3], w| [x,y,z,w];
    crate::dlssfg::Camera {
        matrix: [
            axis(sample.camera_right, 0.), axis(sample.camera_up, 0.),
            axis(sample.camera_forward.map(|x| -x), 0.), axis(sample.camera, 1.),
        ],
        fov_degrees: sample.fov_deg, near: 0.1, far: 1000., aspect: 16. / 9.,
    }
}

#[test]
fn moving_viewport_selects_only_its_own_adjacent_masked_chassis() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    // At the boat in ultra-street the bike falls behind the rider for
    // one rendered tick. At 13.3 m/s a 30 ms mismatch is nearly 40 cm.
    for bike in Bike::ALL {
        let mut s = session(bike, Mode::Manual);
        assert!(s.require_mask_receipts(bike, 7));
        s.fit.trial = true;
        let a = Sample { speed_mps: 13.3, travel_m: 0.399, ..parked() };
        let mut b = a;
        b.camera[1] += a.travel_m;
        b.bike[1] += a.travel_m;
        let first = s.update(a, true, start).unwrap();
        s.install_ride_pose(first.clone(), false);
        s.acknowledge(&first, at(5));
        s.confirmed = true;
        assert!(s.mark_masked(at(6)));
        let retain = s.owns_image(at(30));
        let second = s.update(b, true, at(30)).unwrap();
        s.install_ride_pose(second.clone(), retain);
        // Never use a pending fade as proof, in either direction.
        assert!(s.adjacent_ride(&first, &viewport(b), at(30)).is_none());
        assert!(s.adjacent_ride(&second, &viewport(a), at(30)).is_none());
        assert!(s.mark_masked(at(31)));
        let original_pass = s.last_pass;
        for (queued, expected, lens) in [(&first,&second,viewport(b)), (&second,&first,viewport(a))] {
            let matched = s.adjacent_ride(queued, &lens, at(33)).unwrap();
            assert_eq!(matched.sequence, expected.sequence);
            assert_eq!(matched.taken, expected.taken);
            assert_eq!(matched.transforms, expected.transforms);
            assert!((matched.transforms[0][13] - queued.transforms[0][13]).abs() > 0.39);
            assert!(s.adjacent_ride(expected, &lens, at(33)).is_none());
        }
        assert_eq!(s.last_pass, original_pass);
        assert_eq!(s.frame.as_ref().unwrap().sequence, second.sequence);
        for fault in 0..8 {
            let mut lens = viewport(b);
            let mut queued = first.clone();
            match fault {
                0 => lens.matrix[3][0] += 0.02, // translated, no exact match
                1 => lens.matrix[0][1] += 0.01,
                2 => lens.fov_degrees += 0.1,
                3 => queued.generation += 1,
                4 => queued.studio = true,
                5 => queued.mounted = false,
                6 => queued.burnout = true,
                _ => queued.taken += Duration::from_millis(1),
            }
            assert!(s.adjacent_ride(&queued, &lens, at(33)).is_none(), "fault {fault}");
        }
        assert!(s.adjacent_ride(&first, &viewport(b), at(121)).is_none());
        // A third tick evicts the old pair even while both views are fresh.
        let third = s.update(b, true, at(60)).unwrap();
        s.install_ride_pose(third, true);
        assert!(s.mark_masked(at(61)));
        assert!(s.adjacent_ride(&first, &viewport(b), at(61)).is_none());
        s.invalidate();
        assert!(s.previous_ride.is_none());
    }
}

#[test]
fn ember_flip_pairs_the_measured_pose_through_zero_signed_travel() {
    // Same synthetic 530 ms camera handoff as the plugin mock. The bike
    // moves 432 mm per simulation step even when pointing straight down.
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let sample = |step: u64| {
        let angle = 4.05 + 0.055 * step as f32;
        let (sin, cos) = angle.sin_cos();
        let mut p = Sample {
            forward: [0., cos, sin], up: [0., -sin, cos], speed_mps: 36.,
            travel_m: 0.432 * (angle - 0.0275).cos(), ..parked()
        };
        p.bike[1] += step as f32 * 0.432;
        p.camera[1] += step as f32 * 0.432;
        p
    };
    let mut s = Session::new(Bike::Ember, 11, Arc::new(ember_rig()));
    assert!(s.require_mask_receipts(Bike::Ember, 11));
    s.fit.trial = true;
    let first = s.update(sample(0), true, start).unwrap();
    s.install_ride_pose(first.clone(), false);
    s.acknowledge(&first, at(3));
    s.confirmed = true;
    assert!(s.mark_masked(at(4)));
    for i in 1..=18 {
        let ms = if i == 18 { 530 } else { i * 29 };
        let queued = s.guide(at(ms)).unwrap();
        assert!(!queued.probe_only && s.owns_image(at(ms)));
        let p = sample(i);
        let next = s.update(p, true, at(ms)).unwrap();
        s.install_ride_pose(next.clone(), true);
        let lens = viewport(p);
        assert!(s.guide(at(ms)).unwrap().probe_only);
        assert!(s.adjacent_ride(&queued.frame, &lens, at(ms)).is_none());
        assert!(s.mark_masked(at(ms + 1)));
        let proof = s.last_pass;
        let paired = s.adjacent_ride(&queued.frame, &lens, at(ms + 2)).unwrap();
        assert_eq!(paired.transforms, next.transforms);
        assert_eq!((paired.sequence, paired.taken), (next.sequence, next.taken));
        assert_eq!(s.last_pass, proof);
        if i == 12 {
            assert!(p.travel_m.abs() < 0.04);
            let mut stopped_roll = next.clone();
            stopped_roll.travel_m = 0.;
            assert!(Session::flip_motion(&queued.frame, &stopped_roll, [0., 0.432, 0.]));
            assert!(!Session::flip_motion(&queued.frame, &stopped_roll, [0.2, 0.432, 0.]));
            stopped_roll.contact = true;
            assert!(!Session::flip_motion(&queued.frame, &stopped_roll, [0., 0.432, 0.]));
            stopped_roll.contact = false;
            stopped_roll.travel_m = -0.4;
            assert!(!Session::flip_motion(&queued.frame, &stopped_roll, [0., 0.432, 0.]));
        }
        s.acknowledge(&next, at(ms + 3));
    }
    assert!(s.owns_image(at(534)));
    s.invalidate();
    assert!(s.guide(at(535)).is_none());
}

#[test]
fn repeated_render_uses_measured_camera_travel_only_after_a_confirmed_chase() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let eye = |sample: Sample, ahead: f32| {
        let [x, y, z] = sample.camera;
        crate::dlssfg::Camera {
            matrix: [[1., 0., 0., 0.], [0., 0., 1., 0.], [0., -1., 0., 0.], [x, y + ahead, z, 1.]],
            fov_degrees: sample.fov_deg, near: 0.1, far: 1000., aspect: 16. / 9.,
        }
    };
    for bike in Bike::ALL {
        let mut s = session(bike, Mode::Manual);
        assert!(s.require_mask_receipts(bike, 7));
        s.fit.trial = true;
        let mut sample = Sample { speed_mps: 60., travel_m: 1.5, ..parked() };
        let first = s.update(sample, true, start).unwrap();
        s.install_ride_pose(first.clone(), false);
        s.acknowledge(&first, at(2));
        s.confirmed = true;
        assert!(s.mark_masked(at(3)));
        assert_eq!(s.chase_delta(&first, &eye(sample, 1.50), at(18)), None);
        sample.bike[1] += 1.5;
        sample.camera[1] += 1.5;
        let second = s.update(sample, true, at(25)).unwrap();
        s.install_ride_pose(second.clone(), true);
        assert!(s.mark_masked(at(26)));
        s.acknowledge(&second, at(27));
        // An ordinary viewport is a tick ahead of the sampled lens.
        assert_eq!(s.chase_delta(&second, &eye(sample, 1.50), at(43)), Some([0.;3]));
        let original = s.last_pass;
        for (time, lead, offset) in [(68, 3.03, 1.53), (93, 4.51, 3.01)] {
            let delta = s.chase_delta(&second, &eye(sample, lead), at(time)).unwrap();
            let mut visible = second.clone();
            chase::translate(&mut visible, delta);
            for (a,b) in visible.transforms.iter().zip(second.transforms) {
                assert_eq!(&a[..13], &b[..13]);
                assert!((a[13] - b[13] - offset).abs() < 0.001);
                assert_eq!(&a[14..], &b[14..]);
            }
            assert_eq!(visible.sequence,second.sequence);
            assert_eq!(visible.taken,second.taken);
            assert_eq!(s.frame.as_ref().unwrap().transforms,second.transforms);
            assert_eq!(s.last_pass, original);
        }
        // A sequence can never acquire more than two extra moving frames.
        assert_eq!(s.chase_delta(&second, &eye(sample, 4.6), at(95)), None);
        for fault in 0..7 {
            s.chase = chase::Chase::default();
            s.chase_delta(&second, &eye(sample, 1.50), at(43));
            let mut queued = second.clone();
            let mut camera = eye(sample, 3.0);
            match fault {
                0 => camera.matrix[3][0] += 1.,
                1 => camera.fov_degrees += 3.,
                2 => camera.matrix[3][1] += 9.,
                3 => queued.studio = true,
                4 => queued.generation += 1,
                5 => queued.mounted = false,
                _ => s.masked = None,
            }
            assert_eq!(s.chase_delta(&queued, &camera, at(68)), None, "fault {fault}");
        }
    }
}

#[test]
fn camera_orbit_preserves_an_owned_mesh_without_reviving_movement_or_mount_proof() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for bike in Bike::ALL {
        for mounted in [true, false] {
            let mut s = session(bike, Mode::Manual);
            s.fit.trial = true;
            let live = s.update(parked(), mounted, start).unwrap();
            s.frame = Some(live.clone());
            assert!(!s.mark_masked(start));
            s.acknowledge(&live, at(5));
            s.confirmed = true;
            assert!(!s.orbit(parked(), at(6)));
            assert!(s.mark_masked(at(7)));
            let mut lens = parked();
            lens.fov_deg = f32::NAN;
            assert!(!s.orbit(lens, at(10)));
            lens.fov_deg = 39.;
            lens.camera = [1.,10.,1.5];
            lens.camera_right = [0.,-1.,0.];
            lens.camera_forward = [1.,0.,0.];
            // A camera update must never take motion or pose values from
            // the unused fields of the camera-only wire message.
            lens.bike = [90.; 3];
            lens.travel_m = 2.;
            for ms in (20..=2000).step_by(20) {
                let now = at(ms);
                assert!(s.orbit(lens, now));
                assert!(s.mark_masked(now));
                let g = s.guide(now).unwrap();
                assert!(g.frame.studio && !g.probe_only);
                assert_eq!(g.frame.transforms, live.transforms);
                assert_eq!(g.frame.camera, lens.camera);
                assert_eq!(g.frame.travel_m, 0.);
                s.acknowledge(&g.frame, now);
                s.acknowledge(&live, now);
                s.missed(&g.frame, now, "outside camera frustum");
                s.skipped(&g.frame, "lens cut");
                assert!(!s.status(now).drawing && !s.status(now).observed && !s.mount_candidate(now));
            }
            assert!(!s.orbit(lens, at(2121)));
            assert!(s.guide(at(2121)).is_none());
            s.invalidate();
            assert!(!s.orbit(lens, at(2122)));
        }
    }
}

fn menu_ember(start: Instant, mounted: bool) -> Session {
    let mut s = session(Bike::Ember, Mode::Manual);
    s.fit.trial = true;
    s.announced = mounted;
    let live = s.update(parked(), mounted, start).unwrap();
    s.frame = Some(live.clone());
    s.acknowledge(&live, start);
    s.confirmed = true;
    assert!(s.mark_masked(start));
    s
}

fn photo_lens() -> pose::Placement {
    pose::Placement {
        origin: [1.,10.,1.5], right: [0.,-1.,0.],
        forward: [1.,0.,0.], up: [0.,0.,1.], scale: 1.,
    }
}

#[test]
fn eight_seconds_of_pause_without_scene_inputs_can_reopen_only_the_masked_picture() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let stamp = Some((32_500, 0x1234_0000));
    for (mounted, sidebar) in [(true, true), (true, false), (false, false)] {
        let mut s = menu_ember(start, mounted);
        let live = s.frame.clone().unwrap();
        s.observe_menu(stamp, false, false, start);
        // The 2D pause menu still presents, but there is no scene, script
        // tick, camera update or GPU proof until the player opens Photo.
        for ms in (50..=8000).step_by(50) {
            s.observe_menu(stamp, true, true, at(ms));
        }
        assert!(!s.owns_image(at(8000)));
        assert!(!s.orbit(parked(), at(8000)));
        assert!(!s.mount_candidate(at(8000)));

        let camera = photo_lens();
        let now = at(8010);
        // Hiding the sidebar can drop the pause bit while the clock stays frozen.
        assert!(s.paused_lens(stamp, sidebar, camera, 39., now));
        let shot = s.guide(now).unwrap();
        assert!(shot.frame.studio && !shot.probe_only);
        assert_eq!(shot.frame.transforms, live.transforms);
        assert_eq!(shot.frame.mounted, mounted);
        assert_eq!(shot.frame.camera, camera.origin);
        assert_eq!(shot.frame.fov_deg, 39.);
        s.acknowledge(&shot.frame, now);
        s.acknowledge(&live, now);
        assert!(!s.status(now).drawing && !s.status(now).observed);
        assert!(!s.mount_candidate(now));
        assert!(!s.continuing_motor(now, 3));
    }
}

#[test]
fn a_pause_cannot_adopt_another_player_or_an_unverified_hide() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let stamp = Some((32_500, 0x1234_0000));
    for case in 0..7 {
        let mut s = menu_ember(start, true);
        if case == 0 { s.confirmed = false; }
        if case == 1 { s.masked = None; }
        s.observe_menu(stamp, false, false, start);
        for ms in (50..=8000).step_by(50) {
            s.observe_menu(stamp, true, true, at(ms));
        }
        let next = match case {
            2 => None,
            3 => Some((32_500, 0x1234_1000)),
            4 => Some((40_500, 0x1234_0000)),
            5 => Some((32_500, 0)),
            _ => stamp,
        };
        // A resumed clock with the pause flag down or a lost presentation
        // heartbeat must not reactivate a long-expired live view.
        let paused = case != 4;
        let now = if case == 6 { at(9010) } else { at(8010) };
        assert!(!s.paused_lens(next, paused, photo_lens(), 39., now), "case {case}");
        assert!(s.guide(now).is_none());
    }
}

#[test]
fn an_unpaused_scene_gap_cannot_extend_live_pose_authority() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut s = menu_ember(start, true);
    for ms in (0..=8000).step_by(50) {
        let stamp = Some((32_500 + ms as u32, 0x1234_0000));
        s.observe_menu(stamp, false, true, at(ms));
    }
    let now = at(8010);
    assert!(!s.paused_lens(Some((40_510, 0x1234_0000)), false, photo_lens(), 39., now));
    assert!(!s.owns_image(now) && !s.continuing_motor(now, 3));
    assert!(s.guide(now).is_none());
}

#[test]
fn only_the_dispatched_visible_frame_can_finish_a_lens_cut_in_either_direction() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for mounted in [false, true] {
        let mut s = session(Bike::Ember, Mode::Manual);
        s.fit.trial = true;
        let pose = s.update(parked(), mounted, start).unwrap();
        s.frame = Some(pose.clone());
        s.acknowledge(&pose, at(3));
        s.confirmed = true;
        assert!(s.mark_masked(at(4)));

        // Dispatch, switch lenses, then present the pre-cut picture in
        // the interval between camera submission and hide confirmation.
        let old = s.guide(at(5)).unwrap();
        let mut lens = parked();
        lens.camera = [1.,10.,1.5];
        lens.camera_right = [0.,-1.,0.];
        lens.camera_forward = [1.,0.,0.];
        lens.fov_deg = 39.;
        assert!(s.orbit(lens, at(7)));
        assert!(!old.probe_only);
        assert!(!s.accepts(&old.frame, at(8)));
        assert!(!s.take_ending_lens(&old.frame, false, at(8)));
        assert!(s.take_ending_lens(&old.frame, true, at(8)));
        assert!(!s.take_ending_lens(&old.frame, true, at(8)));
        s.acknowledge(&old.frame, at(9));
        s.missed(&old.frame, at(9), "zero visible samples");
        assert_eq!(s.last_pass, Some(at(3)));
        assert!(s.acknowledged.is_none() && !s.mount_candidate(at(9)));
        assert!(s.mark_masked(at(10)));

        // A second orbit retires the prior studio sequence at the next
        // cut. Only the very last studio dispatch may finish on return.
        let first = s.guide(at(11)).unwrap().frame;
        assert!(s.orbit(lens, at(12)));
        assert!(s.mark_masked(at(13)));
        let shot = s.guide(at(14)).unwrap().frame;
        assert_eq!(shot.camera, lens.camera);
        assert_ne!(shot.camera, old.frame.camera);
        s.acknowledge(&shot, at(15));
        assert!(s.owns_image(at(16)));
        let live = s.update(parked(), mounted, at(16)).unwrap();
        assert_eq!(shot.transforms, live.transforms);
        s.retire_lens(shot.sequence);
        s.last_pass = Some(at(16));
        s.frame = Some(live.clone());
        assert!(s.mark_masked(at(17)));
        assert!(!s.accepts(&shot, at(18)));
        assert!(!s.take_ending_lens(&first, true, at(18)));
        assert!(!s.take_ending_lens(&live, true, at(18)));
        assert!(s.take_ending_lens(&shot, true, at(18)));
        assert!(!s.take_ending_lens(&shot, true, at(18)));
        s.acknowledge(&shot, at(19));
        s.missed(&shot, at(19), "outside camera frustum");
        assert_eq!(s.last_pass, Some(at(16)));
        assert!(s.acknowledged.is_none() && !s.mount_candidate(at(19)));
        assert_eq!(s.guide(at(19)).unwrap().frame.camera, parked().camera);
        s.acknowledge(&live, at(20));
        assert_eq!(s.acknowledged.unwrap().sequence, live.sequence);
    }
}

#[test]
fn lens_cut_does_not_survive_a_changed_model_chassis_seat_or_deadline() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut s = session(Bike::Light, Mode::Manual);
    let old = s.update(parked(), false, at(100)).unwrap();
    s.frame = Some(old.clone());
    s.acknowledge(&old, at(100));
    s.confirmed = true;
    assert!(s.mark_masked(at(100)));
    assert!(s.orbit(parked(), at(105)));
    assert!(s.mark_masked(at(106)));
    let mut wrong = old.clone();
    wrong.transforms[2][12] += 0.001;
    assert!(!s.take_ending_lens(&wrong, true, at(107)));
    wrong = old.clone();
    wrong.mounted = true;
    assert!(!s.take_ending_lens(&wrong, true, at(107)));
    wrong = old.clone();
    wrong.generation += 1;
    assert!(!s.take_ending_lens(&wrong, true, at(107)));
    wrong = old.clone();
    wrong.asset = session(Bike::Light, Mode::Manual).asset;
    assert!(!s.take_ending_lens(&wrong, true, at(107)));
    s.masked = None;
    assert!(!s.take_ending_lens(&old, true, at(107)));
    assert!(s.mark_masked(at(108)));
    // A fresh new pass must never extend the old pose's lifetime.
    let fresh = s.guide(at(109)).unwrap().frame;
    s.acknowledge(&fresh, at(110));
    assert!(!s.take_ending_lens(&old, true, at(221)));
    s.invalidate();
    assert!(s.ending_lens.is_none());
}

#[test]
fn lens_cut_respects_both_the_old_pass_deadline_and_a_revoked_frame() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut s = session(Bike::Ultra, Mode::Manual);
    let pose = s.update(parked(), false, start).unwrap();
    s.frame = Some(pose.clone());
    s.acknowledge(&pose, start);
    s.confirmed = true;
    assert!(s.mark_masked(start));
    s.missed(&pose, start, "zero visible samples");
    assert!(s.orbit(parked(), at(100)));
    assert!(s.ending_lens.is_none());
    assert!(s.mark_masked(at(101)));
    assert!(s.orbit(parked(), at(160)));
    assert!(s.mark_masked(at(161)));
    let shot = s.guide(at(170)).unwrap().frame;
    assert!(s.owns_image(at(190)));
    let live = s.update(parked(), false, at(190)).unwrap();
    s.retire_lens(shot.sequence);
    assert_eq!(s.ending_lens, Some((shot.sequence, start)));
    s.last_pass = Some(at(190));
    s.frame = Some(live);
    assert!(s.mark_masked(at(191)));
    // After the original pass expires, even a new mask and a fresh
    // pose cannot let the old camera consume the return grace period.
    assert!(s.owns_image(at(201)));
    assert!(!s.take_ending_lens(&shot, true, at(201)));
}

#[test]
fn winding_continuity_is_limited_to_the_same_live_rider_and_excludes_solo() {
    let now = Instant::now();
    let mut s = session(Bike::Light, Mode::Manual);
    s.fit.trial = true;
    s.fit.motor_sound = MotorMix::Strong;
    let f = s.update(parked(), true, now).unwrap();
    s.frame = Some(f.clone());
    s.acknowledge(&f, now);
    s.confirmed = true;
    assert!(s.mark_masked(now));
    assert!(!s.continuing_motor(now, 3));
    s.announced = true;
    assert!(s.continuing_motor(now, 3));
    assert!(!s.continuing_motor(now, 2));
    s.fit.motor_sound = MotorMix::Solo;
    assert!(!s.continuing_motor(now, 3));
    s.fit.motor_sound = MotorMix::Street;
    assert!(s.continuing_motor(now, 3));
    assert!(s.orbit(parked(), now));
    assert!(s.mark_masked(now));
    assert!(!s.continuing_motor(now, 3));
}

#[test]
fn parked_grip_edits_preserve_the_bike_but_require_new_mount_proof() {
    let now = Instant::now();
    let mut s = Session::new(Bike::Ember, 7, Arc::new(ember_rig()));
    let f = s.update(parked(), false, now).unwrap();
    s.frame = Some(f.clone());
    s.acknowledge(&f, now);
    s.confirmed = true;
    assert!(s.mark_masked(now));
    assert!(s.mount_candidate(now));
    for _ in 0..12 { s.edit(Adjustment::GripHeight, 1, now).unwrap(); }
    assert_eq!(s.fit.grip_mm, 20);
    assert!(!s.guide(now).unwrap().probe_only);
    s.acknowledge(&f, now);
    assert!(!s.mount_candidate(now));
    let adjusted = s.update(parked(), false, now).unwrap();
    assert_eq!(adjusted.grip_mm, 20);
    s.frame = Some(adjusted.clone());
    assert!(s.mark_masked(now));
    s.acknowledge(&adjusted, now);
    assert!(s.mount_candidate(now));
    s.edit(Adjustment::GripReach, -1, now).unwrap();
    assert!(!s.guide(now).unwrap().probe_only);
    s.acknowledge(&adjusted, now);
    assert!(!s.mount_candidate(now));
    let refitted = s.update(parked(), false, now).unwrap();
    assert_eq!((refitted.grip_mm, refitted.reach_mm), (20, -2));
    s.frame = Some(refitted.clone());
    assert!(s.mark_masked(now));
    s.acknowledge(&refitted, now);
    assert!(s.mount_candidate(now));
    s.edit(Adjustment::Reset, 0, now).unwrap();
    assert_eq!((s.fit.grip_mm, s.fit.reach_mm), (0, 0));
    s.edit(Adjustment::Compare, 0, now).unwrap();
    assert!(s.guide(now).is_none());
    assert!(!s.owns_image(now));
}

#[test]
fn grip_reach_is_independent_of_height_and_chassis_on_every_measured_bike() {
    let now = Instant::now();
    for bike in Bike::ALL {
        let mut s = Session::new(bike, 7, pack::bundled(bike).unwrap());
        assert!(s.edit(Adjustment::GripReach, 1, now).is_err());
        let initial = s.update(parked(), false, now).unwrap();
        assert_eq!((initial.grip_mm, initial.reach_mm), (0, 0));
        let wheelbase = s.status(now).wheelbase_mm;
        s.edit(Adjustment::GripHeight, 1, now).unwrap();
        for (step, expected) in [(i32::MAX, 2), (0, 2), (i32::MIN, 0), (-1, -2)] {
            s.edit(Adjustment::GripReach, step, now).unwrap();
            let f = s.update(parked(), false, now).unwrap();
            assert_eq!((f.grip_mm, f.reach_mm), (2, expected));
            assert_eq!(s.status(now).reach_mm, expected);
            assert_eq!(f.transforms, initial.transforms);
        }
        for direction in [-1, 1] {
            for _ in 0..21 { s.edit(Adjustment::GripReach, direction, now).unwrap(); }
            let f = s.update(parked(), false, now).unwrap();
            assert_eq!((f.grip_mm, f.reach_mm), (2, direction * 20));
            assert_eq!(s.status(now).wheelbase_mm, wheelbase);
            assert_eq!(f.transforms, initial.transforms);
        }
        s.fit.trial = true;
        assert!(s.edit(Adjustment::GripReach, -1, now).is_err());
        assert_eq!(s.update(parked(), true, now).unwrap().reach_mm, 20);
    }
    for mode in [Mode::Aligned, Mode::Parked, Mode::Manual] {
        let mut s = session(Bike::Light, mode);
        s.update(parked(), false, now).unwrap();
        assert_eq!(s.fit.front_in, 0);
        assert!(s.edit(Adjustment::GripReach, 1, now).is_err());
    }
}

#[test]
fn no_dispatch_expires_the_orbit_even_when_the_script_keeps_asking() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut s = session(Bike::Ultra, Mode::Manual);
    let f = s.update(parked(), false, start).unwrap();
    s.frame = Some(f.clone());
    s.acknowledge(&f, start);
    s.confirmed = true;
    assert!(s.mark_masked(start));
    for ms in (10..=200).step_by(10) {
        assert!(s.orbit(parked(), at(ms)));
        assert!(s.mark_masked(at(ms)));
        let shot = s.guide(at(ms)).unwrap().frame;
        s.skipped(&shot, "missing scene depth");
        assert!(!s.status(at(ms)).drawing);
    }
    assert!(!s.orbit(parked(), at(201)));
}

#[test]
fn menu_seating_may_move_the_lens_but_must_keep_the_same_two_hubs() {
    let now = Instant::now();
    let mut s = session(Bike::Ultra, Mode::Manual);
    s.fit.trial = true;
    let f = s.update(parked(), false, now).unwrap();
    let view = SeatView::from_frame(&f, now).unwrap();
    let mut rider = f.clone();
    rider.mounted = true;
    rider.camera[1] -= 3.;
    assert!(!view.matches(&rider, now));
    assert!(view.same_chassis(&rider));
    rider.transforms[2][12] += 0.4;
    assert!(!view.same_chassis(&rider));
}

#[test]
fn a_short_seating_impulse_needs_a_stopped_stand_and_two_grounded_hubs() {
    let now = Instant::now();
    for bike in [Bike::Light, Bike::Ultra] {
        let mut s = session(bike, Mode::Manual);
        let mut parked = s.update(parked(), false, now).unwrap();
        parked.contact = true;
        let view = SeatView::from_frame(&parked, now).unwrap();
        let mut rider = parked.clone();
        rider.mounted = true;
        rider.camera[1] -= 3.;
        rider.speed_mps = 1.22;
        assert!(view.same_chassis(&rider));
        assert!(!view.matches(&rider, now));
        for case in 0..6 {
            let mut bad = rider.clone();
            match case {
                0 => bad.speed_mps = 1.51,
                1 => bad.travel_m = 0.13,
                2 => bad.burnout = true,
                3 => bad.contact = false,
                4 => bad.transforms[2][12] += 0.31,
                _ => bad.transforms[3][13] += 0.31,
            }
            assert!(!view.same_chassis(&bad), "case {case}");
        }
        parked.contact = false;
        assert!(!SeatView::from_frame(&parked, now).unwrap().same_chassis(&rider));
    }
}

#[test]
fn bee_slope_mount_needs_a_measured_stand_and_two_matching_hubs() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    // Light spawn 29, with the same case facing downhill on the Ultra.
    for (bike, floor, grade) in [(Bike::Light, -0.36, 0.10715533), (Bike::Ultra, -0.44, -0.10715533)] {
        let mut s = Session::new(bike, 29, pack::bundled(bike).unwrap());
        assert!(s.require_mask_receipts(bike, 29));
        let pose = SampleV2 { floor_m: floor, ..parked().into() };
        let stand = s.update_road(pose, Some((1., grade)), false, start).unwrap();
        s.frame = Some(stand.clone());
        s.acknowledge(&stand, at(54));
        s.confirmed = true;
        assert!(s.mark_masked(at(73)));
        assert!(s.approve_mount(bike, 29, at(80)));
        let fresh = s.update_road(parked().into(), Some((1., 0.)), false, at(98)).unwrap();
        s.frame = Some(fresh.clone());
        assert!(s.verified_stand_slope(at(99)).is_none()); // no receipt for this pose
        assert!(s.mark_masked(at(99)));
        assert!(s.verified_stand_slope(at(175)).is_none()); // expired readback
        s.fit.occluded = true;
        assert!(s.verified_stand_slope(at(126)).is_none());
        s.fit.occluded = false;
        let proof = s.acknowledged.take();
        assert!(s.verified_stand_slope(at(126)).is_none());
        s.acknowledged = proof;
        let measured = s.verified_stand_slope(at(126)).unwrap();
        let seat = SeatView::from_frame(&fresh, at(126)).unwrap();
        let mut p = Sample { speed_mps: 0.28, ..parked() };
        p.bike[2] += 0.2395;
        p.camera[1] -= 3.;
        let rider = s.update_road(p.into(), Some((0., 0.)), true, at(126)).unwrap();
        assert!(!seat.same_chassis(&rider));
        assert!(seat.slope_mount(&rider, measured), "{bike:?}");
        assert!(!seat.slope_mount(&rider, -measured));
        assert!(!seat.slope_mount(&rider, 0.));
        for case in 0..11 {
            let mut bad = rider.clone();
            match case {
                0 => bad.transforms[2][12] += 0.05,
                1 => bad.transforms[3][13] += 0.05,
                2 => bad.transforms[2][14] += 0.04,
                3 => bad.transforms[3][14] -= 0.04,
                4 => bad.speed_mps = 0.51,
                5 => bad.travel_m = 0.031,
                6 => bad.burnout = true,
                7 => bad.contact = true,
                8 => bad.bike = Some(Bike::Ember),
                9 => bad.studio = true,
                _ => bad.mounted = false,
            }
            assert!(!seat.slope_mount(&bad, measured), "{bike:?}, case {case}");
        }
        // The parked proof cannot start a mounted display or grant controls.
        s.install_ride_pose(rider.clone(), true);
        s.confirmed = true;
        assert!(s.guide(at(127)).unwrap().probe_only);
        assert!(s.mark_masked(at(128)));
        s.acknowledge(&fresh, at(129));
        assert!(!s.status(at(129)).drawing && !s.first_ride_draw(at(129)));
        s.acknowledge(&rider, at(150));
        assert!(s.first_ride_draw(at(150)));
    }
}

#[test]
fn negotiated_suppression_blocks_early_mount_and_preserves_queued_probe_decisions() {
    let now = Instant::now();
    for bike in Bike::ALL {
        let mut s = session(bike, Mode::Manual);
        let other = if bike == Bike::Light { Bike::Ultra } else { Bike::Light };
        assert!(!s.require_mask_receipts(other, 7));
        assert!(!s.require_mask_receipts(bike, 8));
        assert!(!s.mask_receipts);
        assert!(s.require_mask_receipts(bike, 7));
        assert!(!s.mark_masked(now));
        for _ in 0..2 {
            let f = s.update(parked(), false, now).unwrap();
            s.frame = Some(f.clone());
            s.acknowledge(&f, now);
            assert!(s.status(now).drawing);
            assert!(!s.mark_masked(now)); // No response 2 yet.
            assert!(!s.approve_mount(bike, 7, now));
            s.confirmed = true;
            let queued = s.guide(now).unwrap();
            assert!(queued.probe_only);
            assert!(!s.mount_candidate(now));
            assert!(!s.approve_mount(bike, 7, now));
            assert!(s.mark_masked(now));
            assert!(s.mount_candidate(now));
            assert!(!s.guide(now).unwrap().probe_only);
            assert_eq!(select_scene(queued.probe_only, Some("bee"), Some("stock")), (Some("stock"), true));
            assert!(s.approve_mount(bike, 7, now));
            s.frame = s.update(parked(), true, now);
            s.confirmed = true; // Response 2 for the new seat.
            assert!(s.guide(now).unwrap().probe_only);
            assert!(s.mark_masked(now));
            assert!(!s.guide(now).unwrap().probe_only);
            s.frame = s.update(parked(), true, now);
            assert!(s.guide(now).unwrap().probe_only); // The prior receipt cannot mask this pose.
            s.invalidate();
            assert!(s.mask_receipts && !s.mask_ready());
        }
        let mut legacy = session(bike, Mode::Manual);
        let f = legacy.update(parked(), false, now).unwrap();
        legacy.frame = Some(f.clone());
        legacy.acknowledge(&f, now);
        assert!(!legacy.require_mask_receipts(bike, 7));
        assert!(legacy.mount_candidate(now));
    }
    // Only a rideable rig supports this handshake, regardless of model.
    for bike in Bike::ALL {
        assert!(!session(bike, Mode::Parked).require_mask_receipts(bike, 7));
    }
}

#[test]
fn ejection_keeps_the_exact_moving_chassis_but_retires_the_rider_and_camera() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    // Ultra gen 15 lost the rider near 52 and 24 m/s. Ember gen 5 was
    // travelling at 58 m/s. The camera and contact can change immediately.
    for (bike, speed) in [(Bike::Ultra, 52.22), (Bike::Ultra, 24.23), (Bike::Ember, 58.25),
                          (Bike::Light, 14.), (Bike::Volta, 10.)] {
        let mut s = session(bike, Mode::Manual);
        assert!(s.require_mask_receipts(bike, 7));
        s.fit.trial = true;
        let pose = Sample { speed_mps: speed, travel_m: speed * 0.025, ..parked() };
        let rider = s.update(pose, true, start).unwrap();
        s.install_ride_pose(rider.clone(), false);
        s.acknowledge(&rider, at(6));
        s.confirmed = true;
        assert!(s.mark_masked(at(7)));
        let queued = s.guide(at(20)).unwrap();
        assert!(!queued.probe_only);
        let (old, pass) = s.masked_exit(at(25)).map(|(f, t)| (f.clone(), t)).unwrap();
        let mut coast = pose;
        coast.bike[1] += pose.travel_m;
        coast.speed_mps *= 0.45;
        coast.camera[0] -= 3.;
        coast.fov_deg += 12.;
        let empty = s.update(coast, false, at(25)).unwrap();
        assert!(!s.confirmed && s.acknowledged.is_none() && s.masked.is_none());
        for fault in 0..9 {
            let mut bad = empty.clone();
            match fault {
                0 => bad.generation += 1,
                1 => bad.asset = session(bike, Mode::Manual).asset,
                2 => bad.mounted = true,
                3 => bad.studio = true,
                4 => bad.taken = at(68),
                5 => bad.transforms[2][12] += 0.6,
                6 => bad.transforms[3][13] += 0.6,
                7 => bad.travel_m = 0.,
                _ => for m in &mut bad.transforms { m[12] += 1.5; },
            }
            assert!(!s.continue_exit(&old, pass, &bad), "fault {fault}");
            assert!(s.last_pass.is_none() && s.ending_lens.is_none());
        }
        assert!(s.continue_exit(&old, pass, &empty));
        s.install_ride_pose(empty.clone(), true);
        s.confirmed = true;
        assert!(s.guide(at(25)).unwrap().probe_only);
        assert!(!s.take_ending_lens(&queued.frame, true, at(25)));
        assert!(s.mark_masked(at(26)));
        let current = s.guide(at(27)).unwrap();
        assert!(!current.probe_only && !current.frame.mounted);
        assert_eq!(current.frame.camera, coast.camera);
        assert_eq!(current.frame.transforms, empty.transforms);
        assert!(!s.accepts(&queued.frame, at(28)));
        assert!(!s.take_ending_lens(&queued.frame, false, at(28)));
        assert!(s.take_ending_lens(&queued.frame, true, at(28)));
        assert!(!s.take_ending_lens(&queued.frame, true, at(28)));
        s.acknowledge(&queued.frame, at(29));
        assert_eq!(s.last_pass, Some(at(6)));
        assert!(!s.status(at(30)).drawing && !s.mount_candidate(at(30)));
        assert!(!s.continuing_motor(at(30), 2) && s.masked_exit(at(30)).is_none());
        s.acknowledge(&empty, at(45));
        assert!(s.status(at(45)).drawing && !s.mounted_replacement(at(45)));
    }
}

#[test]
fn moving_exit_requires_a_fresh_verified_trial_and_positive_readback() {
    let now = Instant::now();
    let mut s = session(Bike::Ember, Mode::Manual);
    s.fit.trial = true;
    let f = s.update(Sample { speed_mps: 24., ..parked() }, true, now).unwrap();
    s.frame = Some(f.clone());
    s.acknowledge(&f, now);
    s.confirmed = true;
    assert!(s.mark_masked(now));
    assert!(s.masked_exit(now).is_none()); // Legacy bridge.
    s.mask_receipts = true;
    assert!(s.masked_exit(now).is_some());
    assert!(s.masked_exit(now + Duration::from_millis(121)).is_none());
    s.fit.stock = true;
    assert!(s.masked_exit(now).is_none());
    s.fit.stock = false;
    s.fit.trial = false;
    assert!(s.masked_exit(now).is_none());
    s.fit.trial = true;
    s.masked = None;
    assert!(s.masked_exit(now).is_none());
    assert!(s.mark_masked(now));
    s.missed(&f, now, "zero visible samples");
    assert!(s.owns_image(now) && s.masked_exit(now).is_none());
}

#[test]
fn only_a_bound_bee_can_have_a_neutral_check_without_a_rider_pose() {
    let start = Instant::now();
    let now = start + Duration::from_millis(725);
    for bike in Bike::ALL {
        let mut s = session(bike, Mode::Manual);
        assert!(s.require_mask_receipts(bike, 7));
        s.fit.trial = true;
        assert!(!s.checking_view(bike, 7, SUSPENDED, now));
        let stand = s.update(parked(), false, start).unwrap();
        s.frame = Some(stand.clone());
        s.acknowledge(&stand, start);
        s.confirmed = true;
        assert!(s.mark_masked(start));
        assert!(!s.checking_view(bike, 7, BIKE_VIEW, start));
        assert!(!s.checking_view(bike, 7, SUSPENDED, start));
        // Command 4 retires the parked view while the close camera settles.
        s.last_sample = None;
        s.invalidate();
        let bee = matches!(bike, Bike::Light | Bike::Ultra);
        assert_eq!(s.checking_view(bike, 7, SUSPENDED, now), bee);
        assert!(!s.checking_view(bike, 7, UNBOUND, now));
        assert!(!s.checking_view(bike, 7, BIKE_VIEW, now));
        assert!(!s.checking_view(bike, 8, SUSPENDED, now));
        assert!(!s.checking_view(Bike::Volta, 7, SUSPENDED, now));
        assert!(s.mounted_header(bike, 7, now).is_none());
        assert!(!s.confirmed_ride(bike, 7, now) && !s.first_ride_draw(now));
        s.announced = true;
        assert!(!s.checking_view(bike, 7, SUSPENDED, now));
        s.announced = false;
        s.fit.stock = true;
        assert!(!s.checking_view(bike, 7, SUSPENDED, now));
        s.fit.stock = false;
        s.fit.trial = false;
        assert!(!s.checking_view(bike, 7, SUSPENDED, now));
        s.fit.trial = true;
        s.mask_receipts = false;
        assert!(!s.checking_view(bike, 7, SUSPENDED, now));
    }
}

#[test]
fn light_seat_check_survives_a_delayed_present_without_claiming_a_mounted_draw() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut s = session(Bike::Light, Mode::Manual);
    assert!(s.require_mask_receipts(Bike::Light, 7));
    s.fit.trial = true;
    let rider = s.update(parked(), true, start).unwrap();
    s.frame = Some(rider.clone());
    for age in [112, 140, 200] {
        assert!(s.header_seat(Bike::Light, 7, at(age)));
        assert!(s.checking_view(Bike::Light, 7, BIKE_VIEW, at(age)));
        assert!(s.mounted_header(Bike::Light, 7, at(age)).is_none());
        assert!(!s.first_ride_draw(at(age)));
    }
    assert!(!s.accepts(&rider, at(140)));
    assert!(!s.header_seat(Bike::Light, 7, at(201)));
    assert!(!s.header_seat(Bike::Volta, 7, at(112))); // same donor
    assert!(!s.header_seat(Bike::Light, 8, at(112)));
    s.frame.as_mut().unwrap().mounted = false;
    assert!(!s.header_seat(Bike::Light, 7, at(112)));
    s.frame.as_mut().unwrap().mounted = true;
    s.frame.as_mut().unwrap().studio = true;
    assert!(!s.header_seat(Bike::Light, 7, at(112)));
}

#[test]
fn ultra_header_survives_the_same_ride_hitch_without_renewing_proof() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let bike = Bike::Ultra;
    let mut s = session(bike, Mode::Manual);
    assert!(s.require_mask_receipts(bike, 7));
    s.fit.trial = true;
    let mut old = s.update(parked(), true, start).unwrap();
    old.contact = true;
    s.frame = Some(old.clone());
    s.acknowledge(&old, at(59));
    s.confirmed = true;
    assert!(s.first_ride_draw(at(60)));
    assert!(s.mounted_header(bike, 7, at(60)).is_none());
    assert!(s.mark_masked(at(60)));
    assert_eq!(s.mounted_header(bike, 7, at(60)), Some(MountedHeader::Fresh));
    assert!(s.confirmed_ride(bike, 7, at(60)));
    // Both presentation paths can see a 122 ms pose with a 63 ms readback.
    // The next script pose arrived at 140 ms with the same proof 81 ms old.
    for age in [122, 140] {
        assert_eq!(s.mounted_header(bike, 7, at(age)), Some(MountedHeader::Hitch));
        assert!(!s.confirmed_ride(bike, 7, at(age)) && !s.owns_image(at(age)));
        assert!(s.mounted_header(Bike::Ember, 7, at(age)).is_none());
        assert!(s.mounted_header(bike, 8, at(age)).is_none());
    }
    let (_, proved) = s.masked_hitch(at(140)).unwrap();
    let mut next = s.update(parked(), true, at(140)).unwrap();
    next.contact = true;
    assert!(s.recover_hitch(&old, proved, &next));
    s.install_ride_pose(next.clone(), false);
    s.confirmed = true;
    assert!(s.mounted_header(bike, 7, at(141)).is_none());
    assert!(s.mark_masked(at(142)));
    assert_eq!(s.mounted_header(bike, 7, at(179)), Some(MountedHeader::Hitch));
    assert!(s.mounted_header(bike, 7, at(180)).is_none());
    assert!(!s.confirmed_ride(bike, 7, at(180)));
    assert_eq!(s.last_pass, Some(at(59)));
    s.acknowledge(&next, at(181));
    assert!(s.confirmed_ride(bike, 7, at(181)));
    s.invalidate();
    assert!(s.mounted_header(bike, 7, at(182)).is_none());
}

#[test]
fn mounting_pair_finishes_only_an_adjacent_masked_picture_without_proving_the_ride() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut s = session(Bike::Light, Mode::Manual);
    assert!(s.require_mask_receipts(Bike::Light, 7));
    s.fit.trial = true;
    let mut stand = s.update(parked(), false, start).unwrap();
    stand.contact = true;
    s.frame = Some(stand.clone());
    s.acknowledge(&stand, at(25));
    s.confirmed = true;
    assert!(s.mark_masked(at(25)));
    let pass = s.last_pass;
    let mut first = s.update(parked(), true, at(100)).unwrap();
    first.contact = true;
    s.last_pass = pass;
    s.confirmed = true;
    s.frame = Some(first);
    assert!(s.mark_masked(at(100)));
    for (ms,speed) in [(127, 0.19), (155, 0.53)] {
        let mut pose = s.update(Sample { speed_mps: speed, ..parked() }, true, at(ms)).unwrap();
        pose.contact = true;
        s.frame = Some(pose);
        assert!(s.mark_masked(at(ms)));
        if ms == 127 { s.previous_ride = s.frame.clone(); }
    }
    let f = s.previous_ride.take().unwrap();
    let now = at(267);
    assert!(!s.accepts(&f, now));
    assert!(s.finish_mount_pair(&f, now));
    s.acknowledge(&f, now);
    assert_eq!(s.last_pass, pass);
    assert!(s.acknowledged.is_none() && !s.mounted_replacement(now));
    assert!(!s.finish_mount_pair(&f, at(276)));
    for case in 0..8 {
        let mut wrong = f.clone();
        match case {
            0 => wrong.sequence -= 1,
            1 => wrong.generation += 1,
            2 => wrong.camera[0] += 2.,
            3 => wrong.transforms[2][12] += 1.,
            4 => wrong.mounted = false,
            5 => wrong.contact = false,
            6 => wrong.studio = true,
            _ => wrong.burnout = true,
        }
        assert!(!s.finish_mount_pair(&wrong, now), "case {case}");
    }
    s.masked = None;
    assert!(!s.finish_mount_pair(&f, now));
}

#[test]
fn repeated_masked_settling_frame_is_display_only_and_requires_an_identical_camera() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for speed in [0.141, 0.21] {
        let mut s = session(Bike::Ultra, Mode::Manual);
        assert!(s.require_mask_receipts(Bike::Ultra, 7));
        s.fit.trial = true;
        let mut f = s.update(Sample { speed_mps: speed, ..parked() }, true, start).unwrap();
        f.contact = true;
        s.frame = Some(f.clone());
        s.acknowledge(&f, at(59));
        s.confirmed = true;
        assert!(s.mark_masked(at(59)));
        assert_eq!(s.finish_stopped_hitch(&f, at(122)), speed <= 0.2);
        assert!(!s.accepts(&f, at(122)) && s.guide(at(122)).is_none());
        assert!(!s.finish_stopped_hitch(&f, at(180)));
        let mut pan = f.clone();
        pan.camera[0] += 0.005;
        assert!(!s.finish_stopped_hitch(&pan, at(122)));
        s.missed(&f, at(123), "zero visible samples");
        assert!(!s.finish_stopped_hitch(&f, at(124)));
    }
}

#[test]
fn confirmed_hitch_needs_a_fresh_rider_pose_and_never_projects_old_motion() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for bike in [Bike::Light, Bike::Ultra, Bike::Ember] {
        for (speed, age, proof_age) in [(0., 127, 72), (42.49, 125, 64)] {
            let mut s = session(bike, Mode::Manual);
            assert!(s.require_mask_receipts(bike, 7));
            s.fit.trial = true;
            let pose = Sample { speed_mps: speed, ..parked() };
            let mut old = s.update(pose, true, start).unwrap();
            old.contact = true;
            s.frame = Some(old.clone());
            let proved = at(age - proof_age);
            s.acknowledge(&old, proved);
            s.confirmed = true;
            assert!(s.mark_masked(proved));
            s.announced = true;
            s.fit.motor_sound = MotorMix::Street;
            let queued = s.guide(proved).unwrap();
            let now = at(age);
            assert!(!s.owns_image(now) && s.guide(now).is_none());
            assert!(!s.accepts(&queued.frame, now));
            assert!(s.repeated_hitch(&queued.frame, now));
            assert_eq!(s.finish_stopped_hitch(&queued.frame, now), speed == 0.);
            s.acknowledge(&queued.frame, now);
            assert_eq!(s.last_pass, Some(proved));
            assert!(s.masked_hitch(proved + FRESH + Duration::from_millis(1)).is_none());
            let next_time = at(age + 1);
            let (old, pass) = s.masked_hitch(next_time).map(|(p, t)| (p.clone(), t)).unwrap();
            let mut moved = pose;
            let dy = speed * 0.12;
            moved.bike[1] += dy;
            moved.camera[1] += dy;
            let mut next = s.update(moved, true, next_time).unwrap();
            next.contact = true;
            assert!(!s.confirmed && s.acknowledged.is_none());
            for case in 0..11 {
                let mut cut = next.clone();
                match case {
                    0 => cut.generation += 1,
                    1 => cut.camera[0] += 1.,
                    2 => cut.camera_forward = [1., 0., 0.],
                    3 => cut.fov_deg += 4.,
                    4 => cut.transforms[2][12] += 0.2,
                    5 => cut.mounted = false,
                    6 => cut.studio = true,
                    7 => cut.contact = false,
                    8 => cut.burnout = true,
                    9 => cut.taken = at(356),
                    _ => cut.asset = session(bike, Mode::Manual).asset,
                }
                assert!(!s.recover_hitch(&old, pass, &cut), "case {case}");
                assert!(s.last_pass.is_none());
            }
            assert!(s.recover_hitch(&old, pass, &next));
            assert!(s.can_continue_motor(3) && !s.can_continue_motor(2));
            s.fit.motor_sound = MotorMix::Solo;
            assert!(!s.can_continue_motor(3));
            s.fit.motor_sound = MotorMix::Street;
            s.announced = false;
            assert!(!s.can_continue_motor(3));
            s.frame = Some(next.clone());
            s.confirmed = true;
            assert!(s.guide(next_time).unwrap().probe_only);
            assert!(s.mark_masked(next_time));
            let guide = s.guide(next_time).unwrap();
            assert!(!guide.probe_only);
            assert_eq!(guide.frame.transforms, next.transforms);
            assert_eq!(guide.frame.camera, moved.camera);
            assert!(!s.status(next_time).drawing && !s.first_ride_draw(next_time));
            s.acknowledge(&old, next_time);
            assert_eq!(s.last_pass, Some(proved));
            assert!(s.masked_hitch(next_time + FRESH + Duration::from_millis(1)).is_none());
            s.acknowledge(&next, at(145));
            assert!(s.status(at(145)).drawing);
        }
    }
}

#[test]
fn ember_hitch_cannot_outlive_its_mask_or_use_a_legacy_bridge() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for receipts in [false, true] {
        let mut s = session(Bike::Ember, Mode::Manual);
        if receipts { assert!(s.require_mask_receipts(Bike::Ember, 7)); }
        s.fit.trial = true;
        let mut f = s.update(parked(), true, start).unwrap();
        f.contact = true;
        s.frame = Some(f.clone());
        s.acknowledge(&f, at(60));
        s.confirmed = true;
        assert!(s.masked_hitch(at(125)).is_none());
        assert!(s.mark_masked(at(80)));
        assert_eq!(s.masked_hitch(at(125)).is_some(), receipts);
        s.masked = None;
        assert!(s.masked_hitch(at(126)).is_none());
    }
}

#[test]
fn expired_unmasked_or_revoked_bike_cannot_resume_after_a_hitch() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for (case, receipts) in (0..9).flat_map(|i| [(i, false), (i, true)]) {
        let mut s = session(Bike::Ultra, Mode::Manual);
        if receipts { assert!(s.require_mask_receipts(Bike::Ultra, 7)); }
        s.fit.trial = true;
        let mut f = s.update(parked(), true, start).unwrap();
        f.contact = true;
        s.frame = Some(f.clone());
        s.acknowledge(&f, at(100));
        s.confirmed = true;
        assert!(s.mark_masked(at(110)));
        s.announced = true;
        assert_eq!(s.mounted_header(Bike::Ultra, 7, at(200)), receipts.then_some(MountedHeader::Hitch));
        assert!(s.mounted_header(Bike::Ultra, 7, at(201)).is_none());
        assert!(s.masked_hitch(at(200)).is_some());
        assert!(s.masked_hitch(at(201)).is_none());
        match case {
            0 => s.masked = None,
            1 => s.invalidate(),
            2 => s.generation += 1,
            3 => s.missed(&f, at(125), "zero visible samples"),
            4 => s.fit.stock = true,
            5 => s.fit.trial = false,
            6 => s.report_interruption(0, "renderer stopped"),
            7 => s.skipped(&f, "missing guide"),
            _ => s.frame.as_mut().unwrap().studio = true,
        }
        assert!(s.masked_hitch(at(130)).is_none(), "case {case}");
        assert!(s.mounted_header(Bike::Ultra, 7, at(130)).is_none(), "case {case}");
        assert!(!s.finish_stopped_hitch(&f, at(130)));
    }
}

#[test]
fn visibility_gaps_do_not_repaint_a_suppressed_bike_or_authorize_a_mount() {
    let now = Instant::now();
    let at = |ms| now + Duration::from_millis(ms);
    let mut s = session(Bike::Ember, Mode::Manual);
    let first = s.update(parked(), false, now).unwrap();
    s.frame = Some(first.clone());
    s.acknowledge(&first, now);
    s.confirmed = true;
    assert!(s.mark_masked(now));
    for ms in (20..=500).step_by(20) {
        assert!(s.owns_image(at(ms)));
        let f = s.update(parked(), false, at(ms)).unwrap();
        s.frame = Some(f.clone());
        assert!(s.mark_masked(at(ms)));
        s.missed(&f, at(ms), "zero visible samples");
        assert!(!s.mount_candidate(at(ms)));
        assert!(!s.status(at(ms)).drawing);
        assert!(!s.guide(at(ms)).unwrap().probe_only);
    }
    // A steady stream of poses without a working graphics pass expires.
    for ms in (520..=700).step_by(20) {
        assert!(s.owns_image(at(ms)));
        let f = s.update(parked(), false, at(ms)).unwrap();
        s.frame = Some(f.clone());
        assert!(s.mark_masked(at(ms)));
        s.skipped(&f, "queue busy");
    }
    assert!(!s.owns_image(at(701)));
}

#[test]
fn ride_and_parking_each_need_their_own_visible_frame() {
    let now = Instant::now();
    for bike in [Bike::Light, Bike::Ultra] {
        let mut s = session(bike, Mode::Manual);
        s.fit.trial = true;
        // Match publish_inner's frame handoff. All samples are inside
        // the freshness window, including the out-of-order completions.
        let mut previous = s.update(parked(), true, now).unwrap();
        s.frame = Some(previous.clone());
        s.acknowledge(&previous, now);
        assert!(s.status(now).drawing);
        for mounted in [false, true, false] {
            let next = s.update(parked(), mounted, now).unwrap();
            s.frame = Some(next.clone());
            assert!(!s.status(now).drawing);
            s.acknowledge(&previous, now);
            assert!(!s.status(now).drawing);
            assert!(!s.approve_mount(bike, 7, now));
            s.acknowledge(&next, now);
            assert!(s.status(now).drawing);
            assert_eq!(s.approve_mount(bike, 7, now), !mounted);
            // A second pose in the same phase must not cause flicker.
            let follow = s.update(parked(), mounted, now).unwrap();
            s.frame = Some(follow.clone());
            assert!(s.status(now).drawing && s.fit.trial);
            previous = follow;
        }
    }
}

#[test]
fn walking_speed_seat_change_only_keeps_the_picture_until_a_new_positive() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for bike in Bike::ALL {
        for seated in [false, true] {
            let mut s = session(bike, Mode::Manual);
            s.fit.trial = true;
            let before = s.update(parked(), seated, at(0)).unwrap();
            s.frame = Some(before.clone());
            s.acknowledge(&before, at(45));
            s.confirmed = true;
            let mut pose = parked();
            pose.camera[1] -= 0.2;
            pose.speed_mps = 0.2;
            let after = s.update(pose, !seated, at(67)).unwrap();
            s.frame = Some(after.clone());
            assert!(s.same_seat_view(at(67)));
            s.confirmed = true; // Presentation only, as in publish_inner.
            assert!(!s.guide(at(68)).unwrap().probe_only);
            assert!(!s.accepts(&before, at(69)));
            s.acknowledge(&before, at(70)); // Stale phase cannot refresh the proof.
            assert!(!s.status(at(70)).drawing && !s.approve_mount(bike, 7, at(70)));
            assert!(!s.first_ride_draw(at(70)));
            assert!(s.same_seat_view(at(165)) && !s.same_seat_view(at(166)));
            s.acknowledge(&after, at(166));
            assert!(s.status(at(166)).drawing && !s.same_seat_view(at(166)));
            assert_eq!(s.first_ride_draw(at(166)), !seated);
            assert_eq!(s.approve_mount(bike, 7, at(166)), seated);
        }
    }
}

#[test]
fn a_fresh_parked_readback_can_continue_the_picture_but_never_approve_a_mount() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for bike in [Bike::Light, Bike::Ultra] {
        for case in 0..18 {
            let mut s = session(bike, Mode::Manual);
            s.fit.trial = true;
            let mut first = s.update(parked(), false, at(0)).unwrap();
            first.contact = case != 1;
            s.frame = Some(first.clone());
            s.frame = s.update(parked(), false, at(33));
            s.acknowledge(&first, at(60));
            assert!(s.status(at(66)).drawing);
            s.confirmed = true;
            // Script updates continue at 33ms. The parked proof itself
            // remains timestamped to the original sample for all authority.
            for tick in [66, 99] {
                s.frame = s.update(parked(), false, at(tick));
            }
            let mut next = s.update(parked(), false, at(132)).unwrap();
            next.contact = true;
            match case {
                2 => next.contact = false,
                3 => next.camera[0] += 0.2,
                4 => next.transforms[2][12] += 0.07,
                5 => next.transforms[0][4] += 0.2,
                6 => next.speed_mps = 0.11,
                7 => next.travel_m = 0.02,
                8 => next.mounted = true,
                9 => next.generation += 1,
                10 => s.confirmed = false,
                11 => s.fit.stock = true,
                12 => s.fit.trial = false,
                13 => s.fit.occluded = true,
                14 => s.last_sample = None,
                15 => next.fov_deg += 2.,
                _ => {}
            }
            s.frame = Some(next.clone());
            if case == 16 { s.missed(&next, at(133), "occluded"); }
            if case == 17 { s.skipped(&next, "missing guide"); }
            assert_eq!(s.continuing_parked_view(at(134)), case == 0, "case {case}");
            assert!(!s.status(at(134)).drawing && !s.approve_mount(bike, 7, at(134)));
            if case == 0 {
                assert!(s.continuing_parked_view(at(180)));
                assert!(!s.continuing_parked_view(at(181))); // readback age 121ms
                let view = s.acknowledged.as_mut().unwrap().view.as_mut().unwrap();
                view.observed = at(110);
                assert!(s.continuing_parked_view(at(200)));
                assert!(!s.continuing_parked_view(at(201))); // original pose age 201ms
                assert!(!s.accepts(&first, at(201)));
            }
        }
    }
}

#[test]
fn a_grounded_manual_preview_can_finish_its_picture_before_the_first_mount() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for (bike, asset) in [(Bike::Ember, ember_rig()), (Bike::Ultra, ultra_rig()), (Bike::Volta, volta_rig())] {
        let mut s = Session::new(bike, 7, Arc::new(asset));
        let pose = SampleV2 { floor_m: -0.482, ..parked().into() };
        let road = Some((1., 0.));
        let first = s.update_road(pose, road, false, at(0)).unwrap();
        assert!(first.contact && !s.fit.trial);
        s.frame = Some(first.clone());
        s.frame = s.update_road(pose, road, false, at(33));
        s.acknowledge(&first, at(60));
        assert!(s.status(at(66)).drawing);
        s.confirmed = true;
        for ms in [66, 99, 132] {
            s.frame = s.update_road(pose, road, false, at(ms));
        }
        assert!(s.continuing_parked_view(at(134)));
        assert!(s.continuing_still_view(at(134), Some(&first)));
        assert!(!s.accepts(&first, at(134)));
        assert!(!s.status(at(134)).drawing && !s.approve_mount(bike, 7, at(134)));
        assert!(!s.fit.trial && !s.continuing_parked_view(at(181)));
        s.frame.as_mut().unwrap().mounted = true;
        assert!(!s.continuing_still_view(at(150), Some(&first)));
        s.frame.as_mut().unwrap().mounted = false;
        s.road = None;
        assert!(!s.continuing_parked_view(at(150)));
        assert!(!s.continuing_still_view(at(150), Some(&first)));
    }
}

#[test]
fn dismount_camera_can_keep_only_the_already_proven_stopped_picture() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let asset = Arc::new(ultra_rig());
    for case in 0..18 {
        let mut s = Session::new(Bike::Ultra, 7, Arc::clone(&asset));
        s.fit.trial = true;
        let pose = SampleV2 { floor_m: -0.486, ..parked().into() };
        let road = Some((1., 0.));
        let rider = s.update_road(pose, road, true, start).unwrap();
        s.frame = Some(rider.clone());
        s.acknowledge(&rider, at(30));
        s.confirmed = case != 1;
        s.frame = s.update_road(pose, road, false, at(60));
        assert_eq!(s.stand_since.is_some(), case != 1);
        // A seated positive is never enough. Require a parked result too.
        assert!(!s.continuing_parked_view(at(60)));
        let ms = match case { 2 => 380, 3 => 381, _ => 275 };
        let queued = ms - 121;
        for tick in (86..queued).step_by(26) {
            s.frame = s.update_road(pose, road, false, at(tick));
        }
        let parked = s.update_road(pose, road, false, at(queued)).unwrap();
        s.frame = Some(parked.clone());
        s.frame = s.update_road(pose, road, false, at(queued+26));
        s.acknowledge(&parked, at(queued+65));
        s.confirmed = true;
        s.frame = s.update_road(pose, road, false, at(queued+80));
        let mut next = pose;
        next.pose.camera[0] += 0.26;
        if case == 4 { next.pose.camera[0] += 0.10; }
        if case == 5 { next.pose.speed_mps = 0.11; }
        if case == 6 { next.floor_m = 0.; }
        let surface = if case == 6 { Some((0., 0.)) } else { road };
        let now = at(ms);
        let mut live = s.update_road(next, surface, false, now).unwrap();
        match case {
            7 => live.transforms[2][12] += 0.06,
            8 => live.generation += 1,
            9 => live.bike = Some(Bike::Light),
            10 => live.fov_deg += 1.1,
            11 => live.camera_forward[1] = 0.995,
            _ => {}
        }
        s.frame = Some(live.clone());
        match case {
            12 => s.invalidate(), // pause or restore
            13 => s.missed(&live, now, "zero visible samples"),
            14 => s.skipped(&live, "missing guide"),
            15 => s.report_interruption(2, "confirmation expired"),
            16 => s.fit.stock = true,
            17 => s.last_sample = None,
            _ => {}
        }
        assert_eq!(s.continuing_parked_view(now), matches!(case, 0 | 2), "case {case}");
        assert!(!s.status(now).drawing && !s.approve_mount(Bike::Ultra, 7, now));
        assert!(!s.continuing_still_view(now, Some(&parked)));
        if matches!(case, 5 | 6 | 12..=15) { assert!(s.stand_since.is_none()); }
        if case == 0 {
            assert!(s.continuing_parked_view(at(queued+185))); // 120 ms since readback
            assert!(!s.continuing_parked_view(at(queued+186)));
        }
    }
}

#[test]
fn between_present_and_parked_tick_only_a_new_completion_can_prevent_expiry() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for dismount in [false, true] {
        let mut s = Session::new(Bike::Ultra, 7, Arc::new(ultra_rig()));
        s.fit.trial = dismount;
        let pose = SampleV2 { floor_m: -0.48, ..parked().into() };
        let sample = |s: &mut Session, mounted, ms| {
            let f = s.update_road(pose, Some((1., 0.)), mounted, at(ms)).unwrap();
            s.frame = Some(f.clone());
            f
        };
        let rider = dismount.then(|| sample(&mut s, true, 0));
        let first = sample(&mut s, false, 26);
        let queued = sample(&mut s, false, 52);
        sample(&mut s, false, 78);
        sample(&mut s, false, 104);
        s.acknowledge(&first, at(115));
        s.confirmed = true;
        sample(&mut s, false, 130);
        // At the next script tick the prior pose is 130 ms old. A
        // between-presents read of the next completed slot is only 104 ms.
        assert!(!s.mount_candidate(at(156)));
        assert!(s.refreshing_parked_view(Bike::Ultra, 7, at(156)));
        assert!(!s.refreshing_parked_view(Bike::Light, 7, at(156)));
        assert!(!s.refreshing_parked_view(Bike::Ultra, 8, at(156)));
        if let Some(old) = rider {
            s.acknowledge(&old, at(156));
            assert!(!s.mount_candidate(at(156)));
        }
        s.acknowledge(&queued, at(156));
        sample(&mut s, false, 156);
        assert!(s.mount_candidate(at(156)));
        assert!(!s.refreshing_parked_view(Bike::Ultra, 7, at(156)));
        // Normal reap sees that same slot again. Neither the 120 ms
        // authority nor the visual-only readback clock can be restarted.
        s.acknowledge(&queued, at(170));
        assert_eq!(s.acknowledged.unwrap().view.unwrap().observed, at(156));
        assert!(!s.mount_candidate(at(173)));
        let blocked = sample(&mut s, false, 182);
        s.missed(&blocked, at(188), "zero visible samples");
        s.acknowledge(&queued, at(189));
        assert!(s.fit.occluded && !s.continuing_parked_view(at(189)));
        assert!(!s.refreshing_parked_view(Bike::Ultra, 7, at(189)));
    }
}

#[test]
fn late_distinct_parked_results_keep_the_same_picture_but_rollback_on_a_miss() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let pose = SampleV2 { floor_m: -0.44, ..parked().into() };
    for (bike, asset) in [(Bike::Ultra, ultra_rig()), (Bike::Volta, volta_rig()), (Bike::Ember, ember_rig())] {
        let mut s = Session::new(bike, 7, Arc::new(asset));
        let mut queue = Vec::new();
        // First readback at 84 ms. Then 126 ms each, like three
        // upstream script frames at 24 Hz. Never repeat a proof.
        for tick in 0..15 {
            let now = at(tick as u64 * 42);
            let frame = s.update_road(pose, Some((1., 0.)), false, now).unwrap();
            queue.push(frame.clone());
            s.frame = Some(frame);
            if tick == 2 {
                s.acknowledge(&queue[0], now);
                assert!(s.mount_candidate(now));
                s.confirmed = true;
            }
            if tick < 3 { continue; }
            assert!(s.continuing_parked_view(now));
            let queued = &queue[tick-3];
            if tick == 3 {
                assert!(!s.accepts(queued, now)); // duplicate of the warmup proof
                continue;
            }
            let mut moved = queued.clone();
            moved.camera[0] += 0.18;
            assert!(!s.accepts(&moved, now));
            assert!(s.accepts(queued, now));
            if tick == 14 {
                s.missed(queued, now, "zero samples");
                assert!(s.fit.occluded && !s.continuing_parked_view(now));
                assert!(!s.accepts(queued, now));
            } else {
                s.acknowledge(queued, now);
                assert_eq!(s.acknowledged.unwrap().sequence, queued.sequence);
                assert!(!s.accepts(queued, now));
                assert!(!s.status(now).drawing && !s.approve_mount(bike, 7, now));
                assert!(s.continuing_parked_view(now));
            }
        }
    }
}

#[test]
fn arming_an_unchanged_stopped_preview_does_not_flash_the_donor_or_prove_the_seat() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let pose = SampleV2 { floor_m: -0.44, ..parked().into() };
    let mut s = Session::new(Bike::Ultra, 7, Arc::new(ultra_rig()));
    let shown = s.update_road(pose, Some((1., 0.)), false, start).unwrap();
    s.frame = Some(shown.clone());
    s.acknowledge(&shown, at(30));
    s.confirmed = true;
    assert!(s.approve_mount(Bike::Ultra, 7, at(50)));
    assert!(!s.guide(at(51)).unwrap().probe_only);
    assert_eq!(s.acknowledged.unwrap().sampled, start);
    let seated = s.update_road(pose, Some((1., 0.)), true, at(63)).unwrap();
    s.frame = Some(seated.clone());
    assert!(s.same_seat_view(at(63)));
    assert!(!s.status(at(63)).drawing);
    s.acknowledge(&shown, at(64));
    assert!(!s.first_ride_draw(at(64)));
    s.acknowledge(&seated, at(82));
    assert!(s.first_ride_draw(at(82)));
}

#[test]
fn a_late_still_guide_can_finish_without_ever_renewing_its_proof() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for mounted in [true, false] {
        let mut s = session(Bike::Light, Mode::Manual);
        s.fit.trial = true;
        let mut first = s.update(parked(), mounted, at(0)).unwrap();
        first.contact = true;
        s.frame = Some(first.clone());
        s.frame = s.update(parked(), mounted, at(50));
        s.acknowledge(&first, at(60));
        s.confirmed = true;
        let mut next = s.update(parked(), mounted, at(130)).unwrap();
        next.contact = true;
        s.frame = Some(next.clone());
        assert!(!s.accepts(&first, at(150)));
        assert!(s.continuing_still_view(at(150), Some(&first)));
        assert_eq!(s.continuing_parked_view(at(150)), !mounted);
        s.acknowledge(&first, at(150));
        assert!(!s.continuing_still_view(at(181), Some(&first)));
        assert!(!s.status(at(181)).drawing);
        for case in 0..6 {
            let mut bad = first.clone();
            match case {
                0 => bad.contact = false,
                1 => bad.burnout = true,
                2 => bad.camera[0] += 0.2,
                3 => bad.mounted = !mounted,
                4 => bad.speed_mps = 0.2,
                _ => bad.generation += 1,
            }
            assert!(!s.continuing_still_view(at(150), Some(&bad)));
        }
        s.frame.as_mut().unwrap().travel_m = 0.02;
        assert!(!s.continuing_still_view(at(150), Some(&first)));
        s.frame = Some(next.clone());
        s.missed(&next, at(151), "zero");
        assert!(!s.continuing_still_view(at(152), Some(&first)));
    }
}

#[test]
fn only_the_last_paired_picture_survives_a_stopped_seat_change() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for bike in [Bike::Light, Bike::Ultra] {
        for mounted in [true, false] {
            let mut s = session(bike, Mode::Manual);
            s.fit.trial = true;
            let first = s.update(parked(), mounted, at(0)).unwrap();
            s.frame = Some(first.clone());
            s.acknowledge(&first, at(20));
            s.confirmed = true;
            let prior = s.update(parked(), mounted, at(33)).unwrap();
            s.frame = Some(prior.clone());
            let next = s.update(parked(), !mounted, at(66)).unwrap();
            s.frame = Some(next.clone());
            assert!(s.same_seat_view(at(66)));
            assert!(!s.finishing_seat_guide(&prior, at(66)));
            s.confirmed = true;
            assert!(s.finishing_seat_guide(&prior, at(69)));
            assert!(!s.finishing_seat_guide(&first, at(69)));
            assert!(!s.finishing_seat_guide(&prior, at(154)));
            assert!(!s.accepts(&prior, at(70)));
            s.acknowledge(&prior, at(71));
            assert!(!s.status(at(72)).drawing);
            assert!(!s.approve_mount(bike, 7, at(72)));
            let mut stale = prior.clone();
            stale.generation += 1;
            assert!(!s.finishing_seat_guide(&stale, at(73)));
            for case in 0..5 {
                let mut moved = next.clone();
                match case {
                    0 => moved.speed_mps = 0.11,
                    1 => moved.travel_m = 0.02,
                    2 => moved.transforms[0][4] += 0.2, // roll
                    3 => moved.transforms[2][12] += 0.08,
                    _ => moved.camera[0] += 1.,
                }
                s.frame = Some(moved);
                assert!(!s.finishing_seat_guide(&prior, at(74)), "case {case}");
            }
            s.frame = Some(next.clone());
            assert!(s.finishing_seat_guide(&prior, at(75)));
            s.acknowledge(&next, at(80));
            assert!(s.status(at(81)).drawing);
            assert!(!s.finishing_seat_guide(&prior, at(81)));
            s.missed(&prior, at(83), "late prior query");
            assert!(s.status(at(84)).drawing);
        }
    }
}

#[test]
fn seat_overlap_cannot_bridge_a_camera_cut_motion_or_a_lost_draw() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    for case in 0..13 {
        let mut s = session(Bike::Volta, Mode::Manual);
        s.fit.trial = true;
        let before = s.update(parked(), false, start).unwrap();
        s.frame = Some(before.clone());
        s.acknowledge(&before, at(20));
        s.confirmed = true;
        let mut p = parked();
        match case {
            0 => p.camera[0] += 1.,
            1 => p.fov_deg += 8.,
            2 => p.bike[0] -= 1.,
            3 => p.speed_mps = 4.,
            4 => p.travel_m = 0.15,
            5 => s.confirmed = false,
            6 => s.invalidate(),
            7 => s.missed(&before, at(29), "occluded"),
            8 => s.generation += 1,
            _ => {}
        }
        let now = at(if case == 9 { 121 } else { 32 });
        let next = s.update(p, true, now).unwrap();
        s.frame = Some(next.clone());
        if case >= 10 {
            assert!(s.same_seat_view(now));
            match case {
                10 => s.skipped(&next, "guide unavailable"),
                11 => s.missed(&next, now, "occluded"),
                _ => {
                    // Bouncing back without a new positive cannot chain leases.
                    s.confirmed = true;
                    s.frame = s.update(parked(), false, now);
                }
            }
        }
        assert!(!s.same_seat_view(now), "case {case}");
    }
}

#[test]
fn mounted_probe_frames_cannot_double_draw_the_donor_during_handoff() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let sample = |s: &mut Session, ms| {
        let frame = s.update(parked(), true, at(ms)).unwrap();
        s.frame = Some(frame);
        // As in publish_inner, decide what the driver script should display
        // before releasing LIVE to a new upscaler dispatch.
        if s.status(at(ms)).drawing {
            s.confirmed = true;
        } else {
            s.report_interruption(1, "zero visible samples");
        }
        s.guide(at(ms)).unwrap()
    };
    let output = |g: &Guide| select_scene(g.probe_only, Some("bike"), Some("original"));
    for bike in Bike::ALL {
        let mut s = session(bike, Mode::Manual);
        s.fit.trial = true;
        let first = sample(&mut s, 0);
        assert_eq!(output(&first), (Some("original"), true));
        s.acknowledge(&first.frame, at(12));
        let shown = sample(&mut s, 33);
        assert_eq!(output(&shown), (Some("bike"), true));

        // A passing car hides the entire bike. It reappears in several
        // queued pictures before the driver script learns of the positive.
        s.missed(&shown.frame, at(40), "zero visible samples");
        let rear = sample(&mut s, 66);
        let mid = sample(&mut s, 99);
        let front = sample(&mut s, 132);
        assert!(!s.confirmed);
        s.acknowledge(&shown.frame, at(137)); // Zero superseded this result.
        assert!(!s.status(at(137)).drawing);
        s.acknowledge(&rear.frame, at(145));
        assert!(s.status(at(145)).drawing);
        assert!(s.guide(at(146)).unwrap().probe_only); // Still before the next script tick.
        let live = sample(&mut s, 165);
        for old in [&rear, &mid, &front] {
            assert_eq!(output(old), (Some("original"), true));
        }
        assert_eq!(output(&live), (Some("bike"), true));
        // The next zero can't turn an already paired replacement into an
        // empty picture. Retire the private query in both cases.
        s.missed(&live.frame, at(172), "zero visible samples");
        assert!(sample(&mut s, 198).probe_only);
        assert_eq!(output(&live), (Some("bike"), true));
        assert!(s.guide(at(198) + FRESH + Duration::from_millis(1)).is_none());
        let rest = s.update(parked(), false, at(231)).unwrap();
        s.frame = Some(rest);
        assert!(s.guide(at(231)).unwrap().probe_only); // The stand needs its own handoff.
    }
}

#[test]
fn parked_orbit_never_composites_stock_and_replacement_during_recovery() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let park = |s: &mut Session, ms| {
        let f = s.update(parked(), false, at(ms)).unwrap();
        s.frame = Some(f);
        if s.asset.mode != Mode::Parked && s.status(at(ms)).drawing {
            s.confirmed = true;
        } else {
            s.report_interruption(2, "confirmation expired");
        }
        s.guide(at(ms)).unwrap()
    };
    let scene = |g: &Guide| select_scene(g.probe_only, Some("replacement"), Some("stock"));
    for bike in Bike::ALL {
        for mode in [Mode::Manual, Mode::Aligned] {
            let mut s = session(bike, mode);
            let first = park(&mut s, 0);
            assert_eq!(scene(&first), (Some("stock"), true));
            s.acknowledge(&first.frame, at(20));
            assert!(s.guide(at(21)).unwrap().probe_only);
            let visible = park(&mut s, 40);
            assert_eq!(scene(&visible), (Some("replacement"), true));
            // An 82 ms hitch can age out the last parked query while
            // consecutive script samples are still individually fresh.
            let expired = park(&mut s, 122);
            assert!(!s.status(at(122)).drawing);
            assert_eq!(scene(&expired), (Some("stock"), true));
            s.acknowledge(&expired.frame, at(140));
            assert!(s.guide(at(141)).unwrap().probe_only);
            let recovered = park(&mut s, 155);
            assert_eq!(scene(&recovered), (Some("replacement"), true));
            // The positive result cannot retroactively repaint older pictures.
            assert_eq!(scene(&expired), (Some("stock"), true));
            s.missed(&recovered.frame, at(170), "zero visible samples");
            assert!(park(&mut s, 185).probe_only);
        }
        // This mode is an intentional static overlay, never a donor swap.
        let mut preview = session(bike, Mode::Parked);
        let first = park(&mut preview, 0);
        assert!(!first.probe_only);
        preview.acknowledge(&first.frame, at(20));
        assert!(!park(&mut preview, 40).probe_only);
        assert!(!preview.confirmed);
    }
}

#[test]
fn probe_submission_and_common_scene_selection_are_independent() {
    // No NR scene means the caller falls back to the original game image.
    for enhanced in [None, Some(2)] {
        assert_eq!(select_scene(true, Some(3), enhanced), (enhanced, true));
        assert_eq!(select_scene(false, Some(3), enhanced), (Some(3), true));
        for probing in [false, true] {
            assert_eq!(select_scene(probing, None, enhanced), (enhanced, false));
        }
    }
}

#[test]
fn mounting_requires_the_same_visible_parked_manual_spawn() {
    let now = Instant::now();
    for bike in [Bike::Light, Bike::Ultra] {
        let other = if bike == Bike::Light { Bike::Ultra } else { Bike::Light };
        let mut s = session(bike, Mode::Manual);
        let frame = s.update(parked(), false, now).unwrap();
        assert!(!s.approve_mount(bike, 7, now));
        s.acknowledge(&frame, now);
        assert!(s.mount_candidate(now));
        assert!(!s.approve_mount(other, 7, now));
        assert!(!s.approve_mount(bike, 8, now));
        assert!(!s.approve_mount(bike, 7, now + FRESH + Duration::from_millis(1)));
        s.fit.occluded = true;
        assert!(!s.approve_mount(bike, 7, now));
        s.fit.occluded = false;
        s.fit.stock = true;
        assert!(!s.approve_mount(bike, 7, now));
        s.fit.stock = false;
        assert!(!s.fit.trial && s.approve_mount(bike, 7, now));
        assert!(s.fit.trial);
        let ridden = s.update(parked(), true, now).unwrap();
        s.acknowledge(&ridden, now);
        assert!(!s.approve_mount(bike, 7, now));
        let parked_again = s.update(parked(), false, now).unwrap();
        s.acknowledge(&parked_again, now);
        assert!(s.approve_mount(bike, 7, now) && s.fit.trial);
        for mode in [Mode::Parked, Mode::Aligned] {
            let mut fixed = session(bike, mode);
            let frame = fixed.update(parked(), false, now).unwrap();
            fixed.acknowledge(&frame, now);
            assert!(!fixed.approve_mount(bike, 7, now));
        }
    }
}

#[test]
fn both_manual_bikes_require_a_parked_render_and_current_confirmation() {
    let now = Instant::now();
    for bike in [Bike::Light, Bike::Ultra] {
        let mut s = session(bike, Mode::Manual);
        assert!(s.update(parked(), true, now).is_none());
        let first = s.update(parked(), false, now).unwrap();
        assert!(s.edit(Adjustment::Trial, 0, now).is_err());
        s.acknowledge(&first, now);
        assert!(s.status(now).drawing);
        s.edit(Adjustment::Height, 1, now).unwrap();
        s.edit(Adjustment::Forward, -1, now).unwrap();
        s.edit(Adjustment::Scale, 1, now).unwrap();
        assert_eq!(s.status(now).wheelbase_mm, 1313);
        let adjusted = s.update(parked(), false, now).unwrap();
        assert!((adjusted.transforms[0][14] - 0.69).abs() < 0.0001);
        assert!((adjusted.transforms[0][13] - 9.99).abs() < 0.0001);
        assert!((adjusted.transforms[0][0] + 1.01).abs() < 0.0001);
        // In-flight commands from before the edit may not authorize a ride.
        s.acknowledge(&first, now);
        assert!(!s.status(now).drawing);
        s.acknowledge(&adjusted, now);
        s.edit(Adjustment::Trial, 0, now).unwrap();
        assert!(s.fit.trial);
        assert!(!s.status(now).drawing);
        let riding = Sample { speed_mps: 4., travel_m: 0.1, steer_rad: 0.2, ..parked() };
        let f = s.update(riding, true, now).unwrap();
        assert!(s.roll.front > s.roll.rear); // equal-radius fixture in a bend
        assert_eq!(f.transforms[0], adjusted.transforms[0]);
        for i in 1..=3 {
            assert_ne!(f.transforms[i], adjusted.transforms[i]);
        }
        assert!(s.edit(Adjustment::Forward, 1, now).is_err());
        s.edit(Adjustment::Trial, 0, now).unwrap();
        assert!(s.update(riding, true, now).is_none());
        assert!(!s.status(now).drawing);
    }
}

#[test]
fn ultra_fit_is_specific_to_the_tested_manual_rig_and_survives_reset() {
    let now = Instant::now();
    let mut asset = ultra_rig();
    let fit = |bike, asset: &Asset| {
        let s = Status::new(bike, asset);
        (s.percent, s.height_cm)
    };
    assert_eq!(fit(Bike::Light, &asset), (100, -32));
    asset.mode = Mode::Aligned;
    assert_eq!(fit(Bike::Ultra, &asset), (100, 0));
    asset.mode = Mode::Parked;
    assert_eq!(fit(Bike::Ultra, &asset), (100, -32));
    asset.mode = Mode::Manual;
    asset.rig.parts.steering.pivot[1] = 0.91;
    assert_eq!(fit(Bike::Ultra, &asset), (100, -32));
    let mut s = Session::new(Bike::Ultra, 7, Arc::new(ultra_rig()));
    let check = |session: &Session| {
        let v = session.status(now);
        assert_eq!((v.percent, v.forward_cm, v.height_cm, v.wheelbase_mm), (92, 0, -46, 1270));
        assert_eq!((v.front_in, v.rear_in, v.ground_cm, v.style), (21, 17, 0, 0));
        assert!(!v.trial && !v.drawing);
        assert_eq!(v.motor_sound, MotorMix::Off);
    };
    check(&s);
    s.update(parked(), false, now).unwrap();
    for setting in [Adjustment::Scale, Adjustment::Height, Adjustment::MotorSound,
        Adjustment::FrontRim, Adjustment::RearRim, Adjustment::Ground, Adjustment::Livery] {
        s.edit(setting, 1, now).unwrap();
    }
    assert_eq!(s.fit.motor_sound, MotorMix::Soft);
    assert_eq!(s.fit.style, 1);
    s.edit(Adjustment::Reset, 0, now).unwrap();
    check(&s);
}

#[test]
fn measured_bees_pick_up_late_street_output_once_without_resetting_the_ride() {
    let now = Instant::now();
    for bike in [Bike::Light, Bike::Ultra] {
        let mut s = Session::new(bike, 7, pack::bundled(bike).unwrap());
        // Simulate the host output appearing without touching shared audio state.
        (s.fit, s.pending_street) = Status::with_output(bike, &s.asset, false, false);
        s.fit.trial = true;
        let f = s.update(Sample { speed_mps: 12., ..parked() }, true, now).unwrap();
        s.acknowledge(&f, now);
        s.refresh_street(false);
        assert!(s.pending_street);
        assert_eq!(s.fit.motor_sound, MotorMix::Off);
        s.refresh_street(true);
        assert!(!s.pending_street);
        assert_eq!(s.fit.motor_sound, MotorMix::Street);
        assert!(s.fit.trial && s.status(now).drawing);
        s.edit(Adjustment::MotorSound, -1, now).unwrap();
        s.refresh_street(true);
        assert_eq!(s.fit.motor_sound, MotorMix::Strong);
    }
}

#[test]
fn late_street_output_respects_manual_choices_including_off() {
    let now = Instant::now();
    for (steps, expected) in [
        ([1, -1], MotorMix::Off),
        ([1, 0], MotorMix::Soft),
        ([1, 1], MotorMix::Strong),
    ] {
        let mut s = Session::new(Bike::Ultra, 7, Arc::new(ultra_rig()));
        (s.fit, s.pending_street) = Status::with_output(s.bike, &s.asset, false, false);
        assert!(s.edit(Adjustment::MotorSound, 1, now).is_err());
        assert!(s.pending_street);
        s.update(parked(), false, now).unwrap();
        for step in steps {
            if step != 0 { s.edit(Adjustment::MotorSound, step, now).unwrap(); }
        }
        assert!(!s.pending_street);
        s.refresh_street(true);
        assert_eq!(s.fit.motor_sound, expected);
        s.edit(Adjustment::Reset, 0, now).unwrap();
        let (defaults, pending) = Status::defaults(s.bike, &s.asset);
        assert_eq!((s.fit.motor_sound, s.pending_street), (defaults.motor_sound, pending));
    }
}

#[test]
fn late_street_output_is_only_pending_for_an_unmet_bee_default() {
    let mut rig = ultra_rig();
    for (available, solo, expected) in [
        (false, true, MotorMix::Off),
        (true, true, MotorMix::Solo),
        (true, false, MotorMix::Street),
    ] {
        let (fit, pending) = Status::with_output(Bike::Ultra, &rig, available, solo);
        assert!(!pending);
        assert_eq!(fit.motor_sound, expected);
    }
    rig.rig.parts.steering.pivot[1] = 0.91;
    for (bike, asset, expected) in [
        (Bike::Ultra, rig, MotorMix::Off),
        (Bike::Volta, volta_rig(), MotorMix::Strong),
        (Bike::Ember, ember_rig(), MotorMix::Strong),
    ] {
        let (fit, pending) = Status::with_output(bike, &asset, false, false);
        assert!(!pending);
        assert_eq!(fit.motor_sound, expected);
    }
}

#[test]
fn solo_starts_only_on_a_measured_rig_with_an_enabled_output_and_explicit_opt_in() {
    for measured in [false, true] {
        for available in [false, true] {
            for requested in [false, true] {
                assert_eq!(MotorMix::initial(measured, available, requested) == MotorMix::Solo,
                    measured && available && requested);
                assert_eq!(MotorMix::initial(measured, available, requested) == MotorMix::Street,
                    measured && available && !requested);
            }
        }
    }
    assert_eq!(MotorMix::Off.step(-1), MotorMix::Solo);
    assert_eq!(MotorMix::Solo.step(1), MotorMix::Off);
    assert_eq!(MotorMix::Strong.step(1), MotorMix::Street);
    assert_eq!(MotorMix::Street.step(1), MotorMix::Solo);
    assert_eq!(MotorMix::Solo.step(-1), MotorMix::Street);
    assert_eq!(MotorMix::Street.step(-1), MotorMix::Strong);
}

#[test]
fn motor_mix_cycles_in_both_directions_without_invalidating_the_ride() {
    let now = Instant::now();
    for bike in [Bike::Light, Bike::Ultra] {
        let mut s = session(bike, Mode::Manual);
        s.fit.trial = true;
        let f = s.update(Sample { speed_mps: 12., ..parked() }, true, now).unwrap();
        s.acknowledge(&f, now);
        for (direction, expected) in [
            (-1, MotorMix::Strong), (1, MotorMix::Off), (1, MotorMix::Soft),
            (1, MotorMix::Strong), (-1, MotorMix::Soft), (-1, MotorMix::Off),
        ] {
            s.edit(Adjustment::MotorSound, direction, now).unwrap();
            assert_eq!(s.fit.motor_sound, expected);
            assert!(s.fit.trial && s.status(now).drawing);
        }
    }
}

fn ember_rig() -> Asset {
    let mut asset = pack::tests::fixture(Bike::Ember, Mode::Manual);
    asset.rig.steering_axis = [0., 0.8910065, -0.4539905];
    let p = &mut asset.rig.parts;
    p.front.pivot = [0., 0.347, 0.745];
    p.front.radius = Some(0.347);
    p.rear.pivot = [0., 0.340, -0.742];
    p.rear.radius = Some(0.340);
    p.steering.pivot = [0., 0.9948094, 0.3902335];
    asset
}

#[test]
fn ember_overlay_requires_the_measured_manual_pack_and_remains_optional() {
    let mut rig = ember_rig();
    for mode in [Mode::Parked, Mode::Aligned] {
        rig.mode = mode;
        assert_eq!(Status::new(Bike::Ember, &rig).motor_sound, MotorMix::Off);
    }
    rig.mode = Mode::Manual;
    rig.rig.parts.steering.pivot[2] += 0.002;
    assert_eq!(Status::new(Bike::Ember, &rig).motor_sound, MotorMix::Off);
    let now = Instant::now();
    let mut s = Session::new(Bike::Ember, 4, Arc::new(ember_rig()));
    s.update(parked(), false, now).unwrap();
    assert_eq!(s.fit.motor_sound, MotorMix::Strong);
    for expected in [MotorMix::Soft, MotorMix::Off] {
        s.edit(Adjustment::MotorSound, -1, now).unwrap();
        assert_eq!(s.fit.motor_sound, expected);
    }
    s.edit(Adjustment::Reset, 0, now).unwrap();
    assert_eq!(s.fit.motor_sound, MotorMix::Strong);
}

#[test]
fn ember_is_a_separate_slot_with_a_private_19_inch_rear_and_no_filter_without_an_output() {
    assert!(!solo_available());
    let bike = Bike::Ember;
    assert_eq!(Bike::from_id(4), Some(bike));
    assert_eq!(bike.model(), Bike::Ultra.model());
    assert_eq!(bike.label(), "Ember MX");
    let mut changed = ember_rig();
    assert_eq!(Status::new(Bike::Ultra, &changed).front_in, 0);
    changed.rig.parts.steering.pivot[2] += 0.002;
    assert_eq!(Status::new(bike, &changed).front_in, 0);
    let fit = profile::Fit {
        bike, percent: 86, forward_cm: 0, height_cm: -47, front_in: 21, rear_in: 19,
        ground_cm: 0, grip_mm: 0, reach_mm: 0, style: 0,
    };
    assert!(fit.valid());
    for other in [Bike::Light, Bike::Ultra, Bike::Volta, Bike::Arctic] {
        assert!(!(profile::Fit { bike: other, ..fit }).valid());
    }
    let now = Instant::now();
    let mut s = Session::new(bike, 4, Arc::new(ember_rig()));
    let original = s.update(parked(), false, now).unwrap();
    assert_eq!((original.front_in, original.rear_in), (21, 19));
    for (direction, expected) in [(1, 2), (1, 4), (-1, 2), (-1, 0)] {
        s.edit(Adjustment::GripHeight, direction, now).unwrap();
        let adjusted = s.update(parked(), false, now).unwrap();
        assert_eq!(adjusted.grip_mm, expected);
        assert_eq!(adjusted.transforms[2..], original.transforms[2..]);
    }
    assert_ne!(s.fit.motor_sound, MotorMix::Street);
    for _ in 0..6 {
        s.edit(Adjustment::MotorSound, 1, now).unwrap();
        assert_ne!(s.fit.motor_sound, MotorMix::Street);
    }
    for (step, expected) in [(1,16), (1,17), (1,19), (-1,17), (-1,16), (-1,19)] {
        s.edit(Adjustment::RearRim, step, now).unwrap();
        let next = s.update(parked(), false, now).unwrap();
        assert_eq!(next.rear_in, expected);
        assert_eq!(next.transforms, original.transforms);
    }
}

#[test]
fn arctic_uses_its_own_manually_fitted_wheels_and_saddle() {
    let bike = Bike::Arctic;
    assert_eq!(Bike::from_id(5), Some(bike));
    assert_eq!(bike.model(), Bike::Ultra.model());
    assert_eq!(bike.label(), "XE Pro R");
    let asset = pack::bundled(bike).unwrap();
    assert_eq!(Status::new(Bike::Ultra, &asset).front_in, 0);
    assert_eq!(Status::new(Bike::Ember, &asset).front_in, 0);
    let mut s = Session::new(bike, 7, asset);
    let now = Instant::now();
    assert_eq!((s.fit.percent, s.fit.height_cm, s.fit.forward_cm), (100, -49, 0));
    assert_eq!(fitting::axle_offsets(&s), 660 | (640 << 16));
    let original = s.update(parked(), false, now).unwrap();
    assert_eq!((original.bike, original.front_in, original.rear_in), (Some(bike), 21, 18));
    assert!((original.transforms[2][13] - original.transforms[3][13] - 1.300).abs() < 1e-5);
    assert!((saddle_z(&original) - parked().bike[2] - 0.380).abs() < 1e-5);
    for (step, expected) in [(1,16), (1,17), (1,18), (-1,17), (-1,16), (-1,18)] {
        s.edit(Adjustment::RearRim, step, now).unwrap();
        let frame = s.update(parked(), false, now).unwrap();
        assert_eq!(frame.rear_in, expected);
        assert_eq!(frame.transforms, original.transforms);
    }
    s.edit(Adjustment::Forward, 1, now).unwrap();
    assert_eq!(fitting::axle_offsets(&s), 670 | (630 << 16));
    s.update(parked(), false, now).unwrap();
    s.edit(Adjustment::Reset, 1, now).unwrap();
    assert_eq!(fitting::axle_offsets(&s), 660 | (640 << 16));
    s.fit.stock = true;
    assert_eq!(fitting::axle_offsets(&s), 0);
    let custom = session(bike, Mode::Manual);
    assert_eq!(custom.fit.front_in, 0);
    assert_eq!(fitting::axle_offsets(&custom), 0);
}

#[test]
fn axle_queries_follow_only_the_reviewed_long_fits() {
    let mut stock = ultra_rig();
    let mut s = Session::new(Bike::Ultra, 19, Arc::new(ultra_rig()));
    assert_eq!(fitting::axle_offsets(&s), 0);
    stock.ultra_1380 = true;
    s = Session::new(Bike::Ultra, 20, Arc::new(stock));
    assert_eq!(fitting::axle_offsets(&s), 700 | (680 << 16));
    s.fit.stock = true;
    assert_eq!(fitting::axle_offsets(&s), 0);
    let mut e = Session::new(Bike::Ember, 21, Arc::new(ember_rig()));
    assert_eq!(fitting::axle_offsets(&e), 772 | (715 << 16));
    e.fit.forward_cm = 60;
    assert_eq!(fitting::axle_offsets(&e), u32::MAX);
    e.fit.forward_cm = -2;
    e.fit.percent = 86;
    assert_eq!(fitting::axle_offsets(&e), 621 | (658 << 16));
}

#[test]
fn ember_length_tracks_both_hubs_without_moving_the_seat_or_scaling_tires() {
    let now = Instant::now();
    let mut s = Session::new(Bike::Ember, 6, Arc::new(ember_rig()));
    for percent in (86..=100).rev() {
        if percent != 100 { s.edit(Adjustment::Scale, -1, now).unwrap(); }
        let f = s.update(parked(), false, now).unwrap();
        let [body, fork, front, rear] = f.transforms;
        let span = 1.487 * percent as f32 * 0.01;
        assert!((front[13] - rear[13] - span).abs() < 2e-6);
        let pair = fitting::axle_offsets(&s);
        assert!((front[13] - 10. - (pair & 0xffff) as f32 * 0.001).abs() < 0.00051);
        assert!((10. - rear[13] - (pair >> 16) as f32 * 0.001).abs() < 0.00051);
        assert_eq!(s.status(now).wheelbase_mm, (span * 1000.).round() as u32);
        assert!((body[13] - body[9] * 0.196 - (10. - 0.196 * 0.86)).abs() < 2e-6);
        assert!((body[14] + body[6] * 0.986 - body[10] * 0.196 - 1.37796).abs() < 2e-6);
        let crown = s.asset.rig.parts.steering.pivot;
        let tip = s.asset.rig.parts.front.pivot;
        for i in 0..3 {
            let hub = fork[12+i] + fork[4+i] * (tip[1] - crown[1]) + fork[8+i] * (tip[2] - crown[2]);
            assert!((hub - front[12+i]).abs() < 2e-6);
        }
        for wheel in [front, rear] {
            assert_eq!(wheel[0].abs(), 1.);
            assert!((wheel[6].abs() - 1.).abs() < 1e-6);
        }
    }
}

#[test]
fn ember_retains_both_tire_contacts_through_load_and_turn() {
    let mut assets = vec![Arc::new(ember_rig())];
    if let Some(dir) = std::env::var_os("VICE_VISOR_TEST_EMBER_DIR") {
        let asset = pack::load(std::path::Path::new(&dir), Bike::Ember).expect("manual Ember MX pack");
        assert_eq!(asset.parts.iter().map(|p| p.vertices.len()).sum::<usize>(), 53_179);
        assert_eq!(asset.parts.iter().map(|p| p.indices.len()).sum::<usize>(), 115_020);
        assets.push(asset);
    }
    let sample = SampleV2 { floor_m: -0.482, ..parked().into() };
    let start = Instant::now();
    for asset in assets {
        let mut s = Session::new(Bike::Ember, 8, asset);
        assert_eq!((s.fit.percent, s.fit.height_cm), (100, -47));
        s.fit.trial = true;
        let loaded = parked().bike[2] - 0.47 + 0.86 * 0.986;
        for ms in (0..=810).step_by(30) {
            let mut pose = sample;
            pose.pose.steer_rad = if ms < 60 { 0. } else { 0.48 * (ms as f32 / 110.).sin() };
            let now = start + Duration::from_millis(ms);
            let f = s.update_road(pose, Some((1., 0.)), ms > 0, now).unwrap();
            assert_eq!((f.front_in, f.rear_in), (21, 19));
            assert!(f.transforms.iter().flatten().all(|x| x.is_finite()));
            wheel_contact(&f, sample.floor_m);
            let m = f.transforms[0];
            let seat = m[14] + 0.986 * m[6] - 0.196 * m[10];
            if ms == 0 { assert!((seat - loaded - 0.062).abs() < 0.0001); }
            if ms >= 420 { assert!((seat - loaded).abs() < 0.0006); }
            s.frame = Some(f);
        }
    }
}

fn volta_rig() -> Asset {
    let mut asset = pack::tests::fixture(Bike::Volta, Mode::Manual);
    let p = &mut asset.rig.parts;
    p.front.pivot = [0., 0.29743, 0.630];
    p.front.radius = Some(0.29743);
    p.rear.pivot = [0., 0.29143, -0.630];
    p.rear.radius = Some(0.29143);
    p.steering.pivot = [0., 0.853, 0.326];
    asset
}

#[test]
fn integrated_controls_follow_the_shared_rider_without_moving_the_crown_or_levers() {
    for (bike, mut asset, center, reach) in [
        (Bike::Ember, ember_rig(), [0.336334, 0.209330, -0.104033], [0.045573, 0.126023, 0.033951]),
        (Bike::Volta, volta_rig(), [0.2925, 0.178, -0.090], [0.063, -0.012, 0.031]),
    ] {
        let vertex = |position| Vertex { position, normal: [0., 0.6, 0.8], rgba: [28,30,34,255] };
        let controls = &mut asset.parts[1].vertices;
        let start = controls.len();
        controls.push(vertex([0.10, 0.2, 0.])); // instrument pad
        controls.push(vertex([0.155, -0.1, 0.08])); // fork
        controls.push(vertex([0.17, 0.15, -0.04])); // bend
        for sign in [-1., 1.] {
            let [x, y, z] = center;
            controls.push(vertex([sign*x, y, z]));
            controls.push(vertex([sign*x, y, z+0.060]));
        }
        fitting::rider_contacts(&mut asset, bike);
        let fitted = &asset.parts[1].vertices[start..];
        assert_eq!(fitted[0].position, [0.10, 0.2, 0.]);
        assert_eq!(fitted[1].position, [0.155, -0.1, 0.08]);
        assert!((dot(fitted[2].normal, fitted[2].normal)-1.).abs() < 1e-6);
        for (pair, sign) in fitted[3..].chunks_exact(2).zip([-1., 1.]) {
            let [x, y, z] = pair[0].position;
            assert!((x*sign - center[0] - reach[0]).abs() < 1e-6);
            assert!((y - center[1] - reach[1]).abs() < 1e-6);
            assert!((z - center[2] - reach[2]).abs() < 1e-6);
            assert!((pair[1].position[2]-z-0.060).abs() < 1e-6);
            assert_eq!(pair[1].normal, [0., 0.6, 0.8]);
            let (span, palm) = if bike == Bike::Ember { (0.86*x.abs(), 0.32844) }
                               else { (x.abs(), 0.357) };
            assert!((span - palm).abs() < 0.002);
        }
    }
}

#[test]
fn volta_uses_its_own_saddle_wheel_contact_and_manual_identity() {
    let bike = Bike::Volta;
    let asset = if let Some(dir) = std::env::var_os("VICE_VISOR_VOLTA_CHECK_DIR") {
        pack::load(std::path::Path::new(&dir), bike).expect("real Volta 72 conversion")
    } else {
        Arc::new(volta_rig())
    };
    assert_eq!(Bike::from_id(3), Some(bike));
    assert_eq!(Status::new(Bike::Light, &asset).front_in, 0);
    let mut s = Session::new(bike, 3, asset);
    let now = Instant::now();
    let f = s.update(parked(), false, now).unwrap();
    assert_eq!(f.bike, Some(bike));
    assert_eq!((f.front_in, f.rear_in), (19, 16));
    let parts = s.asset.rig.parts;
    let floor = |i: usize, radius: f32| f.transforms[i][14] - radius;
    assert!((floor(2, parts.front.radius.unwrap()) - 0.64).abs() < 0.001);
    assert!((floor(3, parts.rear.radius.unwrap()) - 0.64).abs() < 0.001);
    assert!(f.transforms.iter().flatten().all(|x| x.is_finite()));
    s.fit.trial = true;
    let pose = Sample { steer_rad: 0.42, travel_m: 0.5, speed_mps: 12., ..parked() };
    let m = s.update(pose, true, now + Duration::from_millis(40)).unwrap();
    assert!(m.mounted && m.transforms[2] != f.transforms[2] && m.transforms[3] != f.transforms[3]);
}

// Read the physical saddle and contact patches from the submitted transforms,
// independently of the spring state. The seat lies on the rigid hinge line.
fn volta_seat(frame: &Frame) -> f32 {
    let m = frame.transforms[0];
    m[14] + 0.821 * m[6] - 0.113 * m[10]
}

fn wheel_contact(frame: &Frame, floor_m: f32) {
    assert!(frame.contact);
    let parts = frame.asset.rig.parts;
    for (i, wheel) in [(2, parts.front), (3, parts.rear)] {
        let m = frame.transforms[i];
        let tread = m[14] - wheel.radius.unwrap() * (1. - m[2] * m[2]).sqrt();
        let gap = tread - (parked().bike[2] + floor_m);
        assert!((gap + 0.008).abs() < 0.0001, "wheel {i} clearance {gap}");
    }
}

fn saddle_z(f: &Frame) -> f32 {
    let (y, z) = fitting::saddle(f.bike.unwrap());
    let body = f.transforms[0];
    body[14] + y * body[6] + z * body[10]
}

#[test]
fn bundled_suspension_travels_without_scrubbing_a_turned_tire_or_lifting_a_hub() {
    let start = Instant::now();
    for bike in Bike::ALL {
        let asset = pack::bundled(bike).unwrap();
        for steer_rad in [-0.5, 0., 0.5] {
            let mut s = Session::new(bike, 7, Arc::clone(&asset));
            s.fit.trial = true;
            let pose = Sample { steer_rad, ..parked() };
            let sample = SampleV2 { floor_m: -0.45, ..pose.into() };
            let road = Some((1., 0.));
            let empty = s.update_road(sample, road, false, start).unwrap();
            let mut reference = Session::new(bike, 8, Arc::clone(&asset));
            reference.fit.trial = true;
            let loaded = reference.update_road(sample, road, true, start).unwrap();
            let rise = saddle_z(&empty) - saddle_z(&loaded);
            assert!((rise - 0.062).abs() < 0.0001, "{bike:?} {steer_rad} {rise}");
            let mut last = saddle_z(&empty);
            s.frame = Some(empty.clone());
            for (loaded_phase, offset) in [(true, 30), (false, 900)] {
                for tick in 0..=20 {
                    let t = start + Duration::from_millis(offset + tick * 40);
                    let f = s.update_road(sample, road, loaded_phase, t).unwrap();
                    wheel_contact(&f, sample.floor_m);
                    let next = saddle_z(&f);
                    if tick == 0 { assert!((next-last).abs() < 0.00001); }
                    assert!(if loaded_phase { next <= last + 1e-5 } else { next >= last - 1e-5 });
                    // The whole wheel pose, not just the height, must stay
                    // fixed even as the crown moves at steering lock.
                    assert_eq!(f.transforms[2..], loaded.transforms[2..]);
                    let [body, fork, front, rear] = f.transforms;
                    let rig = &asset.rig.parts;
                    let [_, y, z] = rig.rear.pivot;
                    let dy = rig.front.pivot[1] - rig.steering.pivot[1];
                    let dz = rig.front.pivot[2] - rig.steering.pivot[2];
                    for i in 0..3 {
                        let tip = fork[12+i] + fork[4+i]*dy + fork[8+i]*dz;
                        let arm = body[12+i] + body[4+i]*y + body[8+i]*z;
                        assert!((tip-front[12+i]).abs() < 3e-6);
                        assert!((arm-rear[12+i]).abs() < 3e-6);
                    }
                    if loaded_phase && tick == 20 {
                        // Once settled, the entire rider geometry is back
                        // on the originally calibrated pose, grips included.
                        assert_eq!(f.transforms, loaded.transforms);
                    }
                    s.frame = Some(f);
                    last = next;
                }
            }
            assert!((last-saddle_z(&empty)).abs() < 0.0001);
        }
    }
}

#[test]
fn recorded_mandy_stand_lean_does_not_cancel_the_bees_visible_sag() {
    // Measured in the same VODKA 0.7.6 parking space before/after boarding.
    let pose = |floor: f32, pitch: f32, lean: f32| {
        let (p, q) = (pitch, (1. - pitch*pitch).sqrt());
        let (s, c) = lean.to_radians().sin_cos();
        let sample = Sample {
            bike: [0., 0., -floor*c*q], right: [c, -s*p, s*q],
            forward: [0., q, p], up: [-s,-c*p,c*q], ..parked()
        };
        SampleV2 { floor_m: floor, ..sample.into() }
    };
    let start = Instant::now();
    for (bike, standing, on_stand, seated, on_road) in [
        (Bike::Light, pose(-0.47925,-0.02234,15.), -0.00328, pose(-0.48645,-0.02263,2.9), -0.00309),
        (Bike::Ultra, pose(-0.48876,0.02164,15.), 0.00170, pose(-0.48814,0.02399,2.9), -0.00136),
    ] {
        let mut s = Session::new(bike, 7, pack::bundled(bike).unwrap());
        s.fit.trial = true;
        let empty = s.update_road(standing, Some((1.,on_stand)), false, start).unwrap();
        s.frame = Some(empty.clone());
        let mut last = saddle_z(&empty);
        for tick in 1..=24 {
            let f = s.update_road(seated, Some((1.,on_road)), true,
                start + Duration::from_millis(tick*33)).unwrap();
            let next = saddle_z(&f);
            assert!(next-last < 0.012 && last-next < 0.020, "{bike:?} tick {tick} {last} -> {next}");
            if tick > 1 { assert!(next <= last + 1e-5); }
            last = next;
            s.frame = Some(f);
        }
        let mm = (saddle_z(&empty) - last) * 1000.;
        eprintln!("Mandy stand to seated {bike:?} saddle drop {mm:.1} mm");
        assert!((45.0..=75.0).contains(&mm));
    }
    // On the recorded steep Light Bee dismount the downhill fork is
    // already fully extended. Never add a fictitious extra spring stroke,
    // including the moment the next mount regains a shallower grade.
    let mut s = Session::new(Bike::Light, 7, pack::bundled(Bike::Light).unwrap());
    s.fit.trial = true;
    let crest = pose(-0.56165, 0.10667, -15.1);
    let grade = Some((1., -0.11148));
    let empty = s.update_road(crest, grade, false, start).unwrap();
    let mut baseline = Session::new(Bike::Light, 8, Arc::clone(&s.asset));
    baseline.fit.trial = true;
    let loaded = baseline.update_road(crest, grade, true, start).unwrap();
    assert_eq!(empty.transforms, loaded.transforms);
    s.frame = Some(empty);
    let level = pose(-0.47925, 0., 0.);
    let next = start + Duration::from_millis(40);
    let mount = s.update_road(level, Some((1., 0.)), true, next).unwrap();
    let reference = baseline.update_road(level, Some((1., 0.)), true, next).unwrap();
    assert!((saddle_z(&mount) - saddle_z(&reference)).abs() < 1e-5);
}

#[test]
fn volta_loads_on_mount_and_rebounds_without_lifting_either_wheel() {
    let mut assets = vec![Arc::new(volta_rig())];
    for name in ["VICE_VISOR_VOLTA_CHECK_DIR", "VICE_VISOR_SOLSTICE_CHECK_DIR"] {
        if let Some(dir) = std::env::var_os(name) {
            assets.push(pack::load(std::path::Path::new(&dir), Bike::Volta).expect("manual Volta pack"));
        }
    }
    let sample = SampleV2 { floor_m: -0.487, ..parked().into() };
    let road = Some((1., 0.));
    let start = Instant::now();
    let loaded = parked().bike[2] - 0.32 + 0.821;
    for asset in assets {
        let mut s = Session::new(Bike::Volta, 3, asset);
        s.fit.trial = true;
        let empty = s.update_road(sample, road, false, start).unwrap();
        assert!((volta_seat(&empty) - loaded - 0.062).abs() < 0.0001);
        wheel_contact(&empty, sample.floor_m);
        let mut height = volta_seat(&empty);
        s.frame = Some(empty);
        for (mounted, offset, rate) in [(true, 30, 18_f32), (false, 860, 12.)] {
            for ms in (0..800).step_by(30).chain([800]) {
                let now = start + Duration::from_millis(offset + ms);
                let f = s.update_road(sample, road, mounted, now).unwrap();
                assert_eq!(f.mounted, mounted);
                wheel_contact(&f, sample.floor_m);
                let t = rate * ms as f32 / 1000.;
                let residual = (1. + t) * (-t).exp();
                let lift = 0.062 * if mounted { residual } else { 1. - residual };
                let next = volta_seat(&f);
                assert!((next - loaded - lift).abs() < 0.001, "mounted {mounted} at {ms} ms, seat {next}");
                assert!(if mounted { next <= height + 1e-5 } else { next >= height - 1e-5 });
                if mounted && ms >= 390 { assert!((next - loaded).abs() < 0.0006); }
                height = next;
                // Match publish_inner so the next sample sees the actual phase change.
                s.frame = Some(f);
            }
        }
        assert_eq!(s.fit.height_cm, -32);
    }
}

#[test]
fn volta_sag_respects_steering_extension_stops_and_missing_ground() {
    let start = Instant::now();
    let fresh = || {
        let mut s = Session::new(Bike::Volta, 3, Arc::new(volta_rig()));
        s.fit.trial = true;
        s
    };
    let loaded = parked().bike[2] - 0.32 + 0.821;
    let road = Some((1., 0.));
    let mut s = fresh();
    let pose = SampleV2 { floor_m: -0.487, ..parked().into() };
    s.frame = Some(s.update_road(pose, road, false, start).unwrap());
    for (i, steer_rad) in [0., -0.3, -0.6, 0., 0.6, 0.3].into_iter().enumerate() {
        let moving = Sample { steer_rad, speed_mps: 2., travel_m: 0.06, ..parked() };
        let sample = SampleV2 { floor_m: pose.floor_m, ..moving.into() };
        let now = start + Duration::from_millis((i as u64 + 1) * 30);
        let frame = s.update_road(sample, road, true, now).unwrap();
        wheel_contact(&frame, sample.floor_m);
        s.frame = Some(frame);
    }

    // At lock on this plane only the fork runs out of stroke. Extra lift
    // must stop there even though the rear still has 77 mm of droop.
    let turned = Sample { steer_rad: 0.6, ..parked() };
    let mut s = fresh();
    let pair = SampleV2 { floor_m: -0.515, ..turned.into() };
    let limited = s.update_road(pair, road, false, start).unwrap();
    wheel_contact(&limited, pair.floor_m);
    assert!((volta_seat(&limited) - loaded - 0.03236).abs() < 0.0001);
    s.frame = Some(limited);
    let lost = s.update_road(turned.into(), road, false, start + Duration::from_millis(250)).unwrap();
    assert!(!lost.contact && (volta_seat(&lost) - loaded).abs() < 0.0001);

    // At full extension the spring has no spare travel. Never pull the
    // wheels away from their original hard stops to raise the saddle.
    let mut s = fresh();
    let deep = SampleV2 { floor_m: -0.62, ..parked().into() };
    let capped = s.update_road(deep, road, false, start).unwrap();
    assert!((volta_seat(&capped) - loaded).abs() < 0.0001);
    let p = s.asset.rig.parts;
    for (i, wheel) in [(2, p.front), (3, p.rear)] {
        let hub = parked().bike[2] - 0.32 + wheel.pivot[1] - 0.28;
        assert!((capped.transforms[i][14] - hub).abs() < 0.0001);
    }
    let mut s = fresh();
    for ground in [None, road, Some((0., 0.))] {
        let fallback = s.update_road(parked().into(), ground, false, start).unwrap();
        assert!(!fallback.contact && s.road.is_none());
        assert!((volta_seat(&fallback) - loaded).abs() < 0.0001);
    }
}

fn ultra_rig() -> Asset {
    let mut asset = pack::tests::fixture(Bike::Ultra, Mode::Manual);
    let parts = &mut asset.rig.parts;
    parts.front.pivot = [0., 0.3213, 0.69];
    parts.front.radius = Some(0.3213);
    parts.rear.pivot = [0., 0.3273, -0.69];
    parts.rear.radius = Some(0.3273);
    parts.steering.pivot = [0., 0.94878, 0.3734105];
    asset
}

#[test]
fn measured_bikes_cycle_four_independent_rim_pairs_and_reset_to_their_own_fit() {
    let mut light = pack::tests::fixture(Bike::Light, Mode::Manual);
    let parts = &mut light.rig.parts;
    parts.front.pivot = [0., 0.3113, 0.628];
    parts.rear.pivot = [0., 0.3113, -0.628];
    parts.front.radius = Some(0.3113);
    parts.rear.radius = Some(0.3113);
    parts.steering.pivot = [0., 0.872, 0.312];
    let now = Instant::now();
    for (bike, mut asset, start, other) in [
        (Bike::Light, light, (19, 16), (21, 17)),
        (Bike::Ultra, ultra_rig(), (21, 17), (19, 16)),
        (Bike::Volta, volta_rig(), (19, 16), (21, 17)),
    ] {
        for mode in [Mode::Aligned, Mode::Parked] {
            asset.mode = mode;
            let fixed = Status::new(bike, &asset);
            assert_eq!((fixed.front_in, fixed.rear_in), (0, 0));
        }
        asset.mode = Mode::Manual;
        let asset = Arc::new(asset);
        for step in [-1, 1] {
            let mut s = Session::new(bike, 1, Arc::clone(&asset));
            let first = s.update(parked(), false, now).unwrap();
            assert_eq!((first.front_in, first.rear_in), start);
            for (action, expected) in [
                (Adjustment::RearRim, (start.0, other.1)),
                (Adjustment::FrontRim, other),
                (Adjustment::RearRim, (other.0, start.1)),
                (Adjustment::FrontRim, start),
                (Adjustment::FrontRim, (other.0, start.1)),
                (Adjustment::RearRim, other),
                (Adjustment::Reset, start),
            ] {
                s.edit(action, step, now).unwrap();
                let frame = s.update(parked(), false, now).unwrap();
                assert_eq!((frame.front_in, frame.rear_in), expected);
                assert_eq!(frame.transforms, first.transforms);
            }
        }
    }
}

#[test]
fn changing_rims_and_ground_keeps_tires_and_saddle_on_their_own_datums() {
    let mut s = Session::new(Bike::Ultra, 9, Arc::new(ultra_rig()));
    let now = Instant::now();
    let floor = SampleV2 { floor_m: -0.45, ..parked().into() };
    let first = s.update_pose(floor, false, now).unwrap();
    let z = |m: [f32;16], y: f32, fwd: f32| m[14] + y*m[6] + fwd*m[10];
    let seat = |f: &Frame| z(f.transforms[0], 0.910077, -0.16);
    let near = |a: f32, b: f32| assert!((a - b).abs() < 0.00001, "{a} vs {b}");
    for front in [21, 19] {
        for rear in [17, 16] {
            let f = s.update(parked(), false, now).unwrap();
            assert_eq!((f.front_in, f.rear_in), (front, rear));
            near(f.transforms[2][14] - 0.3213, 0.55);
            near(f.transforms[3][14] - 0.3273, 0.55);
            near(z(f.transforms[0], 0.3273, -0.69), f.transforms[3][14]);
            near(z(f.transforms[1], 0.3213-0.94878, 0.69-0.3734105), f.transforms[2][14]);
            near(seat(&f), seat(&first));
            s.edit(Adjustment::RearRim, 1, now).unwrap();
        }
        s.edit(Adjustment::FrontRim, 1, now).unwrap();
    }
    s.edit(Adjustment::Ground, -1, now).unwrap();
    let lower = s.update(parked(), false, now).unwrap();
    near(lower.transforms[3][14] - 0.3273, 0.54);
    near(seat(&lower), seat(&first));
    s.edit(Adjustment::Height, 1, now).unwrap();
    let raised = s.update(parked(), false, now).unwrap();
    near(raised.transforms[2][14] - 0.3213, 0.54);
    near(seat(&raised), seat(&first) + 0.01);
    s.acknowledge(&raised, now);
    s.edit(Adjustment::Trial, 0, now).unwrap();
    let moving = SampleV2 { floor_m: -0.60, pose: Sample { speed_mps: 9., ..parked() }, ..floor };
    s.update_pose(moving, true, now).unwrap();
    assert_eq!(s.floor_m, Some(-0.45));
    assert!(s.edit(Adjustment::Ground, -1, now).is_err());
}

#[test]
fn grade_reaches_both_ultra_wheels_without_moving_the_rider_or_following_a_jump() {
    let now = Instant::now();
    for slope in [0.06_f32, 0., -0.06] {
        let mut s = Session::new(Bike::Ultra, 10, Arc::new(ultra_rig()));
        let sample = SampleV2 { floor_m: -0.47183526, ..parked().into() };
        let baseline = s.update_pose(sample, false, now).unwrap();
        assert!(!baseline.contact);
        let frame = s.update_road(sample, Some((1., slope)), false, now).unwrap();
        assert!(frame.contact);
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.00001, "{a} vs {b}");
        let saddle = |f: &Frame| {
            let m = f.transforms[0];
            m[14] + m[6] * 0.910077 - m[10] * 0.16
        };
        // A measured parked suspension now has 62 mm of free extension.
        // The loaded datum remains identical at every road grade.
        near(saddle(&frame), saddle(&baseline) + 0.062);
        let mut seated = Session::new(Bike::Ultra, 11, Arc::new(ultra_rig()));
        seated.fit.trial = true;
        let loaded = seated.update_road(sample, Some((1., slope)), true, now).unwrap();
        near(saddle(&loaded), saddle(&baseline));
        for (part, radius) in [(2, 0.3213), (3, 0.3273)] {
            let m = frame.transforms[part];
            let pavement = 1. + sample.floor_m + slope * (m[13] - 10.);
            near(m[14] - radius * (1. + slope*slope).sqrt(), pavement - 0.008);
        }
        let step = |ms| now + Duration::from_millis(ms);
        let same = s.update_road(parked().into(), Some((1., 0.)), false, step(100)).unwrap();
        assert_eq!(same.transforms, frame.transforms);
        let airborne = s.update_road(parked().into(), Some((0., 0.)), false, step(120)).unwrap();
        assert!(!airborne.contact && s.road.is_none());
        assert_eq!(airborne.transforms, baseline.transforms);
        s.update_road(sample, Some((1., slope)), false, step(140)).unwrap();
        s.update_road(parked().into(), Some((1., 0.)), false, step(400)).unwrap();
        assert!(s.road.is_none());
    }
}

#[test]
fn extending_a_moving_front_fork_follows_pavement_without_pinning_a_wheelie() {
    let now = Instant::now();
    let mut s = Session::new(Bike::Ultra, 11, Arc::new(ultra_rig()));
    s.fit.trial = true;
    let at = |ms| now + Duration::from_millis(ms);
    for (ms, speed, pitch) in [(0, 3.9, 0_f32), (40, 4.1, 0.05), (80, 18., 0.088), (120, 26., -0.048)] {
        let (sin, cos) = pitch.sin_cos();
        let pose = Sample { forward: [0.,cos,sin], up: [0.,-sin,cos],
            speed_mps: speed, travel_m: speed * 0.04, ..parked() };
        let motion = SampleV2 { floor_m: -0.44 / cos, ..pose.into() };
        let f = s.update_road(motion, Some((1., -sin/cos)), true, at(ms)).unwrap();
        for (i,r) in [(2,0.3213), (3,0.3273)] {
            let gap = f.transforms[i][14] - r - 0.56;
            assert!((gap + 0.008).abs() < 0.001, "wheel {i} speed {speed} gap {gap}");
        }
        assert!(f.contact);
        assert!(s.floor_m.is_none(), "riding must not change parked calibration");
    }
    let rolling = Sample { speed_mps: 18., travel_m: 0.3, ..parked() };
    s.update_road(rolling.into(), Some((1., 0.)), true, at(137)).unwrap();
    assert!(s.road.unwrap().slope.abs() < 0.001);
    s.update_road(rolling.into(), Some((1., 0.)), true, at(211)).unwrap();
    assert!(s.road.is_none());
    let airborne = s.update_road(rolling.into(), Some((0., 0.)), true, at(215)).unwrap();
    assert!(!airborne.contact && s.road.is_none());
}

#[test]
fn rolling_lean_follows_the_road_until_the_bike_loses_contact() {
    let mut s = Session::new(Bike::Ultra, 12, Arc::new(ultra_rig()));
    s.fit.trial = true;
    let now = Instant::now();
    for degrees in [-30_f32, 30., 38.] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let pose = Sample { right: [cos, 0., -sin], up: [sin, 0., cos],
            speed_mps: 12., travel_m: 0.3, ..parked() };
        let motion = SampleV2 { floor_m: -0.44 / cos, ..pose.into() };
        let f = s.update_road(motion, Some((1., 0.)), true, now).unwrap();
        if degrees == 38. {
            assert!(!f.contact && s.road.is_none());
            continue;
        }
        assert!(f.contact);
        for (i, r) in [(2, 0.3213), (3, 0.3273)] {
            let gap = f.transforms[i][14] - r * cos - 0.56;
            assert!((gap + 0.008 * cos).abs() < 0.001, "wheel {i}, lean {degrees}, gap {gap}");
        }
        let air = s.update_road(pose.into(), Some((0., 0.)), true, now).unwrap();
        assert!(!air.contact && s.road.is_none());
    }
}

#[test]
fn side_stand_requires_a_recent_pair_and_never_changes_upright_calibration() {
    let now = Instant::now();
    for lean in [-25_f32, 25., 38.] {
        let mut s = Session::new(Bike::Ultra, 23, Arc::new(ultra_rig()));
        let (sin, cos) = lean.to_radians().sin_cos();
        let pose = Sample { right: [cos, 0., -sin], up: [sin, 0., cos], ..parked() };
        let pair = SampleV2 { floor_m: -0.40 / cos, ..pose.into() };
        let at = |ms| now + Duration::from_millis(ms);
        let grounded = Some((1., 0.));
        assert!(!s.update_road(pose.into(), grounded, false, now).unwrap().contact);
        let f = s.update_road(pair, grounded, false, at(10)).unwrap();
        if lean == 38. {
            assert!(!f.contact && s.road.is_none());
            continue;
        }
        assert!(f.contact && s.floor_m.is_none());
        assert!(s.update_road(pose.into(), grounded, false, at(130)).unwrap().contact);
        assert!(!s.update_road(pose.into(), grounded, false, at(251)).unwrap().contact);
        assert!(s.update_road(pair, grounded, false, at(270)).unwrap().contact);
        assert!(!s.update_road(pose.into(), Some((0., 0.)), false, at(280)).unwrap().contact);
        assert!(s.road.is_none() && s.floor_m.is_none());
    }
}

#[test]
fn steering_during_acceleration_keeps_both_treads_on_the_road() {
    let dir = std::env::var_os("VICE_VISOR_BIKE_CHECK_DIR").map(std::path::PathBuf::from);
    let now = Instant::now();
    for bike in [Bike::Ultra, Bike::Light] {
        let asset = match &dir {
            Some(root) => pack::load(root, bike).unwrap(),
            None if bike == Bike::Ultra => Arc::new(ultra_rig()),
            None => continue,
        };
        let mut s = Session::new(bike, 19, asset);
        if s.fit.front_in == 0 { continue; }
        s.fit.trial = true;
        let clearance = if bike == Bike::Ultra { 0.44 } else { 0.39 };
        let mut low = f32::INFINITY;
        let mut high = f32::NEG_INFINITY;
        for lean in [-25_f32, 0., 25.] {
            let (sl, cl) = lean.to_radians().sin_cos();
            for pitch in [-0.06_f32, 0., 0.07] {
                let (sp, cp) = pitch.sin_cos();
                for steer_rad in [-0.30, 0., 0.30] {
                    let pose = Sample {
                        right: [cl, sl*sp, -sl*cp], forward: [0., cp, sp], up: [sl, -cl*sp, cl*cp],
                        speed_mps: 15., travel_m: 0.25, steer_rad, ..parked()
                    };
                    let motion = SampleV2 { floor_m: -clearance / pose.up[2], ..pose.into() };
                    let f = s.update_road(motion, Some((1., -sp / pose.up[2])), true, now).unwrap();
                    assert!(f.contact);
                    for (i, wheel) in [(2, s.asset.rig.parts.front), (3, s.asset.rig.parts.rear)] {
                        let m = f.transforms[i];
                        let road = 1. - clearance;
                        let gap = if dir.is_some() {
                            // Check the rendered tread, including the knobs and the wheel spin.
                            f.asset.parts[i].vertices.iter().map(|v| {
                                let [x,y,z] = v.position;
                                m[2]*x + m[6]*y + m[10]*z + m[14] - road
                            }).fold(f32::INFINITY, f32::min)
                        } else {
                            m[14] - wheel.radius.unwrap() * (1. - m[2]*m[2]).sqrt() - road
                        };
                        low = low.min(gap);
                        high = high.max(gap);
                        assert!((-0.035..=0.002).contains(&gap),
                            "{bike:?} wheel {i}, lean {lean}, pitch {pitch}, steer {steer_rad}, gap {gap}");
                    }
                }
            }
        }
        eprintln!("{bike:?} tread clearance over 54 samples: {:.1} to {:.1} mm", low*1000., high*1000.);
    }
}

#[test]
fn invalid_v3_contact_is_rejected_and_fixed_packages_cannot_claim_shadows() {
    let mut s = session(Bike::Light, Mode::Aligned);
    let now = Instant::now();
    let sample = SampleV2 { floor_m: -0.4, ..parked().into() };
    for road in [(0.,0.), (1.,0.13), (1.,f32::NAN), (f32::NAN,0.), (2.,0.)] {
        assert!(s.update_road(sample, Some(road), true, now).is_none());
    }
    assert!(s.update_road(parked().into(), Some((1.,0.05)), true, now).is_none());
    let f = s.update_road(sample, Some((1.,0.01)), true, now).unwrap();
    assert!(!f.contact && s.road.is_none());
}

#[test]
fn burnout_turns_only_rear_and_rejects_invalid_extended_inputs() {
    let mut s = session(Bike::Light, Mode::Aligned);
    let now = Instant::now();
    let before = s.update(parked(), true, now).unwrap();
    let spin = SampleV2 { pose: parked(), rear_travel_m: 0.23, floor_m: 0., burnout: 1. };
    let after = s.update_pose(spin, true, now).unwrap();
    assert_eq!(after.transforms[..3], before.transforms[..3]);
    assert_ne!(after.transforms[3], before.transforms[3]);
    assert!(after.burnout);
    let stopped = s.update(parked(), true, now).unwrap();
    assert_eq!(stopped.transforms, after.transforms);
    assert!(!stopped.burnout);
    assert!(s.update_pose(spin, false, now).is_none());
    for bad in [
        SampleV2 { rear_travel_m: f32::NAN, ..spin },
        SampleV2 { floor_m: -15., ..spin },
        SampleV2 { burnout: 0., ..spin },
        SampleV2 { burnout: f32::INFINITY, ..spin },
        SampleV2 { rear_travel_m: 9., ..spin },
    ] {
        assert!(s.update_pose(bad, true, now).is_none());
    }
}

#[test]
fn another_trial_can_confirm_the_new_fit_without_respawning() {
    let now = Instant::now();
    let mut s = session(Bike::Ultra, Mode::Manual);
    for _ in 0..2 {
        let parked_frame = s.update(parked(), false, now).unwrap();
        s.acknowledge(&parked_frame, now);
        s.edit(Adjustment::Trial, 0, now).unwrap();
        assert_eq!(s.reported, 1);
        let riding = Sample { speed_mps: 4., travel_m: 0.1, ..parked() };
        let f = s.update(riding, true, now).unwrap();
        s.acknowledge(&f, now);
        assert_eq!(s.reported, 1 | 4);
        s.edit(Adjustment::Trial, 0, now).unwrap();
        s.update(parked(), false, now).unwrap();
        s.edit(Adjustment::Height, -1, now).unwrap();
        s.acknowledge(&f, now);
        assert!(!s.status(now).drawing);
    }
}

#[test]
fn parked_and_aligned_packages_have_distinct_mount_behavior() {
    let now = Instant::now();
    let mut p = session(Bike::Light, Mode::Parked);
    let f = p.update(parked(), false, now).unwrap();
    p.acknowledge(&f, now);
    assert!(p.edit(Adjustment::Trial, 0, now).is_err());
    assert!(p.update(parked(), true, now).is_none());
    assert!(p.update(Sample { speed_mps: 1., ..parked() }, false, now).is_none());
    let mut a = session(Bike::Ultra, Mode::Aligned);
    assert!(a.update(parked(), true, now).is_some());
    assert!(a.edit(Adjustment::Reset, 0, now).is_err());
    a.edit(Adjustment::Compare, 0, now).unwrap();
    assert!(a.update(parked(), true, now).is_none());
    assert!(a.fit.stock);
}

#[test]
fn delayed_render_cannot_hide_the_wrong_bike_or_renew_a_stale_frame() {
    let now = Instant::now();
    let late = now + FRESH + Duration::from_millis(1);
    let mut s = session(Bike::Light, Mode::Manual);
    let f = s.update(parked(), false, now).unwrap();
    let mut wrong = f.clone();
    wrong.generation = 6;
    s.acknowledge(&wrong, now);
    let mut other = session(Bike::Ultra, Mode::Manual);
    other.update(parked(), false, now).unwrap();
    other.acknowledge(&f, now);
    assert!(!other.status(now).drawing && !s.status(now).drawing);
    s.acknowledge(&f, late);
    assert!(!s.status(late).drawing);
    assert!(s.edit(Adjustment::Trial, 0, late).is_err());
    s.invalidate();
    assert!(!s.accepts(&f, now));
}

#[test]
fn slow_present_keeps_the_confirmed_rider_with_the_matching_picture() {
    let start = Instant::now();
    for bike in [Bike::Light, Bike::Ultra] {
        let mut s = session(bike, Mode::Manual);
        s.fit.trial = true;
        let mut frames = Vec::new();
        // Warm up the first handoff with a fresh GPU result, then simulate
        // a 144-frame capture where the upscaler pose is three ticks old.
        // At 42 ms/present the pose is 126 ms old and the previous proof
        // is for a sample taken 168 ms ago, but the proof itself is fresh.
        for tick in 0..148 {
            let now = start + Duration::from_millis(42 * tick as u64);
            let next = s.update(parked(), true, now).unwrap();
            s.frame = Some(next.clone());
            frames.push(next);
            if tick == 2 {
                s.acknowledge(&frames[0], now);
                assert!(s.status(now).drawing);
                s.confirmed = true;
            }
            if tick >= 3 {
                assert!(s.status(now).drawing, "{bike:?} lost its handoff on {tick}");
            }
            if tick >= 4 {
                let paired = &frames[tick - 3];
                assert!(s.accepts(paired, now));
                s.acknowledge(paired, now);
                assert_eq!(s.acknowledged.unwrap().sequence, paired.sequence);
            }
        }
    }
}

#[test]
fn queued_visibility_requires_uninterrupted_ride_pose_and_positive_results() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let ready = |mounted: bool| {
        let mut s = session(Bike::Ultra, Mode::Manual);
        s.fit.trial = true;
        let first = s.update(parked(), mounted, at(0)).unwrap();
        s.frame = Some(first.clone());
        let queued = s.update(parked(), mounted, at(40)).unwrap();
        s.frame = Some(queued.clone());
        s.acknowledge(&first, at(80));
        s.confirmed = true;
        let current = s.update(parked(), mounted, at(120)).unwrap();
        s.frame = Some(current);
        (s, first, queued)
    };
    let (parked_bike, _, parked_frame) = ready(false);
    assert!(!parked_bike.status(at(121)).drawing);
    assert!(!parked_bike.accepts(&parked_frame, at(168)));

    let (mut s, first, queued) = ready(true);
    s.confirmed = false;
    assert!(!s.status(at(168)).drawing);
    assert!(!s.accepts(&queued, at(168)));
    s.confirmed = true;
    assert!(s.accepts(&queued, at(168)));
    // A repeat of the same positive cannot keep the handoff alive.
    s.acknowledge(&first, at(168));
    assert!(!s.status(at(201)).drawing && !s.accepts(&queued, at(201)));
    s.acknowledge(&queued, at(201));
    assert!(!s.status(at(201)).drawing);

    for skip in [false, true] {
        let (mut s, _, queued) = ready(true);
        if skip { s.skipped(&queued, "missing guides"); }
        else { s.missed(&queued, at(168), "zero visible samples"); }
        s.acknowledge(&queued, at(169));
        assert!(!s.status(at(169)).drawing);
        assert_eq!(s.status(at(169)).occluded, !skip);
    }
    let (mut s, _, queued) = ready(true);
    s.acknowledge(&queued, at(168));
    // Absolute age limit wins even when the readback and rider are recent.
    let recent = s.update(parked(), true, at(200)).unwrap();
    s.frame = Some(recent);
    assert!(s.status(at(240)).drawing);
    assert!(!s.status(at(241)).drawing);
    let resumed = s.update(parked(), true, at(321)).unwrap();
    s.frame = Some(resumed);
    assert!(s.acknowledged.is_none());
    assert!(!s.accepts(&queued, at(321)));
}

#[test]
fn ride_pair_exercises_park_mount_lean_turn_reverse_and_restore() {
    // A bench run can opt into the exact private packs the runner will
    // read. Public CI always exercises the same logic on synthetic meshes.
    let dir = std::env::var_os("VICE_VISOR_BIKE_CHECK_DIR").map(std::path::PathBuf::from);
    let now = Instant::now();
    for (index, bike) in [Bike::Light, Bike::Ultra].into_iter().enumerate() {
        let model = match dir.as_ref() {
            Some(root) => pack::load(root, bike)
                .unwrap_or_else(|why| panic!("{} cannot load: {why}", bike.label())),
            None => Arc::new(pack::tests::fixture(bike, Mode::Manual)),
        };
        let mode = model.mode;
        assert_ne!(mode, Mode::Parked, "parked-only packs cannot be used in a ride trial");
        let mut s = Session::new(bike, index as u32 + 1, model);
        let still = s.update(parked(), false, now).unwrap();
        s.acknowledge(&still, now);
        assert_eq!(s.reported, 1);
        let length = s.status(now).wheelbase_mm;
        assert!((500..=2800).contains(&length));
        if mode == Mode::Manual {
            s.edit(Adjustment::Trial, 0, now).unwrap();
        }
        let mut last = still;
        for (i, d) in [0.15, 0.25, -0.25, -0.15].into_iter().enumerate() {
            let t = now + Duration::from_millis(16 * (i as u64 + 1));
            let sample = Sample {
                right: [0.8,0.,-0.6], up: [0.6,0.,0.8], speed_mps: 12.,
                steer_rad: 0.25, travel_m: d, ..parked()
            };
            let draw = s.update(sample, true, t).unwrap();
            assert!(draw.transforms.iter().flatten().all(|n| n.is_finite()));
            assert_ne!(last.transforms[2], draw.transforms[2]);
            assert_ne!(last.transforms[3], draw.transforms[3]);
            s.acknowledge(&draw, t);
            assert!(s.status(t).drawing);
            last = draw;
        }
        assert_eq!(s.reported, 1 | 4);
        s.edit(Adjustment::Compare, 0, last.taken).unwrap();
        s.acknowledge(&last, last.taken);
        assert!(!s.status(last.taken).drawing && s.status(last.taken).stock);
        assert!(s.update(parked(), true, last.taken).is_none());
        println!("{} / {mode:?} / {length} mm / four transforms checked", bike.label());
    }
}

#[test]
fn daylight_tracks_story_time_and_disables_on_bad_or_missing_input() {
    for second in [-1., 0., 21600., 28800., 68400., 86399., 86400., f32::NAN, f32::INFINITY] {
        assert!(daylight(second, 1.).is_none());
    }
    for bad in [0., -1., 1.1, f32::NAN] {
        assert!(daylight(43200., bad).is_none());
    }
    let (east, strength) = daylight(36000., 0.4).unwrap();
    let (west, _) = daylight(60000., 1.).unwrap();
    assert_eq!(strength, 0.4);
    assert!(east[0] > 0. && west[0] < 0. && (east[2] - west[2]).abs() < 0.0001);
    let (noon, _) = daylight(48000., 1.).unwrap();
    assert!(noon[0].abs() < 0.0001 && noon[1] < 0. && noon[2] > east[2]);
    for v in [east, west, noon] {
        assert!((v.iter().map(|x| x*x).sum::<f32>() - 1.).abs() < 0.0001);
    }
    // Native rider silhouettes on the same shoulder. Match the direction
    // and elevation within the uncertainty of the rider pose and bank.
    for (hour, observed) in [
        (10., [0.85, -0.14, 0.51]), (12., [0.42, -0.31, 0.85]),
        (13., [0.15, -0.32, 0.94]), (14., [-0.28, -0.26, 0.93]),
        (16., [-0.74, -0.22, 0.64]), (17., [-0.89, -0.14, 0.43]),
    ] {
        let (dir, _) = daylight(hour * 3600., 1.).unwrap();
        for (actual, reference) in dir.into_iter().zip(observed) {
            assert!((actual - reference).abs() < 0.10, "{hour}h {dir:?}");
        }
    }
}

#[test]
fn post_present_poll_defers_while_the_script_owns_the_session() {
    let mut s = session(Bike::Light, Mode::Aligned);
    let f = s.update(parked(), true, Instant::now()).unwrap();
    let _script = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    assert!(!complete(&f, Ok(()), true));
    assert!(!complete(&f, Err("zero visible samples"), true));
}

#[test]
fn skipped_frames_revoke_visibility_without_starving_newer_work() {
    let now = Instant::now();
    let mut s = session(Bike::Ultra, Mode::Aligned);
    let first = s.update(parked(), true, now).unwrap();
    let next = s.update(parked(), true, now).unwrap();
    s.acknowledge(&first, now);
    let mut other = first.clone();
    other.generation += 1;
    s.skipped(&other, "wrong generation");
    assert!(s.status(now).drawing);
    s.skipped(&next, "busy");
    assert_eq!(s.status(now).waiting, "busy");
    s.acknowledge(&first, now);
    assert!(!s.status(now).drawing && !s.status(now).occluded);
    s.acknowledge(&next, now);
    s.missed(&first, now, "zero visible samples");
    s.skipped(&first, "stale");
    assert!(s.status(now).drawing);
    s.missed(&next, now, "outside camera frustum");
    s.skipped(&next, "busy");
    s.acknowledge(&next, now);
    assert!(!s.status(now).drawing && s.status(now).occluded);
    assert_eq!(s.status(now).waiting, "outside camera frustum");
    let newer = s.update(parked(), true, now).unwrap();
    s.acknowledge(&newer, now);
    assert!(s.status(now).drawing && !s.status(now).occluded);
    assert_eq!(s.status(now).waiting, WAIT_FOR_GUIDES);
}

#[test]
fn bad_pose_never_poisons_last_wheel_angle() {
    let mut s = session(Bike::Ultra, Mode::Aligned);
    let now = Instant::now();
    for sample in [
        Sample { camera_up:[0.;3], ..parked() },
        Sample { forward:[0.,-1.,0.], ..parked() },
        Sample { travel_m: f32::NAN, ..parked() },
        Sample { fov_deg: 180., ..parked() },
        Sample { steer_rad: f32::INFINITY, ..parked() },
        Sample { bike:[1e10,0.,0.], ..parked() },
    ] {
        assert!(s.update(sample, true, now).is_none());
    }
    assert_eq!(s.roll.front, 0.);
    assert_eq!(s.sequence, 0);
}

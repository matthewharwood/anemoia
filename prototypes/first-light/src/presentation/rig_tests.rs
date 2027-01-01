//! Pose checks run without a display or a save. Synthetic offsets isolate
//! the solver. The integration cases read the actual survey and actor setup.
use super::*;
use first_light::{Command, Data, Game, Turn};

const DT: f32 = 1. / HZ as f32;

fn field(turn: Turn) -> Play {
    let data = Data::bundled().unwrap();
    let mut game = Game::new(&data, 7, 1);
    game.apply(&data, Command::Delve(false)).unwrap();
    game.apply(&data, Command::Steer(turn)).unwrap();
    Play::new(data, game, std::path::PathBuf::new(), None)
}
fn close(a: Vec3, b: Vec3) {
    assert!(a.distance(b) < 0.0005, "{a:?} vs {b:?}");
}

#[test]
fn world_pins_survive_a_turn_and_speed_changes_at_two_scales() {
    for scale in [0.65, 1.35] {
        let bind = Bind {
            hip: actors::BIND.hip * scale,
            ankle: actors::BIND.ankle * scale,
            ..actors::BIND
        };
        let mut gait = Gait::default();
        let mut previous = [None::<Transform>; 2];
        let mut samples = [0; 2];
        let mut mark = Transform::IDENTITY;
        let mut worst = 0_f32;
        for tick in 0..=480 {
            let speed = [1.1, 4., 7., 2.5, 3.][tick / 120];
            mark.rotation = Quat::from_rotation_y(tick as f32 * 0.013);
            mark.translation += mark.rotation * Vec3::Z * (speed * scale * DT);
            let step = gait.advance(&bind, mark, DT, 1., Leap::default());
            for (i, foot) in step.feet.into_iter().enumerate() {
                let world = mark * foot;
                if foot.translation.y < 0.000001 {
                    if let Some(old) = previous[i] {
                        worst = worst.max(world.translation.distance(old.translation));
                        assert!(world.rotation.dot(old.rotation).abs() > 0.9999);
                        samples[i] += 1;
                    }
                    previous[i] = Some(world);
                } else {
                    previous[i] = None;
                }
            }
        }
        println!("scale {scale}: {samples:?} planted intervals, worst drift {worst:.7} m");
        assert!(samples.iter().all(|&n| n > 98));
        assert!(worst < 0.00005);
        let cycle = |speed| cycle_length(speed * scale, bind.hip.y);
        assert!(cycle(7.) > cycle(4.) && cycle(4.) > cycle(1.));
        assert!(7. / cycle(7.) < 1.25 * 4. / cycle(4.));
    }
}

#[test]
fn posture_opposes_hip_rotation_and_cloth_settles_after_the_stop() {
    let play = field(Turn::Straight);
    let mut rig = Rig::default();
    let mut turns = 0;
    let mut lag = 0.;
    for tick in 0..180 {
        let mark = Transform::from_xyz(0., 0., tick.min(80) as f32 * DT * 4.);
        rig.solve(
            &play,
            Frame {
                who: Person::Hero,
                tick,
                dt: DT,
                mark,
                jump: Leap::default(),
                strike: Strike::default(),
                padding: 0.,
                job: None,
            },
        );
        let p = &rig.pose;
        for (child, parent, pivot) in [
            (p.cape, p.chest, actors::BIND.cape),
            (p.plume, p.head, actors::BIND.plume),
            (p.head, p.chest, actors::BIND.neck),
        ] {
            close(child.transform_point(pivot), parent.transform_point(pivot));
        }
        if (25..75).contains(&tick) {
            let hip = p.waist.rotation.to_scaled_axis().y;
            let shoulder = p.chest.rotation.to_scaled_axis();
            assert!(shoulder.x > 0.12);
            if hip.abs() > 0.1 {
                assert!(hip * shoulder.y < 0.);
                turns += 1;
            }
        }
        if tick == 90 {
            lag = rig.cape.value.length();
            assert!(lag > 0.12 && rig.plume.value.length() > 0.05);
        }
    }
    assert!(turns > 16);
    assert!(rig.cape.value.length() < 0.001 && rig.plume.value.length() < 0.001);
    println!(
        "Opposed hip/shoulder samples {turns}, cape still displaced {lag:.3} rad after 10 ticks"
    );
}

#[test]
fn jump_anticipates_holds_and_recovers_in_the_obstacle_window() {
    let sample = |age| Leap::at(age, 0.86, -1., 1.);
    for tick in 0..=9 {
        assert_eq!(sample(tick).height, 0.);
    }
    assert!(sample(6).compression > 0.2);
    assert!(sample(10).height > 0.);
    for tick in 22..=28 {
        let p = sample(tick);
        assert_eq!(p.stage, JumpStage::Hang);
        assert_eq!((p.height, p.tuck, p.side, p.turn), (0.86, 1., 0., 0.));
    }
    assert!(sample(39).height > 0. && sample(40).height == 0.);
    assert!(sample(40).side < 0. && sample(40).turn > 0.);
    assert_eq!(sample(40).stage, JumpStage::Recovery);
    assert_eq!(sample(54).stage, JumpStage::Grounded);
    assert!(sample(44).compression > Leap::at(44, 0.36, -1., 1.).compression);
    assert_eq!(sample(54).compression, 0.);
    let mut play = field(Turn::Straight);
    let mut rig = Rig::default();
    let mut body = Transform::IDENTITY;
    let mut vis = Visibility::Inherited;
    let mut lowest = f32::MAX;
    for i in 0..=54 {
        let e = play.game.expedition.as_mut().unwrap();
        e.jump_start = Some(108);
        e.tick = 108 + i;
        e.phase = Phase::Trail {
            remaining: e.forest[0].ticks - e.tick,
        };
        rig.update(&play, Person::Hero, &mut body, &mut vis, 0.);
        let hip = rig.pose.waist.transform_point(actors::BIND.hip);
        if i == 6 || i == 44 {
            assert!(hip.y < 0.64, "knees at {i}: {hip:?}");
        }
        if (20..=29).contains(&i) {
            for leg in rig.pose.legs {
                let boot = body * leg[2];
                lowest = lowest.min(boot.translation.y);
            }
        }
    }
    assert!(lowest > 0.90);
    println!("Minimum ankle-root height around the branch {lowest:.4} m");
}

#[test]
fn every_landing_starts_with_a_planted_boot_even_if_a_frame_skips_the_contact_tick() {
    for frame in 1..=6 {
        for speed in [1., 3.5, 7.5] {
            let mut gait = Gait::default();
            let mut landed = false;
            for age in (0..54).step_by(frame) {
                let jump = Leap::at(age, 0.86, -1., 1.);
                let root = Transform::from_xyz(0., 0., speed * age as f32 * DT);
                let pose = gait.advance(&actors::BIND, root, frame as f32 * DT, 1., jump);
                if jump.stage == JumpStage::Recovery && !landed {
                    assert!(
                        pose.feet
                            .iter()
                            .any(|boot| boot.translation.y.abs() < 0.0001)
                    );
                    landed = true;
                }
            }
            assert!(landed);
        }
    }
}

#[test]
fn fallen_tree_takeoff_has_four_landings_and_an_auto_path() {
    let mut play = field(Turn::Straight);
    let mut cases = std::collections::BTreeMap::<(bool, bool), usize>::new();
    let mut max_delta = 0_f32;
    let mut worst_contact = 0_f32;
    let mut cold_diff = 0_f32;
    for span in 5 * HZ..=6 * HZ {
        for slot in 0..6 {
            for active in [true, false] {
                let e = play.game.expedition.as_mut().unwrap();
                e.forest[0].ticks = span;
                e.forest[0].seed = span;
                e.trail.last_mut().unwrap().log = Some(first_light::LogCrossing::Ahead);
                e.party[0].slot = slot;
                let start = e.jump_contact().unwrap() - 22;
                e.jump_start = active.then_some(start);
                assert!(wood::bough::present(e));
                let mut root = Transform::IDENTITY;
                let mut rig = Rig::default();
                let mut vis = Visibility::Inherited;
                let mut yaw = 0_f32;
                let mut drift = 0_f32;
                let mut low_hip = 0_f32;
                for tick in start - 46..=start + 54 {
                    let e = play.game.expedition.as_mut().unwrap();
                    e.tick = tick;
                    e.phase = Phase::Trail {
                        remaining: span - tick,
                    };
                    let mut tree = wood::obstacle(e).unwrap();
                    wood::place(e, &mut tree);
                    let inv = tree.compute_affine().inverse();
                    let old = root;
                    rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
                    let dt = tick as i32 - start as i32;
                    if dt > -46 {
                        max_delta = max_delta.max((root.translation.y - old.translation.y).abs());
                    }
                    let pos = inv.transform_point3(root.translation);
                    let h = wood::bough::support(pos.z).0;
                    if !active {
                        assert!(
                            (root.translation.y - h).abs() < 0.001,
                            "auto {span} at {dt} over {h} m: {pos:?}"
                        );
                        continue;
                    }
                    if dt == 6 {
                        assert!((root.translation.y - wood::bough::RISE).abs() < 0.001);
                    }
                    if (10..=40).contains(&dt) {
                        // At a full turn q and -q represent the same visible orientation.
                        // Measure each arc on the short side of the unit quaternion.
                        let d = old.rotation.inverse() * root.rotation;
                        let angle = (if d.w < 0. { -d } else { d }).to_scaled_axis().y;
                        assert!(angle.abs() < 0.45, "angle {angle}, tick {dt}, dots {d:?}");
                        yaw += angle;
                    }
                    if (22..=28).contains(&dt) {
                        assert!((root.translation.y - wood::bough::RISE - 0.86).abs() < 0.001);
                        let mut cold = Transform::IDENTITY;
                        Rig::default().update(&play, Person::Hero, &mut cold, &mut vis, 0.);
                        cold_diff = cold_diff.max(cold.translation.distance(root.translation));
                    }
                    if dt == 40 {
                        let e = play.game.expedition.as_ref().unwrap();
                        let mark = foot_mark(e, &e.party[0], wood::progress(e));
                        drift = (root.translation - mark.translation).dot(mark.rotation * Vec3::X);
                        let contact = rig
                            .pose
                            .legs
                            .iter()
                            .map(|l| {
                                let foot = root * l[2];
                                let z = inv.transform_point3(foot.translation).z;
                                (foot.translation.y - wood::bough::support(z).0).abs()
                            })
                            .fold(f32::MAX, f32::min);
                        worst_contact = worst_contact.max(contact);
                    }
                    let hip = rig.pose.waist.transform_point(actors::BIND.hip).y;
                    if dt == 44 {
                        low_hip = hip;
                    }
                    if dt == 49 {
                        assert!(hip > low_hip + 0.16);
                    }
                }
                if active {
                    assert!((yaw.abs() - TAU).abs() < 0.6);
                    assert!(drift.abs() > 0.12);
                    *cases.entry((drift > 0., yaw > 0.)).or_default() += 1;
                }
            }
        }
    }
    println!(
        "61 leg lengths x 6 positions. Active landing counts (+local X, +yaw) {cases:?}. Also checked 366 automatic crossings. Largest height delta {max_delta:.4} m, planted boot error {worst_contact:.4} m, apex cold start delta {cold_diff:.5} m."
    );
    assert_eq!(cases.len(), 4);
    assert!(max_delta < 0.24);
    assert!(worst_contact < 0.05);
    assert!(cold_diff < 0.002);
}

#[test]
fn both_rows_clear_the_log_at_every_generated_leg_length_and_turn() {
    let mut worst = f32::MAX;
    // Sample the lower endcap to exclude moss, crowns and decorative shoots.
    // Use the actual trunk radius and its circumscribed cylinder all the way
    // across the path, including the gaps between its twelve faces.
    let trunk = wood::timber()
        .solid
        .p
        .into_iter()
        .filter(|[x, y, _]| x.abs() == 2. && *y <= 0.)
        .map(|[_, y, z]| y.hypot(z))
        .fold(0., f32::max);
    assert!((0.15..=0.22).contains(&trunk));
    let mut traces = 0;
    for turn in Turn::ALL {
        let mut play = field(turn);
        play.game
            .members
            .get_mut(&Person::Hero)
            .unwrap()
            .kit
            .insert(first_light::Slot::Boots, "greaves".into());
        let mut points = actors::boot(Person::Hero, &play.game).solid.p;
        points.sort_unstable_by_key(|p| p.map(f32::to_bits));
        points.dedup();
        let mut clearance = [f32::MAX; 6];
        let mut when = [(0, 0); 6];
        // Surveyed legs add a second to the base 4..5 second travel clock.
        for span in 5 * HZ..=6 * HZ {
            let e = play.game.expedition.as_mut().unwrap();
            e.forest[0].ticks = span;
            e.forest[0].seed = span;
            e.trail.last_mut().unwrap().log = Some(first_light::LogCrossing::Ahead);
            let contact = e.jump_contact().unwrap();
            let launch = contact - 22;
            e.jump_start = Some(launch);
            let mut log = wood::obstacle(e).unwrap();
            wood::place(e, &mut log);
            let inverse = log.compute_affine().inverse();
            for slot in 0..6 {
                traces += 1;
                let mut rig = Rig::default();
                let mut root = Transform::IDENTITY;
                let mut vis = Visibility::Inherited;
                // Enter with the previous stride's pins warm. Include every
                // vertex of the longer armoured boot, not just its ankle.
                for tick in launch - 16..=launch + 54 {
                    let e = play.game.expedition.as_mut().unwrap();
                    e.party[0].slot = slot as u8;
                    e.tick = tick;
                    e.phase = Phase::Trail {
                        remaining: span - e.tick,
                    };
                    rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
                    for leg in rig.pose.legs {
                        let tr = inverse * (root * leg[2]).compute_affine();
                        for &p in &points {
                            let q = tr.transform_point3(Vec3::from(p));
                            let d = (q.y * q.y + q.z * q.z).sqrt() - trunk;
                            if d < clearance[slot] {
                                clearance[slot] = d;
                                when[slot] = (span, tick as i32 - launch as i32);
                            }
                        }
                    }
                }
            }
        }
        println!("Branch {turn:?}, 300..360 ticks, min clearance {clearance:.3?} m at {when:?}");
        worst = clearance.into_iter().fold(worst, f32::min);
    }
    println!("{traces} armoured runs, trunk radius {trunk:.4} m, closest vertex {worst:.4} m");
    assert!(worst > 0.01, "worst boot clearance {worst:.4} m");
}

#[test]
fn continuous_normal_alignment_on_a_pad_and_quarter_turn_to_a_wall() {
    assert_eq!(support(Vec3::ZERO).0, 0.025);
    assert_eq!(support(Vec3::X * 4.).0, 0.);
    let normal = support(Vec3::X * 1.35).1;
    assert!(normal.x > 0.12);
    let mut q = Quat::IDENTITY;
    for n in [normal, Vec3::X, Vec3::Y] {
        let mut prev = (q * Vec3::Y).dot(n);
        for _ in 0..28 {
            let last = q;
            q = align(last, n, DT);
            let now = (q * Vec3::Y).dot(n);
            assert!(now + 0.00001 >= prev);
            assert!(q.angle_between(last) < 0.54);
            prev = now;
        }
        close(q * Vec3::Y, n);
    }
}

#[test]
fn force_travels_outward_and_inertia_survives_an_interruption() {
    let mut peaks = [(0., 0); 4];
    for i in 0..28 {
        let s = Strike::at(i as f32);
        for (peak, value) in peaks.iter_mut().zip([s.foot, s.hip, s.torso, s.hand]) {
            if value > peak.0 {
                *peak = (value, i);
            }
        }
    }
    assert_eq!(peaks.map(|(_, t)| t), [5, 8, 11, 14]);
    let mut layer = Spring::default();
    layer.track(Vec3::Y, 18., DT);
    let old = layer.value;
    let velocity = layer.velocity;
    layer.track(-Vec3::Y, 18., 0.0001);
    assert!(layer.value.y > old.y && layer.velocity.y > 0.9 * velocity.y);
    let mut hit = Hit::default();
    hit.impulse(Vec3::Z, 1.);
    for _ in 0..6 {
        hit.advance(DT);
    }
    assert!(hit.spine.value.x > 0.35 && hit.pelvis.value.x < -0.15);
    let mut late = Hit::default();
    late.impulse(Vec3::Z, 1.);
    late.advance(6. * DT);
    close(late.spine.value, hit.spine.value);
    hit.impulse(-Vec3::X, 0.67);
    hit.advance(4. * DT);
    assert!(hit.spine.value.z > 0.20 && hit.spine.value.x > 0.);
    hit.advance(1.1);
    assert!(hit.spine.value.length() < 0.0001);
}

#[test]
fn the_warp_fits_reach_and_never_advances_a_ranged_cast() {
    let base = Transform::IDENTITY;
    for sign in [-1., 1.] {
        let enemy = Vec3::new(2.65 * sign, 0., 0.);
        let sword = attack_mark(base, enemy, Class::Warden, 0.);
        let spear = attack_mark(base, enemy, Class::Guard, 0.);
        let shell = attack_mark(base, enemy, Class::Warden, 0.88);
        assert!(shell.translation.x * sign < spear.translation.x * sign);
        assert!(shell.translation.distance(enemy) > 2.60);
        assert!(sword.translation.x * sign > spear.translation.x * sign);
        assert!(spear.translation.x * sign > 0.);
        assert!((sword.translation.distance(enemy) - 1.73).abs() < 0.001);
        assert_eq!(attack_mark(base, enemy, Class::Ranger, 0.), base);
        let mut last = base;
        for i in 0..=24 {
            let s = Strike::at(i as f32);
            let pose = warp(base, sword, 0.37 * s.hip + 0.63 * s.torso);
            assert!(pose.translation.distance(last.translation) < 0.22);
            last = pose;
        }
    }
}

#[test]
fn seeking_to_another_branch_at_the_same_tick_refreshes_marks_but_pausing_does_not() {
    let mut rig = Rig::default();
    let mut root = Transform::IDENTITY;
    let mut vis = Visibility::Inherited;
    let mut previous = None;
    for turn in [Turn::Right, Turn::Straight, Turn::Left] {
        let mut play = field(turn);
        let span = play.game.expedition.as_ref().unwrap().forest[0].ticks;
        play.game.advance(&play.data, span - span / 3 + 78).unwrap();
        let e = play.game.expedition.as_ref().unwrap();
        let target = foot_mark(e, &e.party[0], wood::progress(e));
        assert_eq!(previous.unwrap_or(e.tick), e.tick);
        previous = Some(e.tick);
        rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
        close(root.translation.with_y(0.), target.translation);
        let saved = (root, rig.pose.arms, rig.pose.legs, rig.cape.velocity);
        rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
        assert_eq!(
            saved,
            (root, rig.pose.arms, rig.pose.legs, rig.cape.velocity)
        );
    }
}

#[test]
fn a_cued_strike_uses_its_recipient_even_if_the_player_retargets() {
    let mut play = field(Turn::Right);
    let mut rig = Rig::default();
    let mut root = Transform::IDENTITY;
    let mut vis = Visibility::Inherited;
    let e = play.game.expedition.as_mut().unwrap();
    e.phase = Phase::Fight;
    e.trail.last_mut().unwrap().side = ArrivalSide::Pincer;
    e.tick = 720;
    e.selected_enemy = 0;
    e.cues.push_front(first_light::Cue {
        at: 710,
        foe: 1,
        target: None,
        effect: FieldEffect::Strike(Some(Person::Hero), 3),
    });
    let victim = wood::world(e, arena::home(e, 1));
    let other = wood::world(e, arena::home(e, 0));
    let start = foot_mark(e, &e.party[0], wood::progress(e));
    assert!(victim.distance(other) > 5.);
    let shell = play
        .data
        .look
        .forms
        .values()
        .find(|f| f.shape == "tortoise")
        .unwrap();
    let radius = Reach::measure(&actors::model(shell));
    assert!(radius.padding(1.) > 0.8 && radius.padding(0.4) == 0.);
    rig.update(&play, Person::Hero, &mut root, &mut vis, radius.padding(1.));
    let target = rig.target.unwrap();
    let expected = attack_mark(start, victim, Class::Warden, radius.padding(1.));
    close(target.1.translation, expected.translation);
    assert!(target.1.rotation.angle_between(expected.rotation) < 0.001);
    play.game.expedition.as_mut().unwrap().tick += 9;
    rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
    assert_eq!(rig.target, Some(target));
}

#[test]
fn measured_hostile_advance_respects_the_first_occupied_lane() {
    let mut play = field(Turn::Straight);
    let form = play
        .data
        .look
        .forms
        .values()
        .find(|f| f.shape == "tortoise")
        .unwrap();
    let radius = Reach::measure(&actors::model(form)).radius(1.04);
    let e = play.game.expedition.as_mut().unwrap();
    e.phase = Phase::Fight;
    e.tick = 720;
    let mut ally = e.party[0].clone();
    ally.actor = Person::Nella;
    ally.slot = 3;
    e.party.push(ally);
    let mut closest = f32::MAX;
    for side in [
        ArrivalSide::Right,
        ArrivalSide::Left,
        ArrivalSide::Front,
        ArrivalSide::Surprise,
    ] {
        e.trail.last_mut().unwrap().side = side;
        let origin = arena::home(e, 0);
        let front = arena::lane(e, 0);
        let direction = (front - origin).normalize();
        for who in [Person::Hero, Person::Nella] {
            for heavy in [false, true] {
                e.enemy_blow = Some((0, e.tick, heavy, who));
                let motion = arena::blow(e, &play.data, 0, origin, radius);
                let small = arena::blow(e, &play.data, 0, origin, 0.44);
                assert!(motion.translation.dot(direction) < small.translation.dot(direction));
                assert!(motion.rotation.angle_between(Quat::IDENTITY) > 0.1);
                assert_eq!(
                    motion,
                    arena::blow(e, &play.data, 0, origin + Vec3::Y, radius)
                );
                let gap = (origin + motion.translation).distance(front) - radius;
                closest = closest.min(gap);
                assert!(gap > 0.32, "{side:?} {who:?} gap {gap}");
            }
        }
    }
    println!("Nearest shell radius to the first occupied lane {closest:.4} m");
}

#[test]
fn the_body_folds_towards_the_actual_attacker_in_a_pincer() {
    for rank in [0, 1] {
        let mut play = field(Turn::Straight);
        let e = play.game.expedition.as_mut().unwrap();
        e.phase = Phase::Fight;
        e.tick = 720;
        e.trail.last_mut().unwrap().side = ArrivalSide::Pincer;
        e.selected_enemy = 1 - rank;
        e.opponents = vec![4, 4];
        e.party[0].next = 90;
        e.cues.push_front(first_light::Cue {
            at: 714,
            foe: rank,
            target: Some(Person::Hero),
            effect: FieldEffect::Harm(14),
        });
        let source = wood::world(e, arena::home(e, rank));
        let mut rig = Rig::default();
        let mut root = Transform::IDENTITY;
        let mut vis = Visibility::Inherited;
        rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
        let axis = (source - root.translation).normalize();
        let fold = (root.rotation * rig.pose.chest.rotation) * Vec3::Y;
        let recoil = (root.rotation * rig.pose.waist.rotation) * Vec3::Y;
        assert!(fold.dot(axis) > 0.18 && recoil.dot(axis) < -0.08);
    }
}

#[test]
fn the_wrist_reaches_the_end_of_its_arc_on_the_real_damage_cue() {
    let mut play = field(Turn::Right);
    for _ in 0..1200 {
        if play.game.expedition.as_ref().unwrap().phase == Phase::Fight {
            break;
        }
        play.game.advance(&play.data, 1).unwrap();
    }
    let e = play.game.expedition.as_ref().unwrap();
    assert_eq!(e.phase, Phase::Fight);
    let contact = e.tick + e.party[0].next;
    let mut rig = Rig::default();
    let mut root = Transform::IDENTITY;
    let mut vis = Visibility::Inherited;
    let mut peak = (0., 0);
    let mut cue = None;
    loop {
        rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
        let e = play.game.expedition.as_ref().unwrap();
        let hand = rig.strike.value.z;
        if hand > peak.0 {
            peak = (hand, e.tick);
        }
        if e.cues.iter().any(|c| {
            c.at == e.tick && matches!(c.effect, FieldEffect::Strike(Some(Person::Hero), _))
        }) {
            cue = Some(e.tick);
            assert!(hand > 0.85, "wrist at impact {hand:.3}");
        }
        if e.tick >= contact + 16 {
            break;
        }
        play.game.advance(&play.data, 1).unwrap();
    }
    assert_eq!(cue, Some(contact));
    assert!(peak.1.abs_diff(contact) <= 1);
    println!(
        "Strike cue tick {contact}, peak wrist tick {} at {:.3}",
        peak.1, peak.0
    );
}

#[test]
fn a_high_cut_keeps_a_sword_in_the_palm_and_above_a_wide_shell() {
    let play = field(Turn::Straight);
    let mut rig = Rig::default();
    let tip = [0., 0.88].map(|padding| {
        rig.solve(
            &play,
            Frame {
                who: Person::Hero,
                tick: 14,
                dt: DT,
                mark: Transform::IDENTITY,
                jump: Leap::default(),
                strike: Strike::at(14.),
                padding,
                job: None,
            },
        );
        close(rig.pose.arms[1][2].translation, rig.pose.weapon.translation);
        rig.pose.weapon.transform_point(Vec3::Y * 1.34)
    });
    assert!(tip[1].y > 1.64 && tip[1].y > tip[0].y + 0.50, "{tip:?}");
}

#[test]
fn every_fitted_weapon_clears_the_floor_during_a_run_jump_and_strike() {
    let mut play = field(Turn::Right);
    let mut samples = 0;
    let mut lowest = f32::MAX;
    for &class in Class::ALL {
        play.game.hero = class;
        let model = actors::weapon(Person::Hero, &play.game, &play.data);
        for side in [ArrivalSide::Right, ArrivalSide::Left, ArrivalSide::Front] {
            let e = play.game.expedition.as_mut().unwrap();
            e.party[0].class = class;
            e.phase = Phase::Fight;
            e.trail.last_mut().unwrap().side = side;
            let mut rig = Rig::default();
            for tick in 0..132u32 {
                let mark = Transform::from_xyz(0., 0., tick.min(80) as f32 * DT * 4.);
                let jump = tick
                    .checked_sub(18)
                    .map_or_else(Leap::default, |age| Leap::at(age, 0.86, -1., 1.));
                let strike = Strike::at(tick.saturating_sub(96) as f32);
                rig.solve(
                    &play,
                    Frame {
                        who: Person::Hero,
                        tick,
                        dt: DT,
                        mark,
                        jump,
                        strike,
                        padding: 0.,
                        job: None,
                    },
                );
                let at = rig.pose.weapon.compute_affine();
                let floor = model
                    .solid
                    .p
                    .iter()
                    .chain(&model.glow.p)
                    .map(|&point| at.transform_point3(Vec3::from(point)).y + jump.height)
                    .fold(f32::MAX, f32::min);
                assert!(
                    floor > 0.001,
                    "{class:?} {side:?} tick {tick} floor {floor:.4}"
                );
                samples += 1;
                lowest = lowest.min(floor);
            }
        }
    }
    println!("Weapon clearance in {samples} moving poses, minimum {lowest:.4} m");
}

#[test]
fn arms_legs_and_tools_share_endpoints_in_every_harvest_pose() {
    let mut samples = 0;
    for turn in Turn::ALL {
        let mut play = field(turn);
        let span = play.game.expedition.as_ref().unwrap().forest[0].ticks;
        play.game.advance(&play.data, span - span / 3).unwrap();
        let mut rig = Rig::default();
        let mut root = Transform::IDENTITY;
        let mut vis = Visibility::Inherited;
        for i in 0..120 {
            rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
            let p = &rig.pose;
            for (k, s) in [-1., 1.].into_iter().enumerate() {
                let [upper, lower, palm] = p.arms[k];
                let [thigh, shin, boot] = p.legs[k];
                let start = |link: Transform| link.transform_point(Vec3::NEG_Y * 0.5);
                let end = |link: Transform| link.transform_point(Vec3::Y * 0.5);
                close(
                    start(upper),
                    p.chest.transform_point(mirror(actors::BIND.shoulder, s)),
                );
                close(end(upper), start(lower));
                close(end(lower), palm.translation);
                close(
                    start(thigh),
                    p.waist.transform_point(mirror(actors::BIND.hip, s)),
                );
                close(end(thigh), start(shin));
                close(
                    end(shin),
                    boot.transform_point(Vec3::Y * actors::BIND.ankle.y),
                );
                if (turn == Turn::Right && [30, 60, 90].contains(&i)
                    || turn == Turn::Straight && [60, 90].contains(&i))
                    && k == 1
                {
                    let at = root.transform_point(palm.translation);
                    assert!(
                        (at.y - actors::PALM_RADIUS).abs() < 0.0005,
                        "palm at {at:?}"
                    );
                }
                samples += 1;
            }
            play.game.advance(&play.data, 1).unwrap();
        }
    }
    assert_eq!(samples, 720);
}

#[test]
fn canopy_drop_and_party_fall_vary_with_the_leg_and_settle_at_the_same_mark() {
    let mut results = std::collections::BTreeSet::new();
    let mut turns = std::collections::BTreeSet::new();
    for seed in 0..64 {
        let landing = canopy_drop(seed, 0.69, true);
        assert_eq!(landing, canopy_drop(seed, 0.69, false));
        let turn = canopy_drop(seed, 0.34, true);
        let rebound = canopy_drop(seed, 0.83, true);
        assert_eq!(turn, canopy_drop(seed, 0.34, true));
        assert!(landing.1 < 0.001 && rebound.1 > 0.20 && turn.1 > 3.);
        results.insert((landing.0 > 0., turn.2 > 0.));
        let (x, y, a) = canopy_drop(seed, 1., true);
        assert!(x.abs() + y + a.abs() < 0.001);
        let mark = Transform::from_xyz(-2., 0., 4.);
        let rest = fallen(mark, 42, seed);
        let bounce = fallen(mark, 37, seed);
        assert!(bounce.translation.y > rest.translation.y);
        assert_eq!(rest, fallen(mark, 145, seed));
        assert_eq!(rest.scale, mark.scale);
        turns.insert((rest.rotation * Vec3::Y).x > 0.);
    }
    assert_eq!((results.len(), turns.len()), (4, 2));
}

#[test]
fn downed_heroes_stay_in_their_clearing_even_after_reloading_around_a_corner() {
    for turn in Turn::ALL {
        let mut play = field(turn);
        let mut rig = Rig::default();
        let mut root = Transform::IDENTITY;
        let mut vis = Visibility::Inherited;
        {
            let e = play.game.expedition.as_mut().unwrap();
            e.phase = Phase::Fight;
            e.tick = e.began + 37;
        }
        rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
        let where_hit = root.translation;
        {
            let e = play.game.expedition.as_mut().unwrap();
            e.tick += 1;
            e.party[0].hp = 0;
            e.party[0].downed_at = Some((e.tick, e.trail.len()));
        }
        rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
        for _ in 0..44 {
            play.game.expedition.as_mut().unwrap().tick += 1;
            rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
        }
        let rest = root;
        close(rest.translation.with_y(0.), where_hit);
        let e = play.game.expedition.as_mut().unwrap();
        e.step = 1;
        e.tick += 80;
        e.phase = Phase::Trail {
            remaining: e.forest[1].ticks / 2,
        };
        let mut next = e.trail[0].clone();
        next.from = e.survey.as_ref().unwrap().cells[1];
        next.to = e.survey.as_ref().unwrap().cells[2];
        next.side = ArrivalSide::Front;
        e.trail.push(next);
        let moving = foot_mark(e, &e.party[0], wood::progress(e));
        assert!(moving.translation.distance(where_hit) > 7.);
        rig.update(&play, Person::Hero, &mut root, &mut vis, 0.);
        assert_eq!(root, rest);
        let mut cold = Transform::IDENTITY;
        Rig::default().update(&play, Person::Hero, &mut cold, &mut vis, 0.);
        close(cold.translation, rest.translation);
        assert_eq!(vis, Visibility::Inherited);
    }
}

#[test]
fn restored_orrery_fall_stays_on_the_fern_path_and_a_separate_room_never_imports_it() {
    let data = Data::bundled().unwrap();
    let mut walk = first_light::scenario::Walk::start(&data, 91);
    walk.opening().unwrap();
    for (start, route, travel) in [
        ("party", first_light::Route::Orrery, true),
        ("sun", first_light::Route::Arcade, false),
    ] {
        let mut game = walk.stops[start].clone();
        game.apply(&data, Command::Depart(route, false)).unwrap();
        for _ in 0..HZ * 8 {
            if game
                .expedition
                .as_ref()
                .is_some_and(|t| t.phase == Phase::Fight && t.attack_in == 1)
            {
                break;
            }
            game.advance(&data, 1).unwrap();
        }
        let run = game.expedition.as_mut().unwrap();
        assert_eq!(run.phase, Phase::Fight);
        // Mend retries on every tick while the party is unhurt. Let the
        // enemy act one tick before the next support cast in this fixture.
        assert_eq!((run.turn, run.attack_in), (0, 1));
        for ally in &mut run.party {
            ally.special_in = ally.special_in.max(2);
        }
        let victim = run.next_target(&data).unwrap();
        let f = run.party.iter_mut().find(|p| p.actor == victim).unwrap();
        f.hp = 1;
        f.guard = 0;
        assert_eq!(run.next_target(&data), Some(victim));
        let expected = foot_mark(
            run,
            run.party.iter().find(|f| f.actor == victim).unwrap(),
            None,
        );
        game.advance(&data, 1).unwrap();
        assert_eq!(
            game.expedition
                .as_ref()
                .unwrap()
                .party
                .iter()
                .find(|f| f.actor == victim)
                .unwrap()
                .hp,
            0
        );
        for _ in 0..HZ * 60 {
            if game
                .expedition
                .as_ref()
                .is_some_and(|t| t.step == 1 && t.phase == Phase::Fight)
            {
                break;
            }
            game.advance(&data, 1).unwrap();
        }
        let run = game.expedition.as_ref().unwrap();
        assert_eq!(run.step, 1);
        let f = run.party.iter().find(|p| p.actor == victim).unwrap();
        assert_eq!(f.hp, 0);
        assert_eq!(f.downed_at.unwrap().1, 1);
        let encoded = ron::to_string(&game).unwrap();
        let saved: Game = ron::from_str(&encoded).unwrap();
        saved.validate(&data).unwrap();
        let play = Play::new(
            Data::bundled().unwrap(),
            saved,
            std::path::PathBuf::new(),
            None,
        );
        let mut cold = Transform::IDENTITY;
        let mut vis = Visibility::Inherited;
        Rig::default().update(&play, victim, &mut cold, &mut vis, 0.);
        if travel {
            close(cold.translation.with_y(0.), expected.translation);
            assert_eq!(vis, Visibility::Inherited);
            assert!(cold.translation.distance(wood::clearing(run)) > 20.);
        } else {
            assert_eq!(vis, Visibility::Hidden);
        }
    }
}

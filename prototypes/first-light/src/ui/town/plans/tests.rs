use super::*;
use crate::desktop::walk_frame;
use bevy::prelude::{ButtonInput, KeyCode, Vec2};

fn missing_turn() -> Play {
    let c = Data::bundled().unwrap();
    let mut walk = scenario::Walk::start(&c, 7);
    walk.opening().unwrap();
    let mut g = walk.stops.remove("return-proof").unwrap();
    g.apply(&c, Cmd::Recruit(Person::Venn)).unwrap();
    Play::new(c, g, env!("CARGO_MANIFEST_DIR").into(), None)
}

#[test]
fn each_ring_opens_its_plan_and_waits_for_a_fresh_crossing() {
    let mut s = missing_turn();
    let before = s.game.clone();
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::KeyW);
    for (i, lot) in LOTS.iter().enumerate() {
        let p = plots::portal(i);
        s.walker.eye = p + Vec3::new(0., 1.72, 1.2);
        s.walker.yaw = 0.;
        assert!(s.walker.at_safe_spawn());
        walk_frame(&mut s, &Default::default(), &keys, Vec2::ZERO, 0.08);
        assert_eq!(s.panel, Projects, "{}", lot.name);
        assert_eq!(s.sites()[s.selected], plots::project(i));
        s.perform(Action::Back).unwrap();
        walk_frame(&mut s, &Default::default(), &keys, Vec2::ZERO, 0.08);
        assert_eq!(s.panel, World);
        assert_eq!(s.game, before, "A survey changed the game");
    }
}

#[test]
fn venn_to_copper_field_uses_only_earned_goods() {
    let mut s = missing_turn();
    let b = Project::Stall;
    let budget = s.data.rules.costs[&b].cost.clone();
    let before = s.game.amount("brass");
    let junk = s.game.junk(&s.data);
    println!(
        "Venn has returned. {before} brass, {} wax, {junk:?}",
        s.game.amount("wax")
    );
    assert!(!s.game.afford(&budget));
    assert_eq!(suggestion(&s).2, Pond);
    assert_eq!(unbuilt(&s, b).2, Action::WalkPond);
    s.perform(Do(Cmd::Wish {
        items: junk,
        landing: [0, 0],
        arc: ThrowArc::Loft,
    }))
    .unwrap();
    let funded = s.game.amount("brass");
    println!("After a wish at the pond, {funded} brass.");
    assert!(s.game.afford(&budget));
    assert_eq!(suggestion(&s).2, Plots);
    let site = plots::lot_for(b);
    assert!(!ready(&s, b));
    assert_eq!(unbuilt(&s, b).2, Action::WalkPlot(site));
    s.perform(Action::WalkPlot(site)).unwrap();
    for _ in 0..1200 {
        walk_frame(
            &mut s,
            &Default::default(),
            &Default::default(),
            Vec2::ZERO,
            0.05,
        );
        if s.panel != World {
            break;
        }
    }
    assert_eq!(s.panel, Projects);
    assert_eq!(s.sites()[s.selected], b);
    assert!(ready(&s, b));
    s.perform(unbuilt(&s, b).2).unwrap();
    assert_eq!(s.panel, ConfirmBuild(b));
    assert_eq!(s.game.amount("brass"), funded);
    s.perform(Do(Cmd::Build(b))).unwrap();
    assert_eq!(s.game.amount("brass"), funded - budget["brass"]);
    assert!(s.game.sela_due && !s.game.present(&s.data, Person::Sela));
    assert_eq!(suggestion(&s).2, Tower);
    assert_eq!(built(&s, b).1, Go(Tower));
    let paid = s.game.clone();
    s.perform(Action::Back).unwrap();
    assert_eq!(s.panel, World);
    assert_eq!(s.game, paid);
    s.game.validate(&s.data).unwrap();
}

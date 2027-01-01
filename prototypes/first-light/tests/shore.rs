//! The shore is transactional. A player can come back for the same
//! return after saving, without destroying the old save or rerolling it.
use first_light::{Command::*, *};
fn baseline(c: &Data) -> Game {
    let mut w = scenario::Walk::start(c, 7);
    w.opening().unwrap();
    scenario::at_water(c, w.stops["party"].clone()).unwrap()
}
fn read(g: &Game, c: &Data) -> Game {
    let copy: Game = ron::from_str(&ron::to_string(g).unwrap()).unwrap();
    copy.validate(c).unwrap();
    assert_eq!(g, &copy);
    copy
}
#[test]
fn paid_only_on_pickup_across_save_and_all_three_arcs() {
    let c = Data::bundled().unwrap();
    let base = baseline(&c);
    let items = base.junk(&c);
    assert!(items.len() >= 2 && base.junk_count(&c) >= 5);
    for arc in [ThrowArc::Low, ThrowArc::Skip, ThrowArc::Loft] {
        for (aim, drop) in [
            ([0, 0], false),
            ([0, 0], true),
            ([125, -40], false),
            ([0, 272], false),
        ] {
            let mut live = base.clone();
            let batch = ShoreCast {
                items: items.clone(),
                aim,
                drop,
                arc,
            };
            let landing = batch.landing();
            assert!(batch.accepted());
            if aim[1] > 258 {
                assert!(landing[1] < 258 && !ShoreCast::water(aim));
            }
            let launch = Launch(batch);
            live.apply(&c, launch.clone()).unwrap();
            assert_eq!(live.amount("brass"), base.amount("brass"));
            assert_eq!(live.junk_count(&c), 0);
            let mut accepted = read(&live, &c);
            for cmd in [
                launch,
                Toss {
                    item: "pebble".into(),
                    landing,
                },
                Wish {
                    items: items.clone(),
                    landing,
                    arc,
                },
            ] {
                assert!(accepted.apply(&c, cmd).is_err());
                assert_eq!(live, accepted);
            }
            let result = live.pond.last.as_ref().unwrap();
            assert_eq!(result.contents, items);
            for item in result.gifts() {
                assert_eq!(accepted.amount(item), base.amount(item));
            }
            assert!(
                !result.gift_stacks().is_empty(),
                "batch spans a guaranteed gold"
            );
            live.apply(&c, CollectShore).unwrap();
            accepted.apply(&c, CollectShore).unwrap();
            assert_eq!(live, accepted);
            let mut prior = base.clone();
            // The old picker only accepted an inset area. Match that
            // exact command where possible. For an outer-rim bounce, use
            // another non-bonus point and compare every outcome separately.
            let former = if PondReturn::in_water(landing) {
                landing
            } else {
                [0, 198]
            };
            assert_eq!(PondReturn::on_light(former), PondReturn::on_light(landing));
            prior
                .apply(
                    &c,
                    Wish {
                        items: items.clone(),
                        landing: former,
                        arc,
                    },
                )
                .unwrap();
            assert_eq!(accepted.pond.last.as_ref().unwrap().landing, landing);
            prior.pond.last.as_mut().unwrap().landing = landing;
            assert_eq!(
                prior, accepted,
                "same payout, gift ledger, stock and draw order as original"
            );
            let mut twice = read(&accepted, &c);
            assert!(twice.apply(&c, CollectShore).is_err());
            assert_eq!(accepted, twice);
            println!(
                "{arc:?} {aim:?}, drop={drop}, actual {landing:?}, brass {} -> {} -> {}",
                base.amount("brass"),
                base.amount("brass"),
                accepted.amount("brass")
            );
        }
    }
}
#[test]
fn repeated_dry_misses_restore_the_exact_stack_without_consuming_a_draw() {
    let c = Data::bundled().unwrap();
    let mut g = baseline(&c);
    let before = g.clone();
    let items = g.junk(&c);
    for (aim, drop) in [
        ([0, 272], true),
        ([179, 299], false),
        ([421, 16], false),
        ([-412, 44], true),
        ([0, -318], false),
    ] {
        let b = ShoreCast {
            aim,
            drop,
            items: items.clone(),
            arc: ThrowArc::Skip,
        };
        assert!(!b.accepted());
        assert_eq!(b.bounce() == aim, drop);
        g.apply(&c, Launch(b)).unwrap();
        g = read(&g, &c);
        assert!(g.junk(&c).is_empty());
        assert_eq!(g.pond.throws, before.pond.throws);
        assert_eq!(g.pond.last, before.pond.last);
        g.apply(&c, CollectShore).unwrap();
        assert_eq!(g, before);
    }
    for (aim, items) in [
        ([i16::MAX, i16::MIN], items.clone()),
        ([155, 301], Stacks::new()),
        ([0, 0], Stacks::from([("ore".into(), 1)])),
        ([0, 0], Stacks::from([("pebble".into(), u32::MAX)])),
    ] {
        assert!(
            g.apply(
                &c,
                Launch(ShoreCast {
                    aim,
                    drop: false,
                    items,
                    arc: ThrowArc::Low
                })
            )
            .is_err()
        );
        assert_eq!(g, before);
    }
}

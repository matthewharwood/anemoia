//! Compare actual manual hits against matched Auto and gold branches.
use super::*;

fn encounter(c: &Data, seed: u64, party: bool, tick: u32) -> Game {
    let mut g = if party {
        let mut w = Walk::start(c, seed);
        w.opening().unwrap();
        w.stops["party"].clone()
    } else {
        Game::new(c, seed, 1_800_000_000)
    };
    g.apply(c, Cmd::Delve(false)).unwrap();
    g.advance(c, tick).unwrap();
    g
}

fn live(g: &Game) -> &Expedition {
    g.expedition.as_ref().unwrap()
}

#[test]
fn strike_now_or_on_gold_changes_what_can_be_caught() {
    let mut b = Bench::new();
    for (seed, tick, foe, limit, now, gold, words) in [
        (
            43,
            620,
            "burr",
            15,
            11,
            9,
            "Briar prick is due before Strike turns gold",
        ),
        (
            43,
            1997,
            "snail",
            23,
            19,
            16,
            "Shell bump is due after Strike turns gold",
        ),
        (
            43,
            3492,
            "hopper",
            17,
            19,
            17,
            "A timed Strike opens a catch at 17 HP",
        ),
        (14, 2015, "burr", 7, 1, 0, "A timed Strike defeats the foe"),
    ] {
        let source = encounter(&b.p.data, seed, false, tick);
        let t = live(&source);
        assert_eq!(t.foe_key(&b.p.data), foe);
        assert_eq!(t.catch_limit(&b.p.data, t.target_rank()), limit);
        assert_eq!(t.strike_remainders(), Some((now, gold)));
        for delay in [0, t.seam_in().unwrap() - 1, t.seam_in().unwrap()] {
            let mut g = source.clone();
            g.advance(&b.p.data, delay).unwrap();
            let anticipated = if live(&g).seam_in() == Some(0) {
                gold
            } else {
                now
            };
            for pad in [false, true] {
                b.load(g.clone());
                b.p.controls.pad = pad;
                let labels = visible_words(&mut b);
                assert_eq!(g, b.p.game);
                if delay == 0 {
                    assert!(
                        labels.iter().any(|(_, s)| s
                            .lines()
                            .nth(1)
                            .is_some_and(|line| line.contains(words))),
                        "{foe} {labels:?}"
                    );
                }
            }
            g.apply(&b.p.data, Cmd::Assist).unwrap();
            let after = live(&g);
            assert_eq!(after.foe_hp, anticipated);
            assert_eq!(after.can_catch(), (1..=limit).contains(&anticipated));
            assert_eq!(after.strike_remainders(), None);
        }
        let mut auto = source.clone();
        auto.advance(&b.p.data, t.party[0].next).unwrap();
        assert_eq!(live(&auto).can_catch(), seed == 43);
    }
}

#[test]
fn catch_range_belongs_to_the_last_skimmer_and_yields_to_the_open_window() {
    let mut b = Bench::new();
    for (tick, limit, remaining) in [(3644, 13, 12), (7369, 21, 1)] {
        let g = encounter(&b.p.data, 43, true, tick);
        let t = live(&g);
        assert_eq!(t.foe_key(&b.p.data), "rime");
        assert_eq!(t.opponents, [0, 28]);
        let range = format!("Catch 1–{limit} HP · Strike leaves {remaining}");
        for rate in [1, 2, 4] {
            for pad in [false, true] {
                b.load(g.clone());
                b.p.rate = rate;
                b.p.controls.pad = pad;
                b.size = if pad { [1280., 720.] } else { [1440., 900.] };
                for paused in [false, true] {
                    b.p.game.paused = paused;
                    assert!(visible_words(&mut b).iter().any(|(_, s)| s == &range));
                }
            }
        }
        b.load(g);
        b.p.game.apply(&b.p.data, Cmd::Assist).unwrap();
        let hit = live(&b.p.game);
        assert_eq!(hit.foe_hp, remaining);
        assert!(hit.can_catch());
        let lines = visible_words(&mut b);
        assert!(lines.iter().any(|(_, s)| s.contains("Catch open")));
        assert!(!lines.iter().any(|(_, s)| s == &range));
    }
}

#[test]
fn pincers_share_a_catch_limit_only_when_every_possible_survivor_agrees() {
    let mut b = Bench::new();
    for (tick, limit) in [(3462, 13), (7067, 21)] {
        let g = encounter(&b.p.data, 43, true, tick);
        let t = live(&g);
        assert_eq!(t.remaining_enemies(), 2);
        assert_eq!(t.strike_remainders(), None);
        b.load(g);
        assert!(
            visible_words(&mut b)
                .iter()
                .any(|(_, s)| s == &format!("Last foe · Catch at 1–{limit} HP"))
        );
    }
    // Use actual opponents but vary their authored shared maximum so the
    // survivor can be either 40 or 41 HP at full life.
    let mut g = encounter(&b.p.data, 43, true, 3462);
    let e = g.expedition.as_mut().unwrap();
    e.foe_max = 81;
    e.foe_hp = 81;
    e.opponents = vec![41, 40];
    b.load(g);
    assert!(
        visible_words(&mut b)
            .iter()
            .any(|(_, s)| s == "Weaken the last one to catch")
    );
}

#[test]
fn large_openings_keep_the_strike_result_in_hp() {
    let mut b = Bench::new();
    let mut g = encounter(&b.p.data, 43, false, 620);
    // Use a three-digit threshold as a layout boundary.
    let t = g.expedition.as_mut().unwrap();
    t.foe_max = 416;
    t.foe_hp = 172;
    assert_eq!(t.catch_limit(&b.p.data, 0), 133);
    assert_eq!(t.strike_remainders(), Some((112, 97)));
    b.load(g);
    let words = visible_words(&mut b);
    assert!(
        words
            .iter()
            .any(|(_, s)| s == "Strike opens catch · 112 HP")
    );
    assert!(
        words
            .iter()
            .any(|(_, s)| s.starts_with("Strike opens a catch at 112 HP."))
    );
}

#[test]
fn parry_help_yields_to_the_set_shield_until_the_blow_lands() {
    let mut b = Bench::new();
    // The same seed reaches each caller one tick before a real enemy hit.
    for (party, tick, strike, keep) in [
        (false, 2094, false, "Strike opens a catch at 16 HP"),
        (false, 3556, true, "throw early or wait for peak odds"),
        (false, 1082, false, "Your party keeps fighting"),
        (true, 2656, false, "Strike once to help"),
        (true, 2656, true, "Your party attacks on Auto"),
    ] {
        let mut g = encounter(&b.p.data, 43, party, tick);
        if strike {
            g.apply(&b.p.data, Cmd::Assist).unwrap();
        }
        assert_eq!(live(&g).attack_in, 1);
        b.size = if party { [1280., 720.] } else { [1440., 900.] };
        b.p.controls.pad = party;
        for set in [false, true, false] {
            if set {
                g.apply(&b.p.data, Cmd::Parry).unwrap();
            } else if live(&g).parried {
                g.advance(&b.p.data, 1).unwrap();
            }
            b.load(g.clone());
            let words = visible_words(&mut b);
            assert_eq!(g, b.p.game);
            let lower = |text: &str| words.iter().any(|(p, s)| p.y > 480. && s.contains(text));
            assert!(lower(keep), "{tick} {keep}");
            assert_eq!(words.iter().any(|(_, s)| s == "Parry set"), set);
            assert_eq!(lower("Parry"), !set, "{tick} {keep}");
            assert!(!strike || !lower("Strike once to help"));
        }
    }
}

use anemoia::{
    author::{self, History},
    story::{Condition, Effect, Progress},
    world::*,
};
use std::{collections::HashSet, path::Path};
fn data() -> Source {
    author::read(Path::new("tests/first-route.ron")).unwrap()
}
fn world() -> Catalog {
    Catalog::compile(data()).unwrap()
}
#[test]
fn address_domain_and_packing() {
    let mut unique = HashSet::new();
    for y in -1..=254 {
        for x in [0, 127, 254] {
            for z in [0, 127, 254] {
                let a = Address::at(x, y, z).unwrap();
                assert!(unique.insert(a.key()));
                assert_eq!((a.x() as i32, a.y() as i32, a.z() as i32), (x, y, z));
            }
        }
    }
    for (x, y, z) in [
        (255, 1, 0),
        (0, 255, 0),
        (1, 1, 255),
        (0, -2, 0),
        (-1, 1, 0),
        (0, 1, -1),
    ] {
        assert!(Address::at(x, y, z).is_none());
    }
    assert!(ron::from_str::<Address>("(255, 2, 0)").is_err());
}
#[test]
fn route_conditions_discovery_and_return() {
    let w = world();
    let [city, grove, upper] = w.cards() else {
        panic!()
    };
    let mut p = Progress::default();
    p.arrive(w.source().start.clone());
    assert!(w.route(city.id, upper.id, Some(&p)).is_none());
    assert_eq!(w.route(city.id, upper.id, None).unwrap().len(), 3);
    let mut no_lens = p.travel(&w, "grove").unwrap();
    let secret = &grove.exits[1];
    assert!(!no_lens.discover(grove.id, secret));
    assert!(no_lens.travel(&w, "ascend").is_none());
    assert!(!no_lens.visited(upper.id));
    p.apply(city.id, &city.hotspots[0].effects);
    assert!(p.allows(city.id, &[Condition::Has("Viewing glass".to_string())]));
    assert!(w.route(city.id, upper.id, Some(&p)).is_some());
    let mut p = p.travel(&w, "grove").unwrap();
    assert!(p.discover(grove.id, secret));
    assert!(p.known(grove.id, secret) && !p.linked(grove.id, secret));
    let p = p.travel(&w, "ascend").unwrap();
    assert!(p.linked(grove.id, secret));
    assert!(p.allows(upper.id, &upper.props[0].when) && !p.allows(upper.id, &upper.props[1].when));
    let mut p = p
        .travel(&w, "descend")
        .unwrap()
        .travel(&w, "ascend")
        .unwrap();
    assert!(!p.allows(upper.id, &upper.props[0].when) && p.allows(upper.id, &upper.props[1].when));
    p.apply(upper.id, &[Effect::Remember("dial".into())]);
    let p = p
        .travel(&w, "descend")
        .unwrap()
        .travel(&w, "return")
        .unwrap();
    assert_eq!(p.location.as_ref().unwrap().card, city.id);
    assert!(p.allows(upper.id, &[Condition::Here("dial".into())]));
    assert!(!p.allows(city.id, &[Condition::Here("dial".into())]));
}
#[test]
fn checkpoint_survives_reorder_and_relocation() {
    let mut s = data();
    let id = s.cards[1].id;
    let mut p = Progress::default();
    p.arrive(s.cards[1].destination());
    let file = std::env::temp_dir().join(format!("anemoia-{}.ron", CardId::new_v4()));
    author::write(&file, &p).unwrap();
    let p: Progress = author::read(&file).unwrap();
    s.cards[1].address = Address::at(254, -1, 0).unwrap();
    s.cards.swap(0, 1);
    author::write(&file, &s).unwrap();
    let w = Catalog::compile(author::read(&file).unwrap()).unwrap();
    std::fs::remove_file(file).unwrap();
    let d = p.restore(&w).unwrap();
    assert_eq!(d.card, id);
    assert_eq!(w.resolve(&d).unwrap().0.address.y(), -1);
    assert_eq!(p.visits(id), 1);
}
#[test]
fn editor_transactions_are_reversible() {
    let mut s = data();
    let start = s.clone();
    let mut h = History::default();
    let fourth = Card::blank(Address::at(128, 2, 127).unwrap());
    let id = fourth.id;
    h.put(&mut s, fourth.clone()).unwrap();
    let base = &s.cards[2];
    let other = base.id;
    let mut exit = base.exits[0].clone();
    exit.key = "test".into();
    exit.to = fourth.destination();
    let mut back = exit.clone();
    back.to = base.destination();
    h.edit(&mut s, vec![other, id], |s| {
        s.cards[2].exits.push(exit);
        s.cards[3].exits.push(back);
    });
    assert!(
        Catalog::compile(s.clone())
            .unwrap()
            .disconnected()
            .is_empty()
    );
    let linked = s.clone();
    h.delete(&mut s, id).unwrap();
    assert_eq!(s, start);
    assert!(h.undo(&mut s));
    assert_eq!(s, linked);
    assert!(h.undo(&mut s));
    assert!(h.undo(&mut s));
    assert_eq!(s, start);
    assert!(h.redo(&mut s));
    assert!(h.redo(&mut s));
    assert_eq!(s, linked);
    assert!(h.delete(&mut s, start.start.card).is_err());
}
#[test]
fn rejects_overlaps_broken_links_and_unsafe_geometry() {
    let mut s = data();
    s.cards[0].address = s.cards[1].address;
    s.cards[1].exits[0].to.entry = "bad".into();
    s.cards[2].blockers.push(Rect::default());
    s.cards[2].scene = Scene::Glb("../escape.glb".into());
    assert!(validate(&s).len() >= 4);
    let exit = &s.cards[0].exits[0];
    assert!(exit.crossed([2.92, 0.0], [2.92, -7.0]));
    assert!(!exit.crossed([2.92, -4.2], [2.92, -4.25]));
    assert_eq!(s.cards[0].slide([0., 1.], [0., -4.]), [0., 1.]);
}
#[test]
fn one_hundred_thousand_sparse_cards() {
    let now = std::time::Instant::now();
    let mut cards = Vec::with_capacity(100000);
    for i in 0..100_000 {
        let slot = i % 255;
        let mut card = Card::blank(
            Address::at(i / 255 % 255, if slot == 0 { -1 } else { slot }, i / 65025).unwrap(),
        );
        card.id = CardId::from_u128(i as u128 + 1);
        if i != 99_999 {
            card.exits.push(Exit {
                key: "go".into(),
                label: "Next".into(),
                at: [0.; 3],
                radius: 1.,
                trigger: Trigger::Use,
                to: Destination {
                    card: CardId::from_u128(i as u128 + 2),
                    entry: "arrival".into(),
                },
                when: vec![],
                effects: vec![],
                secret: false,
            });
        }
        cards.push(card);
    }
    let w = Catalog::compile(Source {
        version: 1,
        start: cards[0].destination(),
        cards,
    })
    .unwrap();
    let compile = now.elapsed();
    let path = w
        .route(w.cards()[0].id, w.cards().last().unwrap().id, None)
        .unwrap();
    assert_eq!(path.len(), 100_000);
    assert_eq!(w.edge_count(), 99_999);
    let floors: HashSet<_> = w.cards().iter().map(|c| c.address.y()).collect();
    assert!(floors.len() == 255 && !floors.contains(&0));
    assert_eq!(w.at(w.cards()[99036].address).unwrap().id, path[99036]);
    println!(
        "Generated and compiled 100,000 cards in {compile:?}, then BFS in {:?}",
        now.elapsed() - compile
    );
}

#[test]
fn importing_only_self_contained_models_and_vorbis() {
    let mut file = std::fs::read("assets/cards/lens.glb").unwrap();
    author::validate_glb(&file).unwrap();
    file.pop();
    assert!(author::validate_glb(&file).is_err());
    assert!(author::validate_glb(b"not glTF").is_err());
    let mut json =
        br#"{"asset":{"version":"2.0"},"scenes":[{}],"images":[{"uri":"external.png"}]}"#.to_vec();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let mut doc = b"glTF".to_vec();
    for n in [2, 20 + json.len(), json.len()] {
        doc.extend((n as u32).to_le_bytes());
    }
    doc.extend(b"JSON");
    doc.extend(json);
    assert!(author::validate_glb(&doc).unwrap_err().contains("Embed"));
    author::validate_sound(&std::fs::read("assets/sounds/window.ogg").unwrap()).unwrap();
    assert!(author::validate_sound(b"OggS").is_err());
    assert!(author::validate_sound(b"OggS\0bad stream with no Vorbis packet here").is_err());
}
#[test]
fn changes_to_a_vista_and_map_location_preserve_checkpoint_identity() {
    let mut s = data();
    let mut state = Progress::default();
    state.arrive(s.start.clone());
    s.cards[0].entries[0].name = "Front window".into();
    s.cards[0].entries[0].pitch = Some(30.);
    s.cards[0].address = Address::at(0, 0, 254).unwrap();
    let w = Catalog::compile(s.clone()).unwrap();
    let (card, entry) = w.resolve(&state.restore(&w).unwrap()).unwrap();
    assert_eq!(entry.title(), "Front window");
    assert_eq!(entry.pitch_radians(&card.scene), 30_f32.to_radians());
    assert_eq!(state.visits(card.id), 1);
    s.cards[0].entries[0].pitch = Some(150.);
    assert!(Catalog::compile(s).is_err());
    state.version += 1;
    assert!(state.restore(&w).is_err());
}
#[test]
fn effects_are_local_or_global_and_committed_only_on_arrival() {
    let mut s = data();
    let a = s.start.card;
    let b = s.cards[1].id;
    s.cards[0].exits[0].effects = vec![
        Effect::Give("Mirror".into()),
        Effect::Set("open".into()),
        Effect::Remember("departed".into()),
    ];
    let mut p = Progress::default();
    p.arrive(s.start.clone());
    let w = Catalog::compile(s).unwrap();
    let mut next = p.travel(&w, "grove").unwrap();
    assert!(!p.visited(b) && p.flags.is_empty() && p.inventory.is_empty());
    let rule = Condition::Here("departed".into());
    assert!(next.allows(a, std::slice::from_ref(&rule)));
    assert!(!next.allows(b, &[rule]));
    assert!(next.allows(
        b,
        &[
            Condition::Discovered(a),
            Condition::Has("Mirror".into()),
            Condition::Flag("open".into())
        ]
    ));
    next.apply(b, &[Effect::Clear("open".into())]);
    assert!(next.allows(a, &[Condition::Unset("open".into())]));
}

//! The Grove's collecting lesson. Pure transition table shared by the
//! native Bevy systems and the small browser WASM module. The pocket has
//! one slot for this lesson, so a full jar cannot coexist with its reward.
//! Elapsed time can finish an animation. It cannot *start* a user action.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum Lesson {
    #[default]
    Waiting,
    Offered,
    Receiving,
    Borrowed,
    Equipped,
    Catching,
    Filled,
    Returning,
    Reward,
    Taking,
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Action {
    Greet,
    Jar,
    Pocket,
    Butterfly,
    Collector,
    Gift,
    Settled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Pocket {
    Clear,
    Rose,
    Selected,
    Occupied,
    Mint,
}

impl Lesson {
    pub fn advance(self, action: Action) -> Self {
        use Action::*;
        use Lesson::*;
        match (self, action) {
            (Waiting, Greet) => Offered,
            (Offered, Jar) => Receiving,
            (Receiving, Settled) => Borrowed,
            (Borrowed, Pocket) => Equipped,
            (Equipped, Butterfly) => Catching,
            (Catching, Settled) => Filled,
            (Filled, Collector) => Returning,
            (Returning, Settled) => Reward,
            (Reward, Gift) => Taking,
            (Taking, Settled) => Complete,
            _ => self,
        }
    }

    pub fn pocket(self) -> Pocket {
        use Lesson::*;
        match self {
            Borrowed => Pocket::Rose,
            Equipped | Catching => Pocket::Selected,
            Filled | Returning => Pocket::Occupied,
            Complete => Pocket::Mint,
            _ => Pocket::Clear,
        }
    }

    /// Only transfer ownership once the receiving hand has closed.
    pub fn duration_ms(self) -> u32 {
        use Lesson::*;
        match self {
            Receiving => 2260,
            Catching => 2030,
            Returning => 2090,
            Taking => 2100,
            _ => 0,
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub fn query(id: u32, op: u32) -> u32 {
    use Lesson::*;
    let Some(&current) = [
        Waiting, Offered, Receiving, Borrowed, Equipped, Catching, Filled, Returning, Reward,
        Taking, Complete,
    ]
    .get(id as usize) else {
        return u32::MAX;
    };
    match op {
        7 => current.pocket() as u32,
        8 => current.duration_ms(),
        _ => {
            use Action::*;
            let input = [Greet, Jar, Pocket, Butterfly, Collector, Gift, Settled];
            input
                .get(op as usize)
                .map(|&edge| current.advance(edge))
                .unwrap_or(current) as u32
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn store(progress: &mut crate::story::Progress, phase: Lesson) {
    const JARS: [&str; 3] = ["jar.loan", "jar.copper-butterfly", "jar.empty"];
    if progress.flags.contains("grove.first-catch") {
        return;
    }
    let return_lens = "grove.restore-glass";
    if matches!(phase.pocket(), Pocket::Selected | Pocket::Occupied)
        && progress.equipped.as_deref() == Some("Viewing glass")
    {
        progress.flags.insert(return_lens.into());
    }
    if phase == Lesson::Reward {
        progress.flags.insert("grove.await-gift".into());
    }
    if phase == Lesson::Complete {
        progress.flags.remove("grove.await-gift");
    }
    for key in JARS {
        progress.inventory.remove(key);
        if progress.equipped.as_deref() == Some(key) {
            progress.equipped = None;
        }
    }
    let state = phase.pocket();
    if matches!(state, Pocket::Clear | Pocket::Mint)
        && progress.flags.remove(return_lens)
        && progress.inventory.contains("Viewing glass")
        && progress.equipped.is_none()
    {
        progress.equipped = Some("Viewing glass".into());
    }
    let item = match state {
        Pocket::Clear => return,
        Pocket::Rose | Pocket::Selected => JARS[0],
        Pocket::Occupied => JARS[1],
        Pocket::Mint => {
            progress.flags.insert("grove.first-catch".to_owned());
            JARS[2]
        }
    };
    progress.inventory.insert(item.to_owned());
    if matches!(state, Pocket::Selected | Pocket::Occupied) {
        progress.equipped = Some(item.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_world_clicks_and_a_pocket_selection() {
        use Action::*;
        let mut state = Lesson::default();
        let mut p = crate::story::Progress::default();
        p.inventory.insert("lens".into());
        for input in [
            Greet, Jar, Settled, Pocket, Butterfly, Settled, Collector, Settled, Gift, Settled,
        ] {
            if state.duration_ms() == 0 {
                for _ in 0..12000 {
                    assert_eq!(state.advance(Settled), state);
                }
            }
            let next = state.advance(input);
            assert_ne!(next, state);
            assert_eq!(next.advance(input), next);
            store(&mut p, next);
            assert!(p.inventory.len() <= 2);
            state = next;
        }
        assert_eq!(state, Lesson::Complete);
        assert_eq!(
            p.inventory,
            ["lens".into(), "jar.empty".into()].into_iter().collect()
        );
        assert!(p.equipped.is_none());
        assert!(p.flags.contains("grove.first-catch"));
        let before = p.clone();
        store(&mut p, Lesson::Borrowed);
        assert_eq!(p, before);
    }
    #[test]
    fn return_restores_the_equipped_lens_and_persists_the_outstanding_gift() {
        let mut p = crate::story::Progress::default();
        p.inventory.insert("Viewing glass".into());
        p.equipped = Some("Viewing glass".into());
        for state in [
            Lesson::Borrowed,
            Lesson::Equipped,
            Lesson::Filled,
            Lesson::Reward,
        ] {
            store(&mut p, state);
        }
        assert!(p.flags.contains("grove.await-gift"));
        assert_eq!(p.equipped.as_deref(), Some("Viewing glass"));
        store(&mut p, Lesson::Complete);
        assert!(!p.flags.contains("grove.await-gift"));
        assert!(p.inventory.contains("jar.empty"));
        assert!(p.inventory.contains("Viewing glass"));
        assert_eq!(p.equipped.as_deref(), Some("Viewing glass"));
    }
    #[test]
    fn catch_requires_the_selected_loan() {
        use Lesson::*;
        for stage in [
            Waiting, Offered, Receiving, Borrowed, Catching, Filled, Returning, Reward, Taking,
            Complete,
        ] {
            assert_eq!(stage.advance(Action::Butterfly), stage);
        }
    }
}

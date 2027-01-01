//! Short-lived feedback is downstream of an accepted domain command.
//! These receipts never spend, roll, progress or persist anything.
use super::*;
use domain::Command::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Debit {
    pub key: String,
    pub amount: u32,
    pub left: u32,
    pub specimen: Option<u64>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct GearChange {
    pub slot: Slot,
    pub returned: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Payment {
    pub at: f32,
    pub recipient: Option<Person>,
    pub place: String,
    pub debits: Vec<Debit>,
    pub gear: Option<GearChange>,
    /// Consecutive identical crafts shown by this receipt. Each debit stays per purchase.
    pub crafts: u32,
}

pub const VISIBLE: f32 = 2.18;
impl Play {
    pub(super) fn spending(&self, cmd: &domain::Command) -> Option<Payment> {
        let g = &self.game;
        let c = &self.data;
        let mut recipient = None;
        let mut debits = Vec::new();
        let change = |p: &Person, slot| GearChange {
            slot,
            returned: g.members.get(p).and_then(|m| m.kit.get(&slot)).cloned(),
        };
        let gear = match cmd {
            Equip(p, key) => Some(change(p, c.rules.items.get(key)?.slot?)),
            EquipAt(p, _, slot) | domain::Command::Remove(p, slot) => Some(change(p, *slot)),
            _ => None,
        };
        let place = match cmd {
            Gift(p) | Tip(p) | Equip(p, _) | EquipAt(p, _, _) | domain::Command::Remove(p, _) => {
                recipient = Some(*p);
                c.name(*p).to_owned()
            }
            Build(b) => c.rules.costs.get(b)?.title.clone(),
            Craft(key) => format!("Craft  ·  {}", c.rules.items.get(key)?.name),
            Refine => "Refining bench".into(),
            Toss { .. } | Handful { .. } | Wish { .. } | Launch(_) => "Wishing pond".into(),
            Breed(a, b) => {
                for id in [a, b] {
                    let v = g.captures.get(id)?;
                    debits.push(Debit {
                        key: v.species.clone(),
                        specimen: Some(*id),
                        amount: 1,
                        left: 0,
                    });
                }
                "Breeding house".into()
            }
            Fit(id, Some(p)) => {
                let v = g.captures.get(id)?;
                if v.fitted == Some(*p) {
                    return None;
                }
                debits.push(Debit {
                    key: v.species.clone(),
                    specimen: Some(*id),
                    amount: 1,
                    left: 0,
                });
                recipient = Some(*p);
                format!("{}  ·  Tool", c.name(*p))
            }
            _ => return None,
        };
        // Snapshot possible debits. Only decreases survive settlement.
        if debits.is_empty() && !matches!(cmd, domain::Command::Remove(..)) {
            debits.extend(
                g.store
                    .iter()
                    .filter(|&(_, n)| *n > 0)
                    .map(|(k, &n)| Debit {
                        key: k.clone(),
                        amount: n,
                        left: 0,
                        specimen: None,
                    }),
            );
        }
        Some(Payment {
            at: self.real_time,
            place,
            recipient,
            debits,
            gear,
            crafts: u32::from(matches!(cmd, Craft(_))),
        })
    }
    pub(super) fn settle(&mut self, mut payment: Payment) {
        for debit in &mut payment.debits {
            if debit.specimen.is_some() {
                debit.left = self
                    .game
                    .captures
                    .values()
                    .filter(|v| v.fitted.is_none() && v.species == debit.key)
                    .count() as u32;
            } else {
                debit.left = self.game.amount(&debit.key);
                debit.amount = debit.amount.saturating_sub(debit.left);
            }
        }
        payment.debits.retain(|v| v.amount > 0);
        if let Some(gear) = &payment.gear {
            // Only a successful command gets here. A reversal retires the
            // earlier flight for this finger, not the other hand or wearer.
            self.payments.retain(|old| {
                old.recipient != payment.recipient
                    || old.gear.as_ref().is_none_or(|g| g.slot != gear.slot)
            });
        }
        if !payment.debits.is_empty() || payment.gear.is_some() {
            // The latest receipt carries the running count even after the
            // first one expires. Never join different costs or inventories.
            if payment.crafts == 1
                && let Some(prev) = self.payments.last()
                && prev.crafts > 0
                && (0.0..VISIBLE).contains(&(payment.at - prev.at))
                && prev.place == payment.place
                && prev.debits.len() == payment.debits.len()
                && prev.debits.iter().zip(&payment.debits).all(|(old, new)| {
                    old.key == new.key
                        && old.amount == new.amount
                        && old.left.checked_sub(new.amount) == Some(new.left)
                })
            {
                payment.crafts = prev.crafts.saturating_add(1);
            }
            self.payments.push(payment);
        }
    }
}

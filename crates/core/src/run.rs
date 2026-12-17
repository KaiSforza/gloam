//! Run-level state that persists between fights: HP, deck, relics, and the
//! ancient currently offering boons.

use crate::ancient::{Ancient, Boon};
use crate::card::{haunter_starter_deck, CardId};
use crate::combat::{Combat, Phase};
use crate::enemy::EnemyKind;
use crate::relic::RelicId;
use crate::seed::{Seed, Stream};

pub const STARTING_HP: i32 = 70;
const MARROW_BEAD_HEAL: i32 = 4;
const HEARTWOOD_MAX_HP: i32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunError {
    /// Choose a boon from the ancient before fighting.
    BoonPending,
    NoBoonPending,
    BadChoice,
    RunOver,
}

#[derive(Clone, Debug)]
pub struct Run {
    pub seed: Seed,
    pub hp: i32,
    pub max_hp: i32,
    pub deck: Vec<CardId>,
    pub relics: Vec<RelicId>,
    pub act: u32,
    /// Fights started so far; keys each fight's RNG streams.
    pub fights: u32,
    pub dead: bool,
    pub ancient: Ancient,
    /// Boons on offer now. Empty once one is chosen.
    pub offers: Vec<Boon>,
    ancient_order: [Ancient; 3],
}

impl Run {
    pub fn new(seed: Seed) -> Run {
        // Which ancient greets which act is fixed by the seed, and every
        // ancient appears once before any repeats.
        let mut order = Ancient::ALL;
        seed.stream_n(Stream::Events, 0).shuffle(&mut order);
        let mut run = Run {
            seed,
            hp: STARTING_HP,
            max_hp: STARTING_HP,
            deck: haunter_starter_deck(),
            relics: vec![RelicId::PaleWick],
            act: 1,
            fights: 0,
            dead: false,
            ancient: order[0],
            offers: Vec::new(),
            ancient_order: order,
        };
        run.begin_act();
        run
    }

    fn begin_act(&mut self) {
        self.ancient = self.ancient_order[(self.act as usize - 1) % self.ancient_order.len()];
        let mut rng = self.seed.stream_n(Stream::Events, self.act);
        self.offers = self.ancient.roll_offers(self, &mut rng);
    }

    /// Move on to the next act and its ancient.
    pub fn next_act(&mut self) -> Result<(), RunError> {
        if self.dead {
            return Err(RunError::RunOver);
        }
        if !self.offers.is_empty() {
            return Err(RunError::BoonPending);
        }
        self.act += 1;
        self.begin_act();
        Ok(())
    }

    pub fn choose_boon(&mut self, index: usize) -> Result<(), RunError> {
        if self.offers.is_empty() {
            return Err(RunError::NoBoonPending);
        }
        let boon = *self.offers.get(index).ok_or(RunError::BadChoice)?;
        self.offers.clear();
        self.apply_boon(boon);
        Ok(())
    }

    fn apply_boon(&mut self, boon: Boon) {
        match boon {
            Boon::Relic(r) => self.gain_relic(r),
            Boon::Bargain { relic, max_hp_loss } => {
                self.max_hp -= max_hp_loss;
                self.hp = self.hp.min(self.max_hp);
                self.gain_relic(relic);
            }
            Boon::MaxHp(n) => self.gain_max_hp(n),
            Boon::HealFull => self.hp = self.max_hp,
            Boon::RemoveCards { card, count } => {
                for _ in 0..count {
                    if let Some(i) = self.deck.iter().position(|&c| c == card) {
                        self.deck.remove(i);
                    }
                }
            }
            Boon::GainCard(c) => self.deck.push(c),
        }
    }

    fn gain_max_hp(&mut self, n: i32) {
        self.max_hp += n;
        self.hp += n;
    }

    pub fn gain_relic(&mut self, relic: RelicId) {
        if self.relics.contains(&relic) {
            return;
        }
        self.relics.push(relic);
        if relic == RelicId::Heartwood {
            self.gain_max_hp(HEARTWOOD_MAX_HP);
        }
    }

    pub fn start_combat(&mut self, enemies: &[EnemyKind]) -> Result<Combat, RunError> {
        if self.dead {
            return Err(RunError::RunOver);
        }
        if !self.offers.is_empty() {
            return Err(RunError::BoonPending);
        }
        let combat = Combat::with_relics(
            self.seed,
            self.fights,
            &self.deck,
            self.hp,
            self.max_hp,
            enemies,
            &self.relics,
        );
        self.fights += 1;
        Ok(combat)
    }

    /// Carry the result of a finished fight back into the run.
    pub fn finish_combat(&mut self, combat: &Combat) {
        match combat.phase {
            Phase::Won => {
                self.hp = combat.player.hp;
                if self.relics.contains(&RelicId::MarrowBead) {
                    self.hp = (self.hp + MARROW_BEAD_HEAL).min(self.max_hp);
                }
            }
            Phase::Lost => {
                self.hp = 0;
                self.dead = true;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::Action;

    fn seed(n: u64) -> Seed {
        Seed::from_bits(n)
    }

    fn run() -> Run {
        Run::new("K7QM-X2PA".parse().unwrap())
    }

    fn offer_of(run: &mut Run, boon: Boon) {
        run.offers = vec![boon];
    }

    #[test]
    fn new_run_starts_with_pale_wick_and_starter_deck() {
        let r = run();
        assert_eq!(r.relics, vec![RelicId::PaleWick]);
        assert_eq!(r.deck.len(), 12);
        assert_eq!((r.hp, r.max_hp), (STARTING_HP, STARTING_HP));
        assert_eq!(r.act, 1);
    }

    #[test]
    fn ancients_appear_once_each_then_repeat() {
        let mut r = run();
        let mut seen = vec![r.ancient];
        for _ in 0..2 {
            r.offers.clear();
            r.next_act().unwrap();
            seen.push(r.ancient);
        }
        seen.sort_by_key(|a| a.name());
        let mut all = Ancient::ALL.to_vec();
        all.sort_by_key(|a| a.name());
        assert_eq!(seen, all);
        let first = r.ancient_order[0];
        r.offers.clear();
        r.next_act().unwrap();
        assert_eq!(r.ancient, first);
    }

    #[test]
    fn seeds_vary_the_ancient_order() {
        let orders: std::collections::HashSet<_> =
            (0..40).map(|n| Run::new(seed(n)).ancient_order).collect();
        assert!(orders.len() > 1);
    }

    #[test]
    fn offers_are_deterministic() {
        assert_eq!(run().offers, run().offers);
    }

    #[test]
    fn offers_are_distinct_and_available() {
        for n in 0..60 {
            let r = Run::new(seed(n));
            assert!(!r.offers.is_empty() && r.offers.len() <= 3, "seed {n}");
            for (i, b) in r.offers.iter().enumerate() {
                assert!(b.available(&r), "seed {n}: {b:?}");
                assert!(!r.offers[i + 1..].contains(b), "seed {n}: duplicate");
            }
        }
    }

    #[test]
    fn each_ancient_offers_its_own_style() {
        for n in 0..60 {
            let r = Run::new(seed(n));
            for b in &r.offers {
                let ok = match r.ancient {
                    Ancient::Lamplighter => matches!(b, Boon::Relic(_)),
                    Ancient::Gravewarden => matches!(b, Boon::Bargain { .. }),
                    Ancient::Ashweather => !matches!(b, Boon::Relic(_) | Boon::Bargain { .. }),
                };
                assert!(ok, "seed {n}: {:?} offered {b:?}", r.ancient);
            }
        }
    }

    #[test]
    fn full_hp_run_is_not_offered_a_heal() {
        let r = run();
        assert!(!Boon::HealFull.available(&r));
    }

    #[test]
    fn choosing_clears_offers_and_cannot_repeat() {
        let mut r = run();
        r.choose_boon(0).unwrap();
        assert!(r.offers.is_empty());
        assert_eq!(r.choose_boon(0), Err(RunError::NoBoonPending));
    }

    #[test]
    fn bad_choice_is_rejected_and_keeps_offers() {
        let mut r = run();
        let n = r.offers.len();
        assert_eq!(r.choose_boon(9), Err(RunError::BadChoice));
        assert_eq!(r.offers.len(), n);
    }

    #[test]
    fn cannot_fight_or_advance_until_a_boon_is_chosen() {
        let mut r = run();
        assert!(matches!(
            r.start_combat(&[EnemyKind::MireLeech]),
            Err(RunError::BoonPending)
        ));
        assert_eq!(r.next_act(), Err(RunError::BoonPending));
        r.choose_boon(0).unwrap();
        assert!(r.start_combat(&[EnemyKind::MireLeech]).is_ok());
    }

    #[test]
    fn relic_boon_adds_relic() {
        let mut r = run();
        offer_of(&mut r, Boon::Relic(RelicId::AdderFang));
        r.choose_boon(0).unwrap();
        assert!(r.relics.contains(&RelicId::AdderFang));
    }

    #[test]
    fn heartwood_raises_max_hp_on_pickup() {
        let mut r = run();
        offer_of(&mut r, Boon::Relic(RelicId::Heartwood));
        r.choose_boon(0).unwrap();
        assert_eq!((r.hp, r.max_hp), (STARTING_HP + 7, STARTING_HP + 7));
    }

    #[test]
    fn bargain_trades_max_hp_for_a_relic() {
        let mut r = run();
        offer_of(
            &mut r,
            Boon::Bargain {
                relic: RelicId::RustedSpur,
                max_hp_loss: 6,
            },
        );
        r.choose_boon(0).unwrap();
        assert!(r.relics.contains(&RelicId::RustedSpur));
        assert_eq!((r.hp, r.max_hp), (STARTING_HP - 6, STARTING_HP - 6));
    }

    #[test]
    fn bargain_unavailable_if_max_hp_too_low() {
        let mut r = run();
        r.max_hp = 15;
        let b = Boon::Bargain {
            relic: RelicId::RustedSpur,
            max_hp_loss: 6,
        };
        assert!(!b.available(&r));
    }

    #[test]
    fn heal_max_hp_and_deck_boons() {
        let mut r = run();
        r.hp = 10;
        offer_of(&mut r, Boon::HealFull);
        r.choose_boon(0).unwrap();
        assert_eq!(r.hp, r.max_hp);

        offer_of(&mut r, Boon::MaxHp(10));
        r.choose_boon(0).unwrap();
        assert_eq!(r.max_hp, STARTING_HP + 10);
        assert_eq!(r.hp, STARTING_HP + 10);

        offer_of(
            &mut r,
            Boon::RemoveCards {
                card: CardId::Cut,
                count: 2,
            },
        );
        r.choose_boon(0).unwrap();
        assert_eq!(r.deck.iter().filter(|&&c| c == CardId::Cut).count(), 3);

        offer_of(&mut r, Boon::GainCard(CardId::Gale));
        r.choose_boon(0).unwrap();
        assert!(r.deck.contains(&CardId::Gale));
        assert_eq!(r.deck.len(), 11);
    }

    #[test]
    fn remove_unavailable_without_enough_copies() {
        let mut r = run();
        r.deck.retain(|&c| c != CardId::Cut);
        assert!(!Boon::RemoveCards {
            card: CardId::Cut,
            count: 2
        }
        .available(&r));
    }

    fn fight_with(relics: &[RelicId]) -> Combat {
        let mut r = run();
        r.offers.clear();
        for &x in relics {
            r.gain_relic(x);
        }
        r.start_combat(&[EnemyKind::MireLeech]).unwrap()
    }

    #[test]
    fn pale_wick_draws_extra_on_first_turn_only() {
        let mut c = fight_with(&[]);
        assert_eq!(c.hand.len(), 7);
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.hand.len(), 5);
    }

    #[test]
    fn rusted_spur_gives_strength_at_combat_start() {
        let c = fight_with(&[RelicId::RustedSpur]);
        assert_eq!(c.player.statuses.get(crate::status::Status::Strength), 1);
    }

    #[test]
    fn mourning_veil_gives_block_every_turn() {
        let mut c = fight_with(&[RelicId::MourningVeil]);
        assert_eq!(c.player.block, 2);
        c.enemies[0].intent = crate::enemy::EnemyMove::LeechBite;
        c.apply(Action::EndTurn).unwrap();
        assert_eq!(c.player.block, 2);
    }

    #[test]
    fn adder_fang_adds_a_poison() {
        let mut c = fight_with(&[RelicId::AdderFang]);
        c.hand = vec![crate::card::Card {
            uid: 900,
            id: CardId::VenomKiss,
        }];
        c.apply(Action::PlayCard {
            hand_index: 0,
            target: Some(0),
        })
        .unwrap();
        assert_eq!(c.enemies[0].statuses.get(crate::status::Status::Poison), 6);
    }

    #[test]
    fn marrow_bead_heals_after_a_win_not_past_max() {
        let mut r = run();
        r.offers.clear();
        r.gain_relic(RelicId::MarrowBead);
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        c.player.hp = 50;
        c.phase = Phase::Won;
        r.finish_combat(&c);
        assert_eq!(r.hp, 54);
        c.player.hp = 69;
        r.finish_combat(&c);
        assert_eq!(r.hp, 70);
    }

    #[test]
    fn losing_ends_the_run() {
        let mut r = run();
        r.offers.clear();
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        c.phase = Phase::Lost;
        r.finish_combat(&c);
        assert!(r.dead);
        assert!(matches!(
            r.start_combat(&[EnemyKind::MireLeech]),
            Err(RunError::RunOver)
        ));
    }

    #[test]
    fn each_fight_uses_a_new_rng_sequence() {
        let mut r = run();
        r.offers.clear();
        let a = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        let b = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        assert_ne!(a.hand, b.hand);
        assert_eq!(r.fights, 2);
    }

    #[test]
    fn same_seed_same_run() {
        let mut a = run();
        let mut b = run();
        a.choose_boon(0).unwrap();
        b.choose_boon(0).unwrap();
        assert_eq!(a.relics, b.relics);
        assert_eq!(a.deck, b.deck);
        assert_eq!((a.hp, a.max_hp), (b.hp, b.max_hp));
        let ca = a.start_combat(&[EnemyKind::RotHound]).unwrap();
        let cb = b.start_combat(&[EnemyKind::RotHound]).unwrap();
        assert_eq!(ca.hand, cb.hand);
    }
}

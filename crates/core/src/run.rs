//! Run-level state that persists between fights: HP, gold, deck, relics, the
//! ancient currently offering boons, and unclaimed rewards.

use crate::ancient::{Ancient, Boon};
use crate::card::{haunter_starter_deck, CardId};
use crate::combat::{Combat, Phase};
use crate::enemy::EnemyKind;
use crate::relic::RelicId;
use crate::rewards::{Rewards, RoomKind};
use crate::seed::{Seed, Stream};

pub const STARTING_HP: i32 = 70;
pub const STARTING_GOLD: i32 = 99;
const MARROW_BEAD_HEAL: i32 = 4;
const HEARTWOOD_MAX_HP: i32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunError {
    /// Choose a boon from the ancient before fighting.
    BoonPending,
    NoBoonPending,
    /// Claim or leave the rewards before fighting.
    RewardsPending,
    /// That reward isn't there (never offered, or already claimed).
    NothingToClaim,
    BadChoice,
    RunOver,
}

#[derive(Clone, Debug)]
pub struct Run {
    pub seed: Seed,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: i32,
    pub deck: Vec<CardId>,
    pub relics: Vec<RelicId>,
    pub act: u32,
    /// Fights started so far; keys each fight's RNG streams.
    pub fights: u32,
    pub dead: bool,
    pub ancient: Ancient,
    /// Boons on offer now. Empty once one is chosen.
    pub offers: Vec<Boon>,
    /// Unclaimed rewards from the last fight, if any.
    pub rewards: Option<Rewards>,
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
            gold: STARTING_GOLD,
            deck: haunter_starter_deck(),
            relics: vec![RelicId::PaleWick],
            act: 1,
            fights: 0,
            dead: false,
            ancient: order[0],
            offers: Vec::new(),
            rewards: None,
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

    // ---- ancients -------------------------------------------------------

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
                self.lose_max_hp(max_hp_loss);
                self.gain_relic(relic);
            }
            Boon::Gold(n) => self.gold += n,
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
            Boon::MaxHpForGold { max_hp_loss, gold } => {
                self.lose_max_hp(max_hp_loss);
                self.gold += gold;
            }
            Boon::MaxHpForCard { max_hp_loss, card } => {
                self.lose_max_hp(max_hp_loss);
                self.deck.push(card);
            }
        }
    }

    fn gain_max_hp(&mut self, n: i32) {
        self.max_hp += n;
        self.hp += n;
    }

    fn lose_max_hp(&mut self, n: i32) {
        self.max_hp -= n;
        self.hp = self.hp.min(self.max_hp);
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

    // ---- combat ---------------------------------------------------------

    pub fn start_combat(&mut self, enemies: &[EnemyKind]) -> Result<Combat, RunError> {
        if self.dead {
            return Err(RunError::RunOver);
        }
        if !self.offers.is_empty() {
            return Err(RunError::BoonPending);
        }
        if self.rewards.is_some() {
            return Err(RunError::RewardsPending);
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

    /// Carry the result of a finished fight back into the run. A win rolls
    /// rewards for a room of `kind`; a loss ends the run.
    pub fn finish_combat(&mut self, combat: &Combat, kind: RoomKind) {
        match combat.phase {
            Phase::Won => {
                self.hp = combat.player.hp;
                if self.relics.contains(&RelicId::MarrowBead) {
                    self.hp = (self.hp + MARROW_BEAD_HEAL).min(self.max_hp);
                }
                // Rewards use the stream of the fight just finished.
                let fight = self.fights.saturating_sub(1);
                let mut rng = self.seed.stream_n(Stream::Rewards, fight);
                self.rewards = Some(Rewards::roll(kind, &self.relics, &mut rng));
            }
            Phase::Lost => {
                self.hp = 0;
                self.dead = true;
            }
            _ => {}
        }
    }

    // ---- rewards --------------------------------------------------------

    pub fn claim_gold(&mut self) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        let gold = r.gold.take().ok_or(RunError::NothingToClaim)?;
        self.gold += gold;
        self.tidy_rewards();
        Ok(())
    }

    /// Take the card at `index` from the card choices.
    pub fn claim_card(&mut self, index: usize) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        let choices = r.cards.as_ref().ok_or(RunError::NothingToClaim)?;
        let card = *choices.get(index).ok_or(RunError::BadChoice)?;
        r.cards = None;
        self.deck.push(card);
        self.tidy_rewards();
        Ok(())
    }

    pub fn skip_cards(&mut self) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        r.cards.take().ok_or(RunError::NothingToClaim)?;
        self.tidy_rewards();
        Ok(())
    }

    pub fn claim_relic(&mut self) -> Result<(), RunError> {
        let r = self.rewards.as_mut().ok_or(RunError::NothingToClaim)?;
        let relic = r.relic.take().ok_or(RunError::NothingToClaim)?;
        self.gain_relic(relic);
        self.tidy_rewards();
        Ok(())
    }

    /// Walk away from whatever is left.
    pub fn leave_rewards(&mut self) {
        self.rewards = None;
    }

    fn tidy_rewards(&mut self) {
        if self.rewards.as_ref().is_some_and(Rewards::is_empty) {
            self.rewards = None;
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

    /// A run past its ancient, ready to fight.
    fn ready() -> Run {
        let mut r = run();
        r.offers.clear();
        r
    }

    fn offer_of(run: &mut Run, boon: Boon) {
        run.offers = vec![boon];
    }

    fn won_fight(r: &mut Run, kind: RoomKind) {
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        c.phase = Phase::Won;
        r.finish_combat(&c, kind);
    }

    #[test]
    fn new_run_starts_with_pale_wick_and_starter_deck() {
        let r = run();
        assert_eq!(r.relics, vec![RelicId::PaleWick]);
        assert_eq!(r.deck.len(), 12);
        assert_eq!((r.hp, r.max_hp), (STARTING_HP, STARTING_HP));
        assert_eq!(r.gold, STARTING_GOLD);
        assert_eq!(r.act, 1);
        assert!(r.rewards.is_none());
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
    fn offers_are_distinct_available_and_never_relics_for_now() {
        for n in 0..60 {
            let r = Run::new(seed(n));
            assert!(!r.offers.is_empty() && r.offers.len() <= 3, "seed {n}");
            for (i, b) in r.offers.iter().enumerate() {
                assert!(b.available(&r), "seed {n}: {b:?}");
                assert!(!r.offers[i + 1..].contains(b), "seed {n}: duplicate");
                assert!(
                    !matches!(b, Boon::Relic(_) | Boon::Bargain { .. }),
                    "seed {n}: {b:?}"
                );
            }
        }
    }

    #[test]
    fn each_ancient_offers_its_own_style() {
        for n in 0..60 {
            let r = Run::new(seed(n));
            for b in &r.offers {
                let ok = match r.ancient {
                    Ancient::Lamplighter => matches!(
                        b,
                        Boon::Gold(_)
                            | Boon::MaxHp(_)
                            | Boon::GainCard(_)
                            | Boon::RemoveCards { .. }
                    ),
                    Ancient::Gravewarden => {
                        matches!(b, Boon::MaxHpForGold { .. } | Boon::MaxHpForCard { .. })
                    }
                    Ancient::Ashweather => matches!(
                        b,
                        Boon::HealFull | Boon::MaxHp(_) | Boon::RemoveCards { .. }
                    ),
                };
                assert!(ok, "seed {n}: {:?} offered {b:?}", r.ancient);
            }
        }
    }

    #[test]
    fn every_ancient_can_fill_three_offers_at_the_start() {
        for a in Ancient::ALL {
            let r = run();
            let mut rng = r.seed.stream_n(Stream::Events, 9);
            assert_eq!(a.roll_offers(&r, &mut rng).len(), 3, "{a:?}");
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
        let b = Boon::MaxHpForGold {
            max_hp_loss: 6,
            gold: 100,
        };
        assert!(!b.available(&r));
    }

    #[test]
    fn gold_boons() {
        let mut r = run();
        offer_of(&mut r, Boon::Gold(100));
        r.choose_boon(0).unwrap();
        assert_eq!(r.gold, STARTING_GOLD + 100);

        offer_of(
            &mut r,
            Boon::MaxHpForGold {
                max_hp_loss: 7,
                gold: 160,
            },
        );
        r.choose_boon(0).unwrap();
        assert_eq!(r.gold, STARTING_GOLD + 260);
        assert_eq!((r.hp, r.max_hp), (STARTING_HP - 7, STARTING_HP - 7));
    }

    #[test]
    fn max_hp_for_card_boon() {
        let mut r = run();
        offer_of(
            &mut r,
            Boon::MaxHpForCard {
                max_hp_loss: 6,
                card: CardId::Gale,
            },
        );
        r.choose_boon(0).unwrap();
        assert!(r.deck.contains(&CardId::Gale));
        assert_eq!(r.max_hp, STARTING_HP - 6);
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
        let mut r = ready();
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
        let mut r = ready();
        r.gain_relic(RelicId::MarrowBead);
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        c.player.hp = 50;
        c.phase = Phase::Won;
        r.finish_combat(&c, RoomKind::Normal);
        assert_eq!(r.hp, 54);
        c.player.hp = 69;
        r.finish_combat(&c, RoomKind::Normal);
        assert_eq!(r.hp, 70);
    }

    #[test]
    fn losing_ends_the_run_with_no_rewards() {
        let mut r = ready();
        let mut c = r.start_combat(&[EnemyKind::MireLeech]).unwrap();
        c.phase = Phase::Lost;
        r.finish_combat(&c, RoomKind::Normal);
        assert!(r.dead);
        assert!(r.rewards.is_none());
        assert!(matches!(
            r.start_combat(&[EnemyKind::MireLeech]),
            Err(RunError::RunOver)
        ));
    }

    #[test]
    fn each_fight_uses_a_new_rng_sequence() {
        let mut r = ready();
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
        assert_eq!((a.hp, a.max_hp, a.gold), (b.hp, b.max_hp, b.gold));
        let ca = a.start_combat(&[EnemyKind::RotHound]).unwrap();
        let cb = b.start_combat(&[EnemyKind::RotHound]).unwrap();
        assert_eq!(ca.hand, cb.hand);
    }

    // ---- rewards --------------------------------------------------------

    #[test]
    fn winning_a_normal_fight_offers_gold_and_cards_only() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        let rw = r.rewards.as_ref().unwrap();
        assert!(rw.gold.is_some());
        assert_eq!(rw.cards.as_ref().unwrap().len(), 3);
        assert_eq!(rw.relic, None);
    }

    #[test]
    fn winning_an_elite_also_offers_a_relic() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Elite);
        let rw = r.rewards.as_ref().unwrap();
        assert!(rw.relic.is_some());
        assert!(!r.relics.contains(&rw.relic.unwrap()));
    }

    #[test]
    fn rewards_are_deterministic_per_seed_and_fight() {
        let mut a = ready();
        let mut b = ready();
        won_fight(&mut a, RoomKind::Elite);
        won_fight(&mut b, RoomKind::Elite);
        assert_eq!(a.rewards, b.rewards);
    }

    #[test]
    fn different_fights_roll_different_rewards() {
        let mut r = ready();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..12 {
            won_fight(&mut r, RoomKind::Normal);
            let rw = r.rewards.take().unwrap();
            seen.insert((rw.gold, rw.cards));
        }
        assert!(seen.len() > 1);
    }

    #[test]
    fn claiming_gold_and_a_card() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        let gold = r.rewards.as_ref().unwrap().gold.unwrap();
        let card = r.rewards.as_ref().unwrap().cards.as_ref().unwrap()[1];

        r.claim_gold().unwrap();
        assert_eq!(r.gold, STARTING_GOLD + gold);
        assert_eq!(r.claim_gold(), Err(RunError::NothingToClaim));

        r.claim_card(1).unwrap();
        assert_eq!(r.deck.len(), 13);
        assert_eq!(*r.deck.last().unwrap(), card);
        // Everything claimed: the reward screen is done.
        assert!(r.rewards.is_none());
    }

    #[test]
    fn only_one_card_can_be_taken() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        r.claim_card(0).unwrap();
        assert_eq!(r.claim_card(1), Err(RunError::NothingToClaim));
        assert_eq!(r.deck.len(), 13);
    }

    #[test]
    fn bad_card_index_keeps_choices() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        assert_eq!(r.claim_card(3), Err(RunError::BadChoice));
        assert!(r.rewards.as_ref().unwrap().cards.is_some());
    }

    #[test]
    fn skipping_cards_leaves_the_deck_alone() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        r.skip_cards().unwrap();
        assert_eq!(r.deck.len(), 12);
        assert!(r.rewards.as_ref().unwrap().gold.is_some());
        assert_eq!(r.skip_cards(), Err(RunError::NothingToClaim));
    }

    #[test]
    fn claiming_the_elite_relic() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Elite);
        let relic = r.rewards.as_ref().unwrap().relic.unwrap();
        r.claim_relic().unwrap();
        assert!(r.relics.contains(&relic));
        assert_eq!(r.claim_relic(), Err(RunError::NothingToClaim));
    }

    #[test]
    fn normal_fights_have_no_relic_to_claim() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        assert_eq!(r.claim_relic(), Err(RunError::NothingToClaim));
    }

    #[test]
    fn claim_without_rewards_fails() {
        let mut r = ready();
        assert_eq!(r.claim_gold(), Err(RunError::NothingToClaim));
        assert_eq!(r.claim_card(0), Err(RunError::NothingToClaim));
        assert_eq!(r.skip_cards(), Err(RunError::NothingToClaim));
        assert_eq!(r.claim_relic(), Err(RunError::NothingToClaim));
    }

    #[test]
    fn cannot_fight_with_unclaimed_rewards_until_you_leave() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        assert!(matches!(
            r.start_combat(&[EnemyKind::MireLeech]),
            Err(RunError::RewardsPending)
        ));
        r.leave_rewards();
        assert!(r.start_combat(&[EnemyKind::MireLeech]).is_ok());
    }

    #[test]
    fn leaving_forfeits_the_rest() {
        let mut r = ready();
        won_fight(&mut r, RoomKind::Normal);
        r.leave_rewards();
        assert_eq!(r.gold, STARTING_GOLD);
        assert_eq!(r.deck.len(), 12);
    }
}

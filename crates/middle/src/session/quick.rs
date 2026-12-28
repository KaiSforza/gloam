//! Quick Play: toggling cards of the pool, confirming them, taking the free shop's offers.

use super::{Fight, Pick, Session};
use crate::command::Command;
use crate::event::{BuyKind, GameEvent};
use gloam_core::quick::{POOL_PICKS, SHOP_PICKS};
use gloam_core::quick_shop::OfferKind;
use gloam_core::run::Room;

impl<C: Fight> Session<C> {
    /// Do `cmd` if it is a Quick Play pool's or free shop's. `None` when it is some other
    /// command's: nothing was done. A refused command leaves a notice.
    pub(super) fn apply_quick(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::PoolToggle(i) => {
                if let Some(at) = self.quick_selected.iter().position(|&s| s == i) {
                    self.quick_selected.remove(at);
                } else if self.quick_selected.len() < POOL_PICKS {
                    self.quick_selected.push(i);
                }
                Some(vec![GameEvent::PoolChanged])
            }
            Command::PoolConfirm => {
                let picks = self.quick_selected.clone();
                let r = self.run.confirm_pool(&picks);
                if r.is_ok() {
                    self.quick_selected.clear();
                }
                Some(self.settle(r, Some(GameEvent::PoolChanged)))
            }
            Command::TakeOffer(i) => {
                let needs_card = match &self.run.room {
                    Some(Room::QuickShop(shop)) => {
                        shop.offers
                            .get(i)
                            .is_some_and(|o| o.kind.needs_deck_card() && !o.taken)
                            && shop.taken < SHOP_PICKS
                    }
                    _ => false,
                };
                if needs_card {
                    self.picking = Some(Pick::QuickOffer(i));
                    return Some(Vec::new());
                }
                let rare = matches!(
                    &self.run.room,
                    Some(Room::QuickShop(shop))
                        if shop.offers.get(i).is_some_and(|o| o.kind == OfferKind::RareCards)
                );
                let r = self.run.take_offer(i, None);
                // Only the rare-card choice just taken arrives as rewards.
                if rare && r.is_ok() {
                    self.rewards_open = self.run.rewards.is_some();
                }
                Some(self.settle(
                    r,
                    Some(GameEvent::Bought {
                        kind: BuyKind::Offer,
                        index: i,
                    }),
                ))
            }
            _ => None,
        }
    }
}

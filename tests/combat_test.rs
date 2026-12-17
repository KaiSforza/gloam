use sts_tui::game::cards::{starter_deck, Strike};
use sts_tui::game::combat::Combat;
use sts_tui::game::enemy::cultist;

#[test]
fn starting_combat_draws_five_cards() {
    let combat = Combat::new(vec![cultist()], starter_deck(), 80, 80, 7);
    assert_eq!(combat.hand.len(), 5);
    assert_eq!(combat.player_hp, 80);
    assert!(!combat.enemies.is_empty());
}

#[test]
fn playing_strike_costs_one_energy_and_reduces_enemy_hp() {
    let mut combat = Combat::new(vec![cultist()], starter_deck(), 80, 80, 7);
    let start_hp = combat.enemies[0].hp;
    let start_energy = combat.player_energy;
    combat.hand.clear();
    combat.hand.push(Box::new(Strike { upgraded: false }));
    combat.selected_hand = 0;
    combat.target = 0;
    assert!(combat.play_card(0));
    assert_eq!(combat.player_energy, start_energy - 1);
    assert!(combat.enemies[0].hp < start_hp);
    assert_eq!(combat.hand.len(), 0);
}
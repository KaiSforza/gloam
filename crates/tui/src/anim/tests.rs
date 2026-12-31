use super::*;
use gloam_art::{Animation, Frame, Sprite, Step};
use gloam_core::card::CardId;

const fn frame(name: &'static str) -> Frame {
    Frame {
        name,
        art: &["x"],
        color: None,
    }
}

const fn step(frame: &'static str, ms: u32, dx: i32, dy: i32) -> Step {
    Step {
        frame,
        ms,
        dx,
        dy,
        hit: false,
    }
}

/// A sprite with only an idle frame: the old effects do everything.
static PLAIN: Sprite = Sprite {
    name: "plain",
    width: 1,
    height: 1,
    palette: &[],
    frames: &[frame("idle")],
    animations: &[],
};

/// A sprite with every animation a combat plays.
static ANIMATED: Sprite = Sprite {
    name: "animated",
    width: 1,
    height: 1,
    palette: &[],
    frames: &[
        frame("idle"),
        frame("breathe"),
        frame("crouch"),
        frame("lunge"),
        frame("flinch"),
        frame("howl"),
        frame("sag"),
        frame("heap"),
        frame("ash"),
    ],
    animations: &[
        Animation {
            name: "idle",
            looped: true,
            steps: &[step("idle", 1100, 0, 0), step("breathe", 700, 0, 0)],
        },
        Animation {
            name: "windup",
            looped: false,
            steps: &[step("crouch", 90, 1, 0), step("crouch", 70, 2, 0)],
        },
        Animation {
            name: "attack",
            looped: false,
            steps: &[
                step("lunge", 80, -3, 0),
                step("lunge", 120, -6, 0),
                step("idle", 100, -2, 0),
            ],
        },
        Animation {
            name: "hit",
            looped: false,
            steps: &[
                step("flinch", 90, 2, 0),
                step("flinch", 90, 1, 0),
                step("idle", 60, 0, 0),
            ],
        },
        Animation {
            name: "debuff",
            looped: false,
            steps: &[step("howl", 150, 0, -1), step("idle", 80, 0, 0)],
        },
        Animation {
            name: "death",
            looped: false,
            steps: &[
                step("flinch", 110, 2, 0),
                step("sag", 150, 1, 0),
                step("heap", 200, 0, 0),
                step("ash", 160, 0, 0),
            ],
        },
    ],
};

/// Put `sprite` in place of the real one for `kind` (in this test only).
fn use_sprite(kind: EnemyKind, sprite: &'static Sprite) {
    sprite_override::set(kind, sprite);
}

/// Every enemy that has no sprite of the test's own gets the plain one.
fn plain_sprites() {
    for kind in EnemyKind::ALL {
        if sprite_override::get(kind).is_none() {
            use_sprite(kind, &PLAIN);
        }
    }
}

fn card(uid: u32, id: CardId) -> Card {
    Card {
        uid,
        id,
        upgraded: false,
    }
}

fn anchors() -> Anchors {
    plain_sprites();
    Anchors {
        bounds: Rect::new(0, 0, 150, 40),
        hand_area: Rect::new(0, 23, 150, 16),
        hand: vec![
            (1, Rect::new(30, 24, 14, 15)),
            (2, Rect::new(45, 24, 14, 15)),
            (3, Rect::new(60, 24, 14, 15)),
        ],
        hand_drawn: vec![
            (1, Rect::new(30, 24, 14, 15)),
            (2, Rect::new(45, 24, 14, 15)),
            (3, Rect::new(60, 24, 14, 15)),
        ],
        enemies: vec![
            EnemySnap {
                rect: Rect::new(40, 2, 30, 17),
                kind: EnemyKind::MireLeech,
                intent: gloam_core::enemy::mire_leech::BITE,
            },
            EnemySnap {
                rect: Rect::new(75, 2, 30, 17),
                kind: EnemyKind::SporeCluster,
                intent: gloam_core::enemy::spore_cluster::BURST,
            },
        ],
        player: Rect::new(2, 2, 30, 17),
        draw_pile: Rect::new(1, 38, 8, 1),
        discard_pile: Rect::new(14, 38, 12, 1),
        exhaust_pile: Rect::new(30, 38, 12, 1),
        center: Rect::new(0, 1, 150, 20),
        deck: Rect::new(100, 0, 8, 1),
        gold: Rect::new(80, 0, 8, 1),
        relics: Rect::new(120, 0, 8, 1),
    }
}

fn ctx<'a>(a: &'a Anchors, hand: &'a [Card], kinds: &'a [EnemyKind]) -> SchedCtx<'a> {
    SchedCtx {
        anchors: a,
        hand,
        draw: &[],
        kinds,
        player_block: 0,
        enemy_blocks: &[],
    }
}

fn live(speed: AnimSpeed) -> Anim {
    plain_sprites();
    Anim::new(speed)
}

#[test]
fn off_schedules_nothing_and_never_hides_anything() {
    let mut a = live(AnimSpeed::Off);
    let an = anchors();
    let evs = [Event::CardDrawn {
        card: card(9, CardId::Cut),
    }];
    a.schedule_combat(&evs, &ctx(&an, &[], &[]));
    assert!(!a.busy());
    assert!(!a.hidden(9));
    assert_eq!(a.flights().count(), 0);
    assert_eq!(a.hp(Combatant::Player, 40), 40);
    assert_eq!(a.nudge(Combatant::Player), 0);
    assert_eq!(a.slot(0), SlotView::Normal);
    assert_eq!(a.hand_x(1, 33), 33);
}

#[test]
fn speed_names_cycle_and_parse() {
    assert_eq!(AnimSpeed::Off.next(), AnimSpeed::Fast);
    assert_eq!(AnimSpeed::Fast.next(), AnimSpeed::Normal);
    assert_eq!(AnimSpeed::Normal.next(), AnimSpeed::Off);
    for s in AnimSpeed::ALL {
        assert_eq!(AnimSpeed::parse(s.name()), Some(s));
    }
    assert_eq!(AnimSpeed::parse("NORMAL"), Some(AnimSpeed::Normal));
    assert_eq!(AnimSpeed::parse("sideways"), None);
    assert!(AnimSpeed::Fast.scale() < AnimSpeed::Normal.scale());
}

#[test]
fn a_drawn_card_is_hidden_until_it_lands() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let c = card(7, CardId::Cut);
    a.schedule_combat(&[Event::CardDrawn { card: c }], &ctx(&an, &[c], &[]));
    assert!(a.busy());
    assert!(a.hidden(7));
    assert!(!a.hidden(8));
    a.tick(100, &an);
    assert!(a.hidden(7), "still in the air");
    let f = a.flights().next().unwrap();
    assert_eq!((f.from, f.to), (Anchor::DrawPile, Anchor::HandCard(7)));
    a.tick(400, &an);
    assert!(!a.hidden(7));
    assert!(!a.busy());
}

#[test]
fn draws_are_staggered() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let cs = [
        card(1, CardId::Cut),
        card(2, CardId::Shroud),
        card(3, CardId::Fade),
    ];
    let evs: Vec<Event> = cs.iter().map(|c| Event::CardDrawn { card: *c }).collect();
    a.schedule_combat(&evs, &ctx(&an, &cs, &[]));
    let starts: Vec<Ms> = a.flights.iter().map(|f| f.start).collect();
    assert!(starts[0] < starts[1] && starts[1] < starts[2], "{starts:?}");
    // The second card is not visible yet when time starts.
    assert!(a.flights().count() == 1);
}

#[test]
fn a_played_card_flies_to_its_target_then_to_the_discard_pile() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let c = card(2, CardId::Cut);
    a.schedule_combat(
        &[Event::CardPlayed {
            card: c,
            target: Some(1),
        }],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(a.flights.len(), 2);
    assert_eq!(a.flights[0].from, Anchor::Rect(Rect::new(45, 24, 14, 15)));
    assert_eq!(a.flights[0].to, Anchor::Enemy(1));
    assert_eq!(
        (a.flights[1].from, a.flights[1].to),
        (Anchor::Enemy(1), Anchor::DiscardPile)
    );
    assert!(
        a.flights[1].start >= a.flights[0].end(),
        "one after the other"
    );
}

#[test]
fn exhausting_cards_go_to_the_exhaust_pile_and_only_once() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let c = card(2, CardId::Siphon);
    a.schedule_combat(
        &[
            Event::CardPlayed {
                card: c,
                target: None,
            },
            Event::CardExhausted { card: c },
        ],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(a.flights.len(), 2, "no extra flight for the exhaust event");
    assert_eq!(a.flights[1].to, Anchor::ExhaustPile);
    assert!(
        a.flights[1].dur > a.flights[1].move_dur,
        "allow an arrival pulse"
    );
    assert_eq!(
        a.flights[0].to,
        Anchor::Player,
        "self-targeted cards go to you"
    );
}

#[test]
fn exhaust_count_and_pulse_follow_each_arrival() {
    let an = anchors();
    for speed in AnimSpeed::ALL {
        let mut a = live(speed);
        a.schedule_combat(
            &[
                Event::CardExhausted {
                    card: card(1, CardId::Sliver),
                },
                Event::CardExhausted {
                    card: card(2, CardId::Sliver),
                },
            ],
            &ctx(&an, &[], &[]),
        );
        if speed == AnimSpeed::Off {
            assert_eq!(a.exhaust_pile(2), (2, 0.0));
            continue;
        }
        // Each is shown in the middle first; the flights to the pile are what arrives.
        let leaving: Vec<&Flight> = a
            .flights
            .iter()
            .filter(|f| f.to == Anchor::ExhaustPile)
            .collect();
        assert_eq!(leaving.len(), 2);
        let first = leaving[0].start + leaving[0].move_dur;
        let second = leaving[1].start + leaving[1].move_dur;
        assert_eq!(a.flights[0].from, Anchor::Rect(an.hand[0].1));
        assert!(first < second, "simultaneous exhausts are staggered");
        assert_eq!(a.exhaust_pile(2), (0, 0.0));
        a.tick(first, &an);
        assert_eq!(a.exhaust_pile(2), (1, 1.0));
        a.tick(second - first, &an);
        assert_eq!(a.exhaust_pile(2), (2, 1.0));
        a.finish_all();
        assert_eq!(a.exhaust_pile(2), (2, 0.0));
    }
}

#[test]
fn powers_vanish_into_the_player_and_area_cards_to_the_middle() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(
        &[Event::CardPlayed {
            card: card(1, CardId::Miasma),
            target: None,
        }],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(a.flights[1].to, Anchor::Player);
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(
        &[Event::CardPlayed {
            card: card(1, CardId::Gale),
            target: None,
        }],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(a.flights[0].to, Anchor::Center);
}

#[test]
fn a_hit_floats_a_number_shakes_the_target_and_drains_its_hp() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let who = Combatant::Enemy(0);
    a.schedule_combat(
        &[Event::Damage {
            target: who,
            amount: 6,
            blocked: 0,
            hp_loss: 6,
            hp_left: 4,
        }],
        &ctx(&an, &[], &[]),
    );
    // Right away the bar still shows the old HP.
    assert_eq!(a.hp(who, 4), 10);
    let (f, _) = a.floaters().next().unwrap();
    assert_eq!(f.text, "-6");
    assert!(a.flash(who).is_some());
    a.tick(60, &an);
    assert_ne!(a.nudge(who), 0, "shaking");
    a.tick(80, &an);
    let mid = a.hp(who, 4);
    assert!((4..=10).contains(&mid), "{mid}");
    a.tick(600, &an);
    assert_eq!(a.hp(who, 4), 4);
    assert_eq!(a.nudge(who), 0);
    assert!(a.flash(who).is_none());
}

#[test]
fn a_blocked_hit_says_so_and_flashes_blue() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(
        &[Event::Damage {
            target: Combatant::Player,
            amount: 5,
            blocked: 5,
            hp_loss: 0,
            hp_left: 40,
        }],
        &ctx(&an, &[], &[]),
    );
    let (f, _) = a.floaters().next().unwrap();
    assert_eq!(f.text, "Blocked");
    assert_eq!(a.flash(Combatant::Player), Some(theme::BLOCK));
    assert_eq!(a.nudge(Combatant::Player), 0, "no shake without damage");
}

#[test]
fn you_strike_a_pose_for_what_happens_to_you_and_sway_when_idle() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let me = Combatant::Player;
    assert_eq!(a.pose(me), Pose::Normal);
    a.tick(1200, &an);
    assert_eq!(
        a.pose(me),
        Pose::Sway,
        "standing there, it settles the other way"
    );

    a.schedule_combat(
        &[Event::Damage {
            target: me,
            amount: 5,
            blocked: 0,
            hp_loss: 5,
            hp_left: 35,
        }],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(a.pose(me), Pose::Hit);
    a.tick(1500, &an);
    assert!(
        matches!(a.pose(me), Pose::Normal | Pose::Sway),
        "back on its feet"
    );

    a.schedule_combat(
        &[Event::BlockGained { who: me, amount: 5 }],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(a.pose(me), Pose::Blocking);
    // An enemy's block is not you guarding.
    assert_ne!(a.pose(Combatant::Enemy(0)), Pose::Blocking);
}

#[test]
fn a_blocked_hit_leaves_you_standing_and_no_animations_means_no_poses() {
    let an = anchors();
    let me = Combatant::Player;
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(
        &[Event::Damage {
            target: me,
            amount: 5,
            blocked: 5,
            hp_loss: 0,
            hp_left: 40,
        }],
        &ctx(&an, &[], &[]),
    );
    assert_ne!(a.pose(me), Pose::Hit, "nothing got through");

    let mut off = live(AnimSpeed::Off);
    off.schedule_combat(
        &[Event::BlockGained { who: me, amount: 5 }],
        &ctx(&an, &[], &[]),
    );
    off.tick(1200, &an);
    assert_eq!(off.pose(me), Pose::Normal);
}

#[test]
fn consecutive_hits_chain_the_hp_track() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let who = Combatant::Player;
    let evs: Vec<Event> = [(30, 24), (24, 18)]
        .iter()
        .map(|(before, after)| Event::Damage {
            target: who,
            amount: before - after,
            blocked: 0,
            hp_loss: before - after,
            hp_left: *after,
        })
        .collect();
    a.schedule_combat(&evs, &ctx(&an, &[], &[]));
    assert_eq!(a.hp(who, 18), 30);
    a.tick(140, &an);
    a.tick(1000, &an);
    assert_eq!(a.hp(who, 18), 18);
}

#[test]
fn events_are_sequenced_not_simultaneous() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(
        &[
            Event::EnemyActed {
                enemy: 0,
                mv: gloam_core::enemy::mire_leech::BITE,
            },
            Event::Damage {
                target: Combatant::Player,
                amount: 5,
                blocked: 0,
                hp_loss: 5,
                hp_left: 35,
            },
            Event::EnemyActed {
                enemy: 1,
                mv: gloam_core::enemy::spore_cluster::BURST,
            },
        ],
        &ctx(&an, &[], &[]),
    );
    let lunges: Vec<(usize, Ms)> = a
        .effects
        .iter()
        .filter(|e| e.fx == Fx::Lunge)
        .map(|e| match e.who {
            Combatant::Enemy(i) => (i, e.start),
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(lunges.len(), 2);
    assert!(lunges[0].1 < lunges[1].1, "{lunges:?}");
    let dmg = a.floaters.iter().find(|f| f.text == "-5").unwrap().start;
    assert!(
        lunges[0].1 < dmg && dmg < lunges[1].1,
        "the hit lands mid-turn"
    );
}

#[test]
fn a_lunge_moves_the_enemy_left_and_back() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let who = Combatant::Enemy(0);
    a.schedule_combat(
        &[Event::EnemyActed {
            enemy: 0,
            mv: gloam_core::enemy::mire_leech::BITE,
        }],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(a.nudge(who), 0);
    // First it steps back and rises, then it strikes.
    a.tick(55, &an);
    assert!(a.nudge(who) > 1, "{}", a.nudge(who));
    assert_eq!(a.lift(who), 1);
    a.tick(205, &an);
    assert!(a.nudge(who) < -3, "{}", a.nudge(who));
    a.tick(400, &an);
    assert_eq!(a.nudge(who), 0);
}

fn acts(enemy: usize) -> [Event; 2] {
    [
        Event::EnemyActed {
            enemy,
            mv: gloam_core::enemy::mire_leech::BITE,
        },
        Event::Damage {
            target: Combatant::Player,
            amount: 5,
            blocked: 0,
            hp_loss: 5,
            hp_left: 35,
        },
    ]
}

#[test]
fn enemies_pause_between_one_attack_and_the_next() {
    let an = anchors();
    let mut a = live(AnimSpeed::Normal);
    let events: Vec<Event> = acts(0).into_iter().chain(acts(1)).collect();
    a.schedule_combat(&events, &ctx(&an, &[], &[]));
    let windups: Vec<Ms> = a
        .effects
        .iter()
        .filter(|e| e.fx == Fx::Windup)
        .map(|e| e.start)
        .collect();
    let lunges: Vec<Ms> = a
        .effects
        .iter()
        .filter(|e| e.fx == Fx::Lunge)
        .map(|e| e.start)
        .collect();
    assert_eq!(windups.len(), 2);
    assert_eq!(
        lunges[0],
        windups[0] + WINDUP_MS,
        "the lunge follows the wind-up"
    );
    // The next enemy starts only after the first hit has landed, plus a breath.
    let hit = a.floaters.iter().find(|f| f.text == "-5").unwrap().start;
    assert!(windups[1] >= hit + ENEMY_GAP_MS, "{windups:?} hit at {hit}");
    // And it all runs about half as fast again as it did.
    assert!(windups[1] - windups[0] <= 600, "{windups:?}");
}

#[test]
fn faster_speeds_shorten_the_pauses_too() {
    let an = anchors();
    let gap = |speed| {
        let mut a = live(speed);
        let events: Vec<Event> = acts(0).into_iter().chain(acts(1)).collect();
        a.schedule_combat(&events, &ctx(&an, &[], &[]));
        let starts: Vec<Ms> = a
            .effects
            .iter()
            .filter(|e| e.fx == Fx::Windup)
            .map(|e| e.start)
            .collect();
        starts[1] - starts[0]
    };
    assert!(gap(AnimSpeed::Fast) < gap(AnimSpeed::Normal));
}

#[test]
fn an_attack_swings_you_toward_the_enemy_and_a_skill_does_nothing() {
    let an = anchors();
    let me = Combatant::Player;
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(
        &[Event::CardPlayed {
            card: card(1, CardId::Cut),
            target: Some(0),
        }],
        &ctx(&an, &[], &[]),
    );
    a.tick(100, &an);
    assert!(a.nudge(me) > 1, "{}", a.nudge(me));
    assert_eq!(a.lift(me), 1, "you rise as you swing");
    a.finish_all();

    a.schedule_combat(
        &[Event::CardPlayed {
            card: card(2, CardId::Shroud),
            target: None,
        }],
        &ctx(&an, &[], &[]),
    );
    for t in [100, 160, 260] {
        a.tick(t, &an);
        assert_eq!(a.flash(me), None, "a Skill leaves you alone");
        assert_eq!(a.nudge(me), 0, "a Skill doesn't move you");
        assert_eq!(a.lift(me), 0);
    }
}

#[test]
fn an_enemy_is_knocked_back_when_hit_and_you_shudder() {
    let an = anchors();
    let hit = |target| Event::Damage {
        target,
        amount: 6,
        blocked: 0,
        hp_loss: 6,
        hp_left: 20,
    };
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(&[hit(Combatant::Enemy(0))], &ctx(&an, &[], &[]));
    a.tick(20, &an);
    assert!(a.nudge(Combatant::Enemy(0)) >= 2);
    a.tick(400, &an);
    assert_eq!(a.nudge(Combatant::Enemy(0)), 0);

    a.finish_all();
    a.schedule_combat(&[hit(Combatant::Player)], &ctx(&an, &[], &[]));
    assert!(a.effects.iter().any(|e| e.fx == Fx::Shake));
    assert!(!a.effects.iter().any(|e| e.fx == Fx::Recoil));
}

#[test]
fn idle_is_a_blink_out_of_step_and_never_counts_as_busy() {
    let an = anchors();
    let mut a = live(AnimSpeed::Normal);
    let (mut shut, mut together) = (0, 0);
    for _ in 0..720 {
        a.tick(10, &an);
        assert!(!a.busy(), "idle motion isn't an animation to wait for");
        let eyes = [
            a.blink(Combatant::Player),
            a.blink(Combatant::Enemy(0)),
            a.blink(Combatant::Enemy(1)),
        ];
        shut += eyes.iter().filter(|b| **b).count();
        together += usize::from(eyes.iter().all(|b| *b));
        // Nothing rises or moves while idle.
        assert_eq!(a.lift(Combatant::Player), 0);
        assert_eq!(a.nudge(Combatant::Enemy(0)), 0);
    }
    assert!(shut > 0, "everyone blinks now and then");
    assert!(shut < 3 * 720 / 10, "but only briefly");
    assert_eq!(together, 0, "never all at once");
    let off = live(AnimSpeed::Off);
    assert!(!off.blink(Combatant::Player));
}

#[test]
fn blinks_come_at_a_natural_pace_but_never_on_a_beat() {
    let an = anchors();
    for who in [Combatant::Player, Combatant::Enemy(0), Combatant::Enemy(2)] {
        let mut a = live(AnimSpeed::Normal);
        let (mut starts, mut was_shut) = (Vec::new(), false);
        for t in (0..120_000u64).step_by(10) {
            a.tick(10, &an);
            let shut = a.blink(who);
            if shut && !was_shut {
                starts.push(t);
            }
            was_shut = shut;
        }
        // A double blink is one blink to the eye: count a second within half a second as
        // the same.
        let mut singles: Vec<u64> = Vec::new();
        for s in starts {
            if singles.last().is_none_or(|l| s - l > 500) {
                singles.push(s);
            }
        }
        let gaps: Vec<u64> = singles.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(
            gaps.len() > 20,
            "{who:?}: {} blinks in 2 minutes",
            gaps.len()
        );
        assert!(
            gaps.iter().all(|g| (2_000..=4_800).contains(g)),
            "{who:?}: {gaps:?}"
        );
        assert!(
            gaps.iter().any(|g| g.abs_diff(gaps[0]) > 300),
            "{who:?} is on a beat"
        );
    }
}

#[test]
fn energy_orbs_follow_the_events() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(&[Event::EnergyChanged { energy: 3 }], &ctx(&an, &[], &[]));
    assert_eq!(a.energy(3), 3);
    a.finish_all();
    a.last_energy = Some(3.0);
    a.schedule_combat(&[Event::EnergyChanged { energy: 2 }], &ctx(&an, &[], &[]));
    assert_eq!(a.energy(2), 3, "still the old value for a moment");
    a.tick(300, &an);
    assert_eq!(a.energy(2), 2);
}

#[test]
fn intents_change_when_the_enemy_has_acted() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(
        &[
            Event::EnemyActed {
                enemy: 0,
                mv: gloam_core::enemy::mire_leech::BITE,
            },
            Event::EnemyIntent {
                enemy: 0,
                mv: gloam_core::enemy::mire_leech::LATCH,
            },
        ],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(
        a.intent(0, gloam_core::enemy::mire_leech::LATCH),
        gloam_core::enemy::mire_leech::BITE
    );
    a.tick(300, &an);
    assert_eq!(
        a.intent(0, gloam_core::enemy::mire_leech::LATCH),
        gloam_core::enemy::mire_leech::LATCH
    );
    assert_eq!(
        a.intent(1, gloam_core::enemy::bog_wisp::ZAP),
        gloam_core::enemy::bog_wisp::ZAP,
        "others untouched"
    );
}

fn enemy_turn() -> [Event; 7] {
    [
        Event::EnemyActed {
            enemy: 0,
            mv: gloam_core::enemy::mire_leech::BITE,
        },
        Event::EnemyIntent {
            enemy: 0,
            mv: gloam_core::enemy::mire_leech::LATCH,
        },
        Event::EnemyActed {
            enemy: 1,
            mv: gloam_core::enemy::spore_cluster::BURST,
        },
        Event::EnemyIntent {
            enemy: 1,
            mv: gloam_core::enemy::spore_cluster::PUFF,
        },
        Event::TurnStarted { turn: 2 },
        Event::EnergyChanged { energy: 3 },
        Event::Shuffled,
    ]
}

/// When each enemy's intent hides and when they all come back.
fn hide_times(a: &Anim) -> (Ms, Ms, Ms) {
    let from = |who| {
        a.intents_hidden
            .iter()
            .find(|w| w.0 == who)
            .map(|w| w.1)
            .unwrap()
    };
    let back = a.intents_hidden.iter().map(|w| w.2).max().unwrap();
    (from(0), from(1), back)
}

#[test]
fn an_intent_hides_only_once_its_enemy_has_acted_until_the_next_turn_starts() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    assert!(!a.intent_hidden(0) && !a.intent_hidden(1));
    a.schedule_combat(&enemy_turn(), &ctx(&an, &[], &[]));
    let (first, second, back) = hide_times(&a);
    assert!(first < second && second < back);
    // End Turn pressed: the second is still there, and so is the first until it acts.
    assert!(!a.intent_hidden(1));
    a.tick(first, &an);
    assert!(a.intent_hidden(0), "it has acted");
    assert!(!a.intent_hidden(1), "the other has not yet");
    a.tick(second - first, &an);
    assert!(a.intent_hidden(0) && a.intent_hidden(1), "both have acted");
    a.tick(back - second, &an);
    assert!(
        !a.intent_hidden(0) && !a.intent_hidden(1),
        "the new turn has begun"
    );
}

#[test]
fn a_skipped_enemy_phase_shows_every_intent() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(&enemy_turn(), &ctx(&an, &[], &[]));
    a.tick(hide_times(&a).1, &an);
    assert!(a.intent_hidden(1));
    a.finish_all();
    assert!(!a.intent_hidden(0) && !a.intent_hidden(1));
}

#[test]
fn an_enemy_that_does_not_act_keeps_its_intent() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(&enemy_turn()[..1], &ctx(&an, &[], &[]));
    a.tick(100, &an);
    assert!(a.intent_hidden(0));
    assert!(!a.intent_hidden(1), "it never acted");
}

#[test]
fn intents_are_never_hidden_with_animations_off() {
    let mut a = live(AnimSpeed::Off);
    let an = anchors();
    a.schedule_combat(&enemy_turn(), &ctx(&an, &[], &[]));
    a.tick(1000, &an);
    assert!(!a.intent_hidden(0) && !a.intent_hidden(1));
}

#[test]
fn a_turn_with_no_enemy_phase_hides_nothing() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(&[Event::TurnStarted { turn: 2 }], &ctx(&an, &[], &[]));
    assert!(!a.intent_hidden(0));
}

#[test]
fn a_move_that_is_not_an_attack_pulses_in_place_instead_of_lunging() {
    use gloam_core::enemy::{bog_wisp, mire_leech};
    assert_eq!(MoveKind::of(mire_leech::BITE), MoveKind::Attack);
    assert_eq!(MoveKind::of(bog_wisp::FLICKER), MoveKind::Block);
    let who = Combatant::Enemy(0);
    let an = anchors();
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(
        &[Event::EnemyActed {
            enemy: 0,
            mv: bog_wisp::FLICKER,
        }],
        &ctx(&an, &[], &[]),
    );
    assert!(a.effects.iter().any(|e| e.fx == Fx::Pulse && e.who == who));
    assert!(
        a.effects
            .iter()
            .any(|e| e.fx == Fx::Flash(theme::BLOCK) && e.who == who),
        "steel for block"
    );
    assert!(
        !a.effects
            .iter()
            .any(|e| e.fx == Fx::Lunge || e.fx == Fx::Windup)
    );
    a.tick(100, &an);
    assert_eq!(a.lift(who), 1, "it rises");
    assert_eq!(a.nudge(who), 0, "and stays where it stands");
    assert_eq!(a.flash(who), Some(theme::BLOCK));
    a.tick(600, &an);
    assert_eq!(a.lift(who), 0);
}

#[test]
fn a_debuff_glows_purple_on_you_and_an_attack_still_lunges() {
    use gloam_core::enemy::{charred_zealot, mire_leech, smoke_drake};
    let an = anchors();
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(
        &[Event::EnemyActed {
            enemy: 0,
            mv: smoke_drake::SMOG,
        }],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(MoveKind::of(smoke_drake::SMOG), MoveKind::Debuff);
    assert_eq!(MoveKind::of(charred_zealot::FERVOR), MoveKind::Buff);
    assert_eq!(
        MoveKind::of(mire_leech::LATCH),
        MoveKind::Attack,
        "hits too"
    );
    assert!(a.effects.iter().any(|e| e.fx == Fx::Pulse));
    assert!(
        a.effects
            .iter()
            .any(|e| e.fx == Fx::Flash(theme::POWER) && e.who == Combatant::Player)
    );
    let mut b = live(AnimSpeed::Normal);
    b.schedule_combat(
        &[Event::EnemyActed {
            enemy: 0,
            mv: mire_leech::BITE,
        }],
        &ctx(&an, &[], &[]),
    );
    assert!(b.effects.iter().any(|e| e.fx == Fx::Lunge));
    assert!(!b.effects.iter().any(|e| e.fx == Fx::Pulse));
}

#[test]
fn the_move_pulse_is_none_when_off_and_quicker_when_fast() {
    use gloam_core::enemy::bog_wisp;
    let an = anchors();
    let dur = |speed| {
        let mut a = live(speed);
        a.schedule_combat(
            &[Event::EnemyActed {
                enemy: 0,
                mv: bog_wisp::FLICKER,
            }],
            &ctx(&an, &[], &[]),
        );
        a.effects.iter().find(|e| e.fx == Fx::Pulse).map(|e| e.dur)
    };
    assert_eq!(dur(AnimSpeed::Off), None);
    assert!(dur(AnimSpeed::Fast) < dur(AnimSpeed::Normal));
}

#[test]
fn a_dying_enemy_dissolves_and_then_a_new_one_appears() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(
        &[
            Event::EnemyDied { enemy: 1 },
            Event::EnemySpawned {
                enemy: 1,
                kind: EnemyKind::Sporeling,
            },
        ],
        &ctx(&an, &[], &[EnemyKind::Sporeling]),
    );
    // At first the old one is still there, intact.
    assert_eq!(
        a.slot(1),
        SlotView::Ghost {
            kind: EnemyKind::SporeCluster,
            dissolve: 0.0,
            exit: Exit::Dies,
        }
    );
    a.tick(220, &an);
    match a.slot(1) {
        SlotView::Ghost {
            kind,
            dissolve,
            exit,
        } => {
            assert_eq!(kind, EnemyKind::SporeCluster);
            assert_eq!(exit, Exit::Dies);
            assert!(dissolve > 0.2 && dissolve < 0.8, "{dissolve}");
        }
        other => panic!("{other:?}"),
    }
    // A Mire enemy takes 700 ms to go out.
    a.tick(500, &an);
    assert_eq!(a.slot(1), SlotView::Vacant, "an empty moment between");
    a.tick(100, &an);
    assert!(
        matches!(a.slot(1), SlotView::Appearing { .. }),
        "{:?}",
        a.slot(1)
    );
    a.tick(700, &an);
    assert_eq!(a.slot(1), SlotView::Normal);
    assert_eq!(a.slot(0), SlotView::Normal);
}

#[test]
fn an_enemy_that_runs_away_runs_off_instead_of_dying() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(&[Event::EnemyFled { enemy: 0 }], &ctx(&an, &[], &[]));
    assert!(matches!(
        a.slot(0),
        SlotView::Ghost {
            exit: Exit::Flees,
            ..
        }
    ));
    a.tick(250, &an);
    match a.slot(0) {
        SlotView::Ghost { dissolve, exit, .. } => {
            assert_eq!(exit, Exit::Flees);
            assert!(dissolve > 0.3 && dissolve < 0.7, "{dissolve}");
        }
        other => panic!("{other:?}"),
    }
    a.tick(300, &an);
    assert_eq!(a.slot(0), SlotView::Normal, "gone after half a second");
}

#[test]
fn a_boss_takes_longer_to_die_than_a_normal_enemy() {
    use crate::anim::death::duration_ms;
    assert!(duration_ms(EnemyKind::MotherMire) > duration_ms(EnemyKind::MireLeech));
    assert!(duration_ms(EnemyKind::MotherMire) < 1500);
}

#[test]
fn a_death_without_a_replacement_just_ends_normally() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(&[Event::EnemyDied { enemy: 0 }], &ctx(&an, &[], &[]));
    assert!(matches!(a.slot(0), SlotView::Ghost { .. }));
    a.tick(2000, &an);
    assert_eq!(a.slot(0), SlotView::Normal);
    assert!(!a.busy());
}

#[test]
fn a_summon_into_an_old_slot_shows_it_empty_first() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(
        &[Event::EnemySpawned {
            enemy: 0,
            kind: EnemyKind::MireLeech,
        }],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(a.slot(0), SlotView::Vacant);
    a.tick(1000, &an);
    assert_eq!(a.slot(0), SlotView::Normal);
}

#[test]
fn skipping_finishes_everything_at_once() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let c = card(1, CardId::Cut);
    a.schedule_combat(
        &[
            Event::CardDrawn { card: c },
            Event::Damage {
                target: Combatant::Player,
                amount: 5,
                blocked: 0,
                hp_loss: 5,
                hp_left: 35,
            },
            Event::EnemyDied { enemy: 0 },
        ],
        &ctx(&an, &[c], &[]),
    );
    assert!(a.busy() && a.hidden(1));
    a.finish_all();
    assert!(!a.busy());
    assert!(!a.hidden(1));
    assert_eq!(a.hp(Combatant::Player, 35), 35);
    assert_eq!(a.slot(0), SlotView::Normal);
    assert_eq!(a.flights().count() + a.floaters().count(), 0);
}

#[test]
fn new_actions_queue_after_the_current_ones() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let c1 = card(1, CardId::Cut);
    let c2 = card(2, CardId::Cut);
    a.schedule_combat(
        &[Event::CardPlayed {
            card: c1,
            target: Some(0),
        }],
        &ctx(&an, &[], &[]),
    );
    let first_end = a.cursor;
    a.schedule_combat(
        &[Event::CardPlayed {
            card: c2,
            target: Some(0),
        }],
        &ctx(&an, &[], &[]),
    );
    assert!(
        a.flights[2].start >= first_end,
        "{} {}",
        a.flights[2].start,
        first_end
    );
}

#[test]
fn a_key_or_click_does_not_cut_the_hand_slide_short() {
    let mut a = live(AnimSpeed::Normal);
    let mut an = anchors();
    an.hand = vec![(1, Rect::new(30, 24, 14, 15))];
    a.hand_x.insert(1, 50.0);
    a.tick(10, &an);
    a.finish_all();
    // Still on its way: it closes up smoothly instead of jumping.
    assert!(a.hand_x(1, 30) > 30);
    a.tick(2000, &an);
    assert_eq!(a.hand_x(1, 30), 30);
}

#[test]
fn the_hand_slides_toward_home_not_toward_where_it_is_drawn() {
    let mut a = live(AnimSpeed::Normal);
    let mut an = anchors();
    an.hand = vec![(1, Rect::new(30, 24, 14, 15))];
    an.hand_drawn = vec![(1, Rect::new(50, 24, 14, 15))];
    // Flights find the card where it is drawn...
    assert_eq!(an.hand_rect(1).unwrap().x, 50);
    // ... but its slide ends at home.
    a.hand_x.insert(1, 50.0);
    a.tick(2000, &an);
    assert_eq!(a.hand_x(1, 30), 30);
}

// ---- the bog intro -------------------------------------------------------------

#[test]
fn the_intro_takes_the_animation_speed_and_is_skipped_with_everything_else() {
    let area = Rect::new(0, 0, 150, 40);
    let mut lengths = Vec::new();
    for speed in [AnimSpeed::Fast, AnimSpeed::Normal] {
        let mut a = live(speed);
        a.begin_intro(Buffer::empty(area));
        assert!(a.in_intro() && a.busy());
        lengths.push(a.intro.as_ref().unwrap().dur);
        a.finish_all();
        assert!(!a.in_intro() && !a.busy());
    }
    assert!(lengths[0] < lengths[1], "{lengths:?}");
    assert_eq!(lengths[1], crate::view::intro::INTRO_MS);
    let mut off = live(AnimSpeed::Off);
    off.begin_intro(Buffer::empty(area));
    assert!(!off.in_intro());
}

#[test]
fn the_intro_ends_when_its_time_is_up() {
    let area = Rect::new(0, 0, 150, 40);
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.begin_intro(Buffer::empty(area));
    a.tick(crate::view::intro::INTRO_MS - 1, &an);
    assert!(a.in_intro());
    a.tick(2, &an);
    assert!(!a.in_intro(), "finished scripts are cleared");
}

// ---- exhausted cards are shown before they go --------------------------------

#[test]
fn a_card_exhausted_without_being_played_is_shown_then_exhausted() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let c = card(1, CardId::Gnaw);
    a.schedule_combat(&[Event::CardExhausted { card: c }], &ctx(&an, &[], &[]));
    assert_eq!(a.flights.len(), 2);
    let (show, go) = (a.flights[0].clone(), a.flights[1].clone());
    assert_eq!(show.from, Anchor::Rect(an.hand[0].1));
    assert_eq!(show.to, Anchor::Display(0));
    assert_eq!(go.from, Anchor::Display(0));
    assert_eq!(go.to, Anchor::ExhaustPile);
    assert!(go.dur > go.move_dur, "the pile still pulses on arrival");
    // The same time to look at it as a created card has.
    let mut b = live(AnimSpeed::Normal);
    b.schedule_combat(&[added(9)], &ctx(&an, &[], &[]));
    let rest = |f: &[Flight]| f[1].start - (f[0].start + f[0].move_dur);
    assert_eq!(rest(&a.flights), rest(&b.flights));
}

#[test]
fn several_exhausted_together_are_side_by_side() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let evs: Vec<Event> = (1..=3)
        .map(|u| Event::CardExhausted {
            card: card(u, CardId::Haze),
        })
        .collect();
    a.schedule_combat(&evs, &ctx(&an, &[], &[]));
    let xs: Vec<u16> = a
        .flights
        .iter()
        .filter(|f| f.to != Anchor::ExhaustPile)
        .map(|f| an.resolve(f.to).x)
        .collect();
    assert_eq!(xs.len(), 3);
    assert_eq!(xs[1] - xs[0], CARD_SIZE.0 + 1);
    assert_eq!(xs[2] - xs[1], CARD_SIZE.0 + 1);
}

#[test]
fn a_whole_hand_exhausted_at_once_still_fits_the_screen() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let evs: Vec<Event> = (1..=10)
        .map(|u| Event::CardExhausted {
            card: card(u, CardId::Haze),
        })
        .collect();
    a.schedule_combat(&evs, &ctx(&an, &[], &[]));
    for f in a.flights.iter().filter(|f| f.to != Anchor::ExhaustPile) {
        let r = an.resolve(f.to);
        assert!(r.x + r.width <= an.bounds.width, "{r:?}");
    }
}

#[test]
fn a_played_card_that_exhausts_is_not_shown_again() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let c = card(2, CardId::Siphon);
    a.schedule_combat(
        &[
            Event::CardPlayed {
                card: c,
                target: None,
            },
            Event::CardExhausted { card: c },
        ],
        &ctx(&an, &[], &[]),
    );
    assert!(
        a.flights
            .iter()
            .all(|f| !matches!(f.to, Anchor::Display(_)))
    );
}

// ---- who made the card decides whether it is shown ----------------------------

#[test]
fn cards_made_by_a_played_card_go_straight_in_but_an_enemys_are_shown() {
    let an = anchors();
    let hand = [card(5, CardId::Sliver)];
    let made = Event::CardAdded {
        card: card(5, CardId::Sliver),
    };
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(
        &[
            Event::CardPlayed {
                card: card(1, CardId::SliverStorm),
                target: None,
            },
            made.clone(),
        ],
        &ctx(&an, &hand, &[]),
    );
    let new: Vec<&Flight> = a
        .flights
        .iter()
        .filter(|f| f.from == Anchor::Player && f.tint == Some(theme::STATUS))
        .collect();
    assert_eq!(new.len(), 1);
    assert_eq!(new[0].to, Anchor::HandCard(5), "no stop in the middle");
    assert!(
        a.flights
            .iter()
            .all(|f| !matches!(f.to, Anchor::Display(_)))
    );

    // The same card made by an enemy's move is shown.
    let mut b = live(AnimSpeed::Normal);
    b.schedule_combat(
        &[
            Event::EnemyActed {
                enemy: 0,
                mv: gloam_core::enemy::mire_leech::BITE,
            },
            made,
        ],
        &ctx(&an, &hand, &[]),
    );
    assert!(b.flights.iter().any(|f| matches!(f.to, Anchor::Display(_))));
}

// ---- created cards are shown before they go --------------------------------

fn added(uid: u32) -> Event {
    Event::CardAdded {
        card: card(uid, CardId::Burn),
    }
}

/// The two flights of the one created card the test made: where it is shown, and where
/// it goes. (Flights know a card by what it is, not by its uid.)
fn shown_then_sent(a: &Anim, _uid: u32) -> (Flight, Flight) {
    assert_eq!(a.flights.len(), 2, "one card, two flights");
    (a.flights[0].clone(), a.flights[1].clone())
}

#[test]
fn a_card_made_into_the_hand_is_shown_in_the_middle_then_flies_to_the_hand() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let hand = [card(2, CardId::Burn)];
    a.schedule_combat(&[added(2)], &ctx(&an, &hand, &[]));
    assert_eq!(a.flights.len(), 2);
    let (show, go) = shown_then_sent(&a, 2);
    assert_eq!(show.to, Anchor::Display(0));
    assert_eq!(go.from, Anchor::Display(0));
    assert_eq!(go.to, Anchor::HandCard(2));
    assert!(go.start >= show.start + show.move_dur, "it rests first");
    assert!(
        go.start - (show.start + show.move_dur) >= 300,
        "long enough to read"
    );
    // The middle of the screen, both ways.
    let at = an.resolve(Anchor::Display(0));
    assert_eq!(at.x + at.width / 2, 75);
    assert_eq!(at.y + at.height / 2, 20);
    // The slot in the hand stays empty until it has arrived.
    assert!(a.hidden(2));
    a.tick(go.end() - a.now() - 1, &an);
    assert!(a.hidden(2));
    a.tick(2, &an);
    assert!(!a.hidden(2));
}

#[test]
fn a_card_made_into_the_discard_pile_is_shown_to_the_right() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(&[added(7)], &ctx(&an, &[], &[]));
    let (show, go) = shown_then_sent(&a, 7);
    assert!(
        matches!(show.to, Anchor::Display(dx) if dx > 0),
        "{:?}",
        show.to
    );
    assert_eq!(go.to, Anchor::DiscardPile);
    assert!(an.resolve(show.to).x > an.resolve(Anchor::Display(0)).x);
}

#[test]
fn a_card_made_into_the_draw_pile_is_shown_to_the_left() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let draw = [card(7, CardId::Burn)];
    let c = SchedCtx {
        draw: &draw,
        ..ctx(&an, &[], &[])
    };
    a.schedule_combat(&[added(7)], &c);
    let (show, go) = shown_then_sent(&a, 7);
    assert!(
        matches!(show.to, Anchor::Display(dx) if dx < 0),
        "{:?}",
        show.to
    );
    assert_eq!(go.to, Anchor::DrawPile);
    assert!(an.resolve(show.to).x < an.resolve(Anchor::Display(0)).x);
}

#[test]
fn several_made_together_are_shown_side_by_side_and_leave_after_the_last_arrives() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(&[added(7), added(8), added(9)], &ctx(&an, &[], &[]));
    assert_eq!(a.flights.len(), 6);
    let spots: Vec<Anchor> = a
        .flights
        .iter()
        .filter(|f| f.from == Anchor::Player)
        .map(|f| f.to)
        .collect();
    let xs: Vec<u16> = spots.iter().map(|s| an.resolve(*s).x).collect();
    assert_eq!(xs.len(), 3);
    // One card's width and a gap apart, in a row at the same height.
    assert_eq!(xs[1] - xs[0], CARD_SIZE.0 + 1);
    assert_eq!(xs[2] - xs[1], CARD_SIZE.0 + 1);
    let ys: Vec<u16> = spots.iter().map(|s| an.resolve(*s).y).collect();
    assert!(ys.iter().all(|y| *y == ys[0]));
    // Nobody leaves before the last one has arrived.
    let last_arrived = a
        .flights
        .iter()
        .filter(|f| f.from == Anchor::Player)
        .map(|f| f.start + f.move_dur)
        .max()
        .unwrap();
    for f in a.flights.iter().filter(|f| f.to == Anchor::DiscardPile) {
        assert!(f.start >= last_arrived, "{} < {last_arrived}", f.start);
    }
}

#[test]
fn what_comes_after_waits_while_created_cards_are_shown() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let evs = [added(7), Event::HandFull];
    a.schedule_combat(&evs, &ctx(&an, &[], &[]));
    let leave = a
        .flights
        .iter()
        .find(|f| f.to == Anchor::DiscardPile)
        .unwrap();
    let label = a
        .floaters
        .iter()
        .find(|f| f.text == "Hand is full...")
        .unwrap();
    assert!(
        label.start >= leave.start,
        "{} < {}",
        label.start,
        leave.start
    );
}

fn ctx_with_block<'a>(a: &'a Anchors, player_block: i32, enemy_blocks: &'a [i32]) -> SchedCtx<'a> {
    SchedCtx {
        player_block,
        enemy_blocks,
        ..ctx(a, &[], &[])
    }
}

#[test]
fn block_builds_up_instead_of_appearing() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(
        &[
            Event::TurnStarted { turn: 1 },
            Event::BlockGained {
                who: Combatant::Player,
                amount: 8,
            },
        ],
        &ctx_with_block(&an, 8, &[0, 0]),
    );
    assert_eq!(a.block(Combatant::Player, 8), 0, "not there yet");
    a.tick(150, &an);
    let mid = a.block(Combatant::Player, 8);
    assert!((0..8).contains(&mid), "{mid}");
    a.tick(2000, &an);
    assert_eq!(a.block(Combatant::Player, 8), 8);
}

#[test]
fn block_stays_until_the_hit_lands_then_wears_off_with_the_turn() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    // You ended the turn holding 5 Block; the enemy hits for 8: 5 soaked, 3 through.
    a.last_block.insert(Combatant::Player, 5.0);
    a.schedule_combat(
        &[
            Event::EnemyActed {
                enemy: 0,
                mv: gloam_core::enemy::bog_wisp::FLICKER,
            },
            Event::Damage {
                target: Combatant::Player,
                amount: 8,
                blocked: 5,
                hp_loss: 3,
                hp_left: 37,
            },
            Event::TurnStarted { turn: 2 },
        ],
        // After it all, the block is gone.
        &ctx_with_block(&an, 0, &[0, 0]),
    );
    assert_eq!(
        a.block(Combatant::Player, 0),
        5,
        "the block is still up when the enemy starts to act"
    );
    // The attack lands around 200 ms in; just before it, the block is still whole.
    a.tick(150, &an);
    assert_eq!(a.block(Combatant::Player, 0), 5);
    // It is used up over a moment, not at once.
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..100 {
        a.tick(10, &an);
        seen.insert(a.block(Combatant::Player, 0));
    }
    assert!(seen.len() > 2, "block should drain in steps: {seen:?}");
    assert!(seen.iter().all(|b| (0..=5).contains(b)), "{seen:?}");
    a.tick(5000, &an);
    assert_eq!(a.block(Combatant::Player, 0), 0);
}

#[test]
fn block_you_keep_stays_and_an_enemys_wears_off_before_it_acts() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.last_block.insert(Combatant::Player, 4.0);
    a.last_block.insert(Combatant::Enemy(0), 6.0);
    a.schedule_combat(
        &[
            Event::EnemyActed {
                enemy: 0,
                mv: gloam_core::enemy::bog_wisp::FLICKER,
            },
            Event::TurnStarted { turn: 2 },
        ],
        // Barricade-like: 4 is kept. The enemy has none left.
        &ctx_with_block(&an, 4, &[0, 0]),
    );
    assert_eq!(a.block(Combatant::Enemy(0), 0), 6, "still there at first");
    a.tick(5000, &an);
    assert_eq!(a.block(Combatant::Enemy(0), 0), 0);
    assert_eq!(a.block(Combatant::Player, 4), 4);
}

#[test]
fn a_new_fight_forgets_the_last_ones_block() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.last_block.insert(Combatant::Player, 9.0);
    a.schedule_combat(
        &[Event::TurnStarted { turn: 1 }],
        &ctx_with_block(&an, 0, &[0, 0]),
    );
    assert_eq!(a.block(Combatant::Player, 0), 0);
}

#[test]
fn block_is_just_the_real_number_with_animations_off() {
    let mut a = live(AnimSpeed::Off);
    let an = anchors();
    a.schedule_combat(
        &[Event::BlockGained {
            who: Combatant::Player,
            amount: 3,
        }],
        &ctx_with_block(&an, 3, &[0, 0]),
    );
    assert_eq!(a.block(Combatant::Player, 3), 3);
}

#[test]
fn fast_is_quicker_than_normal() {
    let an = anchors();
    let events = [Event::Damage {
        target: Combatant::Player,
        amount: 5,
        blocked: 0,
        hp_loss: 5,
        hp_left: 35,
    }];
    let end = |s| {
        let mut a = live(s);
        a.schedule_combat(&events, &ctx(&an, &[], &[]));
        a.end
    };
    assert!(end(AnimSpeed::Fast) < end(AnimSpeed::Normal));
}

#[test]
fn labels_for_other_events() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(
        &[
            Event::StatusChanged {
                who: Combatant::Enemy(0),
                status: Status::Weak,
                delta: 2,
                total: 2,
            },
            Event::BlockGained {
                who: Combatant::Player,
                amount: 7,
            },
            Event::PhaseChanged { enemy: 1, phase: 2 },
            Event::Enraged { enemy: 0 },
            Event::Shuffled,
        ],
        &ctx(&an, &[], &[]),
    );
    let texts: Vec<&str> = a.floaters.iter().map(|f| f.text.as_str()).collect();
    let weak = format!("+2 {}", icons::status_glyphs(Status::Weak));
    for want in [weak.as_str(), "+7", "PHASE 2", "Enraged!", "Shuffle"] {
        assert!(texts.contains(&want), "{want} in {texts:?}");
    }
}

#[test]
fn ticking_statuses_stay_quiet_until_they_wear_off() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let who = Combatant::Enemy(0);
    let tick = |status, delta, total| Event::StatusChanged {
        who,
        status,
        delta,
        total,
    };
    a.schedule_combat(
        &[
            tick(Status::Poison, -1, 3),
            tick(Status::Weak, -1, 1),
            tick(Status::Vulnerable, -1, 2),
            tick(Status::Frail, -1, 1),
        ],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(a.floaters.len(), 0, "nothing for a plain tick down");

    a.schedule_combat(
        &[tick(Status::Poison, -1, 0), tick(Status::Weak, -1, 0)],
        &ctx(&an, &[], &[]),
    );
    let texts: Vec<&str> = a.floaters.iter().map(|f| f.text.as_str()).collect();
    let g = |s| icons::status_glyphs(s);
    assert_eq!(
        texts,
        vec![
            format!("{} wore off", g(Status::Poison)),
            format!("{} wore off", g(Status::Weak))
        ]
    );
}

#[test]
fn gaining_and_losing_other_statuses_still_shows() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let ev = |status, delta, total| Event::StatusChanged {
        who: Combatant::Player,
        status,
        delta,
        total,
    };
    a.schedule_combat(
        &[
            ev(Status::Poison, 4, 4),
            ev(Status::Weak, 2, 2),
            // Strength drained below zero is not wearing off.
            ev(Status::Strength, -1, -1),
            ev(Status::Strength, -1, 0),
        ],
        &ctx(&an, &[], &[]),
    );
    let texts: Vec<&str> = a.floaters.iter().map(|f| f.text.as_str()).collect();
    let g = |s| icons::status_glyphs(s);
    assert_eq!(
        texts,
        vec![
            format!("+4 {}", g(Status::Poison)),
            format!("+2 {}", g(Status::Weak)),
            format!("-1 {}", g(Status::Strength)),
            format!("-1 {}", g(Status::Strength)),
        ]
    );
}

#[test]
fn hand_cards_slide_into_place() {
    let mut a = live(AnimSpeed::Normal);
    let mut an = anchors();
    a.tick(16, &an); // seeds positions
    assert_eq!(a.hand_x(2, 45), 45);
    // The first card leaves: the others' targets shift left.
    an.hand = vec![
        (2, Rect::new(30, 24, 14, 15)),
        (3, Rect::new(45, 24, 14, 15)),
    ];
    a.tick(16, &an);
    let x = a.hand_x(2, 30);
    assert!(x > 30 && x < 45, "{x}");
    assert!(a.busy(), "sliding counts as busy");
    for _ in 0..60 {
        a.tick(16, &an);
    }
    assert_eq!(a.hand_x(2, 30), 30);
    assert!(!a.busy());
}

#[test]
fn menu_entries_pulse_when_the_cursor_lands() {
    let mut a = live(AnimSpeed::Normal);
    a.observe_cursor(1, 0);
    assert_eq!(a.pulse(0), 0.0, "no pulse on first sight");
    a.observe_cursor(1, 2);
    assert!(a.pulse(2) > 0.9);
    assert_eq!(a.pulse(0), 0.0);
    a.tick(130, &anchors());
    let mid = a.pulse(2);
    assert!(mid > 0.2 && mid < 0.8, "{mid}");
    a.tick(300, &anchors());
    assert_eq!(a.pulse(2), 0.0);
    // A different screen starts fresh.
    a.observe_cursor(2, 3);
    assert_eq!(a.pulse(3), 0.0);
}

#[test]
fn transitions_reveal_the_new_screen_from_the_top_left() {
    use ratatui::buffer::Cell;
    let area = Rect::new(0, 0, 40, 10);
    let mut old = Buffer::empty(area);
    for y in 0..10 {
        for x in 0..40 {
            old[(x, y)] = Cell::new("O");
        }
    }
    let mut a = live(AnimSpeed::Normal);
    a.begin_transition(old);
    assert!(a.in_transition() && a.busy());
    let fresh = || {
        let mut b = Buffer::empty(area);
        for y in 0..10 {
            for x in 0..40 {
                b[(x, y)] = Cell::new("N");
            }
        }
        b
    };
    let mut b = fresh();
    a.apply_transition(&mut b);
    assert_eq!(
        b[(39, 9)].symbol(),
        "O",
        "far corner still old at the start"
    );
    a.tick(150, &anchors());
    let mut b = fresh();
    a.apply_transition(&mut b);
    assert_eq!(b[(0, 0)].symbol(), "N", "near corner already new");
    assert_eq!(b[(39, 9)].symbol(), "O");
    a.tick(300, &anchors());
    assert!(!a.in_transition());
    let mut b = fresh();
    a.apply_transition(&mut b);
    assert_eq!(b[(39, 9)].symbol(), "N");
}

#[test]
fn dissolving_blanks_a_growing_share_of_the_art() {
    let art = ["██████████", "██████████"];
    let count = |p: f32| -> usize {
        dissolve(&art, p)
            .iter()
            .map(|l| l.chars().filter(|c| *c != ' ').count())
            .sum()
    };
    assert_eq!(count(0.0), 20);
    assert_eq!(count(1.0), 0);
    assert!(count(0.5) < count(0.2) && count(0.5) > 0);
    // Same input, same picture.
    assert_eq!(dissolve(&art, 0.4), dissolve(&art, 0.4));
    // Lengths survive.
    assert!(dissolve(&art, 0.6).iter().all(|l| l.chars().count() == 10));
}

#[test]
fn anchors_resolve_to_sensible_rectangles() {
    let an = anchors();
    let r = an.resolve(Anchor::HandCard(2));
    assert_eq!(r, Rect::new(45, 24, 14, 15));
    // A card arriving on an enemy sits in the middle of its panel.
    let e = an.resolve(Anchor::Enemy(0));
    assert_eq!((e.width, e.height), CARD_SIZE);
    assert!(e.x >= 40 && e.right() <= 70);
    // Piles are small.
    let p = an.resolve(Anchor::DiscardPile);
    assert!(p.width < 10 && p.height <= 3);
    // Unknown things fall back to somewhere on screen.
    assert!(an.resolve(Anchor::HandCard(99)).width > 0);
    assert!(an.resolve(Anchor::Enemy(9)).width > 0);
}

#[test]
fn rect_lerp_hits_both_ends() {
    let a = Rect::new(10, 20, 14, 15);
    let b = Rect::new(50, 2, 8, 3);
    assert_eq!(lerp_rect(a, b, 0.0), a);
    assert_eq!(lerp_rect(a, b, 1.0), b);
    let m = lerp_rect(a, b, 0.5);
    assert_eq!((m.x, m.y), (30, 11));
}

#[test]
fn colors_mix_only_when_they_can() {
    let a = Color::Rgb(0, 0, 0);
    let b = Color::Rgb(200, 100, 50);
    assert_eq!(mix(a, b, 0.5), Color::Rgb(100, 50, 25));
    assert_eq!(mix(Color::Red, Color::Blue, 0.2), Color::Red);
    assert_eq!(mix(Color::Red, Color::Blue, 0.8), Color::Blue);
}

#[test]
fn set_speed_clears_whatever_was_playing() {
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    a.schedule_combat(&[Event::Shuffled], &ctx(&an, &[], &[]));
    assert!(a.busy());
    a.set_speed(AnimSpeed::Off);
    assert!(!a.busy());
    assert_eq!(a.speed(), AnimSpeed::Off);
}

#[test]
fn a_status_shows_when_its_event_plays_not_when_the_turn_is_worked_out() {
    // Miasma poisons as your turn starts, after the enemies have had theirs.
    let mut a = live(AnimSpeed::Normal);
    let an = anchors();
    let who = Combatant::Enemy(0);
    let mut real = Statuses::default();
    real.add(Status::Poison, 3);
    a.schedule_combat(
        &[
            Event::Shuffled,
            Event::Shuffled,
            Event::Shuffled,
            Event::StatusChanged {
                who,
                status: Status::Poison,
                delta: 3,
                total: 3,
            },
        ],
        &ctx(&an, &[], &[]),
    );
    assert_eq!(a.statuses(who, &real).get(Status::Poison), 0, "not yet");
    a.tick(2000, &an);
    assert_eq!(
        a.statuses(who, &real).get(Status::Poison),
        3,
        "once it plays"
    );
    // With animations off it is just what it is.
    let off = Anim::default();
    assert_eq!(off.statuses(who, &real).get(Status::Poison), 3);
}

// ---- enemy sprite animations
//
// The tests do not depend on which real enemies have animations: every enemy is given a
// sprite with only an idle frame (`plain_sprites`, which `live` and `anchors` call), and the
// ones that need animations put `ANIMATED` in place of an enemy's (`use_sprite`).

/// A Rot Hound (which has animations) beside a Mire Leech (which has only an idle frame).
fn pilots() -> Anchors {
    let mut an = anchors();
    use_sprite(EnemyKind::RotHound, &ANIMATED);
    an.enemies[0].kind = EnemyKind::RotHound;
    an.enemies[1].kind = EnemyKind::MireLeech;
    an
}

fn frame_of(a: &Anim, enemy: usize) -> &'static str {
    a.enemy_pose(enemy, EnemyKind::RotHound).frame
}

fn act(enemy: usize, mv: EnemyMove) -> Event {
    Event::EnemyActed { enemy, mv }
}

#[test]
fn a_sprites_attack_steps_replace_the_lunge() {
    use gloam_core::enemy::rot_hound;
    let an = pilots();
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(&[act(0, rot_hound::LUNGE)], &ctx(&an, &[], &[]));
    assert!(
        !a.effects
            .iter()
            .any(|e| e.fx == Fx::Lunge || e.fx == Fx::Windup),
        "its own frames do the gathering and the striking"
    );
    a.tick(10, &an);
    assert_eq!(frame_of(&a, 0), "crouch");
    a.tick(300, &an);
    let pose = a.enemy_pose(0, EnemyKind::RotHound);
    assert_eq!(pose.frame, "lunge");
    assert!(pose.dx < 0, "toward you");
    a.tick(2000, &an);
    assert!(!a.busy());
    assert_ne!(frame_of(&a, 0), "lunge");
}

#[test]
fn a_sprite_with_only_idle_keeps_the_old_effects() {
    use gloam_core::enemy::mire_leech;
    let an = pilots();
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(&[act(1, mire_leech::BITE)], &ctx(&an, &[], &[]));
    assert!(a.effects.iter().any(|e| e.fx == Fx::Windup));
    assert!(a.effects.iter().any(|e| e.fx == Fx::Lunge));
    assert!(a.plays.is_empty());
    assert_eq!(a.enemy_pose(1, EnemyKind::MireLeech), EnemyPose::IDLE);
}

#[test]
fn a_move_that_is_not_a_strike_plays_its_kinds_animation_not_the_pulse() {
    use gloam_core::enemy::rot_hound;
    let an = pilots();
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(&[act(0, rot_hound::HOWL)], &ctx(&an, &[], &[]));
    assert!(!a.effects.iter().any(|e| e.fx == Fx::Pulse));
    a.tick(20, &an);
    assert_eq!(frame_of(&a, 0), "howl");
}

#[test]
fn a_hit_plays_the_sprites_flinch_not_the_recoil() {
    let an = pilots();
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(
        &[Event::Damage {
            target: Combatant::Enemy(0),
            amount: 4,
            blocked: 0,
            hp_loss: 4,
            hp_left: 10,
        }],
        &ctx(&an, &[], &[]),
    );
    assert!(!a.effects.iter().any(|e| e.fx == Fx::Recoil));
    a.tick(20, &an);
    assert_eq!(frame_of(&a, 0), "flinch");
}

#[test]
fn with_animations_off_a_sprite_shows_only_its_idle_frame() {
    use gloam_core::enemy::rot_hound;
    let an = pilots();
    let mut a = live(AnimSpeed::Off);
    a.schedule_combat(&[act(0, rot_hound::LUNGE)], &ctx(&an, &[], &[]));
    a.tick(5000, &an);
    assert_eq!(a.enemy_pose(0, EnemyKind::RotHound), EnemyPose::IDLE);
    assert!(a.plays.is_empty());
}

#[test]
fn fast_plays_a_sprites_animation_in_less_time() {
    use gloam_core::enemy::rot_hound;
    let an = pilots();
    let total = |speed| {
        let mut a = live(speed);
        a.schedule_combat(&[act(0, rot_hound::LUNGE)], &ctx(&an, &[], &[]));
        a.plays.iter().map(|p| p.end() - p.start).sum::<u64>()
    };
    assert!(total(AnimSpeed::Fast) < total(AnimSpeed::Normal));
}

#[test]
fn a_sprites_death_replaces_the_crumble() {
    let an = pilots();
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(&[Event::EnemyDied { enemy: 0 }], &ctx(&an, &[], &[]));
    match a.slot(0) {
        SlotView::Death { kind, pose } => {
            assert_eq!(kind, EnemyKind::RotHound);
            assert_eq!(pose.frame, "flinch");
        }
        other => panic!("{other:?}"),
    }
    a.tick(400, &an);
    match a.slot(0) {
        SlotView::Death { pose, .. } => assert_ne!(pose.frame, "flinch"),
        other => panic!("{other:?}"),
    }
    a.tick(3000, &an);
    assert_eq!(a.slot(0), SlotView::Normal);
    // One with no `death` animation still crumbles.
    a.schedule_combat(&[Event::EnemyDied { enemy: 1 }], &ctx(&an, &[], &[]));
    assert!(matches!(a.slot(1), SlotView::Ghost { .. }));
}

#[test]
fn each_enemy_animates_on_its_own() {
    use gloam_core::enemy::rot_hound;
    let mut an = pilots();
    an.enemies[1].kind = EnemyKind::RotHound;
    let mut a = live(AnimSpeed::Normal);
    a.schedule_combat(&[act(0, rot_hound::LUNGE)], &ctx(&an, &[], &[]));
    a.tick(10, &an);
    assert_eq!(frame_of(&a, 0), "crouch");
    assert!(
        matches!(frame_of(&a, 1), "idle" | "breathe"),
        "the other one just breathes"
    );
}

// ---- hit markers

const fn hstep(frame: &'static str, ms: u32, hit: bool) -> Step {
    Step {
        frame,
        ms,
        dx: 0,
        dy: 0,
        hit,
    }
}

/// A sprite whose `attack` animation has the given steps.
macro_rules! striker {
    ($name:expr, $steps:expr $(,)?) => {
        Sprite {
            name: $name,
            width: 1,
            height: 1,
            palette: &[],
            frames: &[frame("idle"), frame("lunge")],
            animations: &[Animation {
                name: "attack",
                looped: false,
                steps: $steps,
            }],
        }
    };
}

/// An attack with three marked hits, 50 and 60 ms apart.
static THREE_MARKS: Sprite = striker!(
    "three",
    &[
        hstep("lunge", 50, true),
        hstep("lunge", 60, true),
        hstep("lunge", 70, true),
        hstep("idle", 40, false),
    ],
);
/// Two marked hits.
static TWO_MARKS: Sprite = striker!(
    "two",
    &[
        hstep("lunge", 50, true),
        hstep("lunge", 60, true),
        hstep("idle", 40, false),
    ],
);
/// Three marks where two hits are dealt, and one where one is.
static ONE_MARK: Sprite = striker!("one", &[hstep("lunge", 90, true), hstep("idle", 40, false)]);
/// An attack that marks nothing.
static NO_MARKS: Sprite = striker!(
    "none",
    &[hstep("lunge", 90, false), hstep("idle", 40, false)],
);

fn player_hit(hp_left: i32) -> Event {
    Event::Damage {
        target: Combatant::Player,
        amount: 5,
        blocked: 0,
        hp_loss: 5,
        hp_left,
    }
}

/// A Mire Leech with `sprite`, biting `hits` times: the events of it and when each of your
/// hits begins (the start of the shake) and the start of its attack animation.
fn bites(sprite: &'static Sprite, hits: i32, speed: AnimSpeed) -> (Anim, Vec<Ms>, Option<Ms>) {
    use gloam_core::enemy::mire_leech;
    let an = anchors();
    use_sprite(EnemyKind::MireLeech, sprite);
    let mut a = live(speed);
    let mut events = vec![act(0, mire_leech::BITE)];
    events.extend((1..=hits).map(|i| player_hit(70 - 5 * i)));
    a.schedule_combat(&events, &ctx(&an, &[], &[]));
    let starts = a
        .effects
        .iter()
        .filter(|e| e.who == Combatant::Player && e.fx == Fx::Pose(Pose::Hit))
        .map(|e| e.start)
        .collect();
    let base = a.plays.first().map(|p| p.start);
    (a, starts, base)
}

#[test]
fn each_hit_of_a_move_lands_at_its_own_marker() {
    let (_, starts, base) = bites(&THREE_MARKS, 3, AnimSpeed::Normal);
    let base = base.unwrap();
    assert_eq!(starts, [base, base + 50, base + 110]);
}

#[test]
fn hits_past_the_last_marker_follow_it_in_the_old_spacing() {
    let (_, starts, base) = bites(&TWO_MARKS, 3, AnimSpeed::Normal);
    let base = base.unwrap();
    assert_eq!(starts, [base, base + 50, base + 50 + 130]);
    let (_, starts, base) = bites(&ONE_MARK, 3, AnimSpeed::Normal);
    let base = base.unwrap();
    assert_eq!(starts, [base, base + 130, base + 260]);
}

#[test]
fn markers_past_the_last_hit_are_ignored() {
    let (a, starts, base) = bites(&THREE_MARKS, 2, AnimSpeed::Normal);
    let base = base.unwrap();
    assert_eq!(starts, [base, base + 50]);
    // And the next thing waits no longer than it would for the second hit.
    assert!(a.busy());
}

#[test]
fn without_markers_the_hits_land_where_they_always_did() {
    let (a, starts, base) = bites(&NO_MARKS, 3, AnimSpeed::Normal);
    let base = base.unwrap();
    // The first lands `HIT_AFTER_LUNGE_MS` (120 ms) into the attack, the rest 130 ms apart.
    assert_eq!(
        starts,
        [base + 120, base + 120 + 130, base + 120 + 260],
        "{:?}",
        a.plays
    );
    // As with a sprite that has no animation at all.
    let (_, plain, _) = bites(&PLAIN, 3, AnimSpeed::Normal);
    assert_eq!(plain[1] - plain[0], 130);
    assert_eq!(plain[2] - plain[1], 130);
}

#[test]
fn with_animations_off_there_is_nothing_to_time() {
    let (a, starts, base) = bites(&THREE_MARKS, 3, AnimSpeed::Off);
    assert!(starts.is_empty() && base.is_none());
    assert!(a.effects.is_empty() && a.plays.is_empty());
    assert_eq!(a.hp(Combatant::Player, 55), 55, "just the real number");
}

#[test]
fn fast_moves_the_markers_closer() {
    let (_, normal, _) = bites(&THREE_MARKS, 3, AnimSpeed::Normal);
    let (_, fast, _) = bites(&THREE_MARKS, 3, AnimSpeed::Fast);
    assert!(fast[1] - fast[0] < normal[1] - normal[0]);
    assert!(fast[2] - fast[1] < normal[2] - normal[1]);
    assert!(fast[0] < normal[0]);
}

#[test]
fn marked_hits_change_when_the_hp_drops_but_not_where_it_ends() {
    let an = anchors();
    use_sprite(EnemyKind::MireLeech, &THREE_MARKS);
    let mut a = live(AnimSpeed::Normal);
    let mut events = vec![act(0, gloam_core::enemy::mire_leech::BITE)];
    events.extend([65, 60, 55].map(player_hit));
    a.schedule_combat(&events, &ctx(&an, &[], &[]));
    // Three hits: three steps down in the HP, in order.
    assert_eq!(a.hp(Combatant::Player, 55), 70, "nothing has landed yet");
    let mut seen = vec![70];
    for _ in 0..200 {
        a.tick(10, &an);
        let hp = a.hp(Combatant::Player, 55);
        if seen.last() != Some(&hp) {
            seen.push(hp);
        }
    }
    assert!(seen.windows(2).all(|w| w[1] < w[0]), "only down: {seen:?}");
    assert_eq!(*seen.last().unwrap(), 55, "what the rules say");
    assert!(!a.busy());
}

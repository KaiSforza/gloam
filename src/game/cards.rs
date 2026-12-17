#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    Attack,
    Skill,
    Power,
}

#[derive(Clone, Debug)]
pub enum Effect {
    Damage(i32),
    DamageAll(i32),
    DamageEqualsBlock,
    Block(i32),
    Draw(i32),
    Energy(i32),
    LoseHp(i32),
    Strength(i32),
    Vulnerable(i32),
    Weak(i32),
    Poison(i32),
}

pub trait Card: Send + Sync {
    fn name(&self) -> &'static str;
    fn cost(&self) -> u8;
    fn kind(&self) -> CardKind;
    fn upgraded(&self) -> bool;
    fn upgrade(&mut self) {}
    fn effects(&self) -> Vec<Effect>;
    fn requires_target(&self) -> bool {
        self.effects().iter().any(|e| {
            matches!(
                e,
                Effect::Damage(_) | Effect::DamageEqualsBlock | Effect::Vulnerable(_) | Effect::Weak(_) | Effect::Poison(_)
            )
        })
    }
    fn description(&self) -> String {
        self.effects()
            .iter()
            .map(|e| match e {
                Effect::Damage(n) => format!("Deal {} damage.", n),
                Effect::DamageAll(n) => format!("Deal {} damage to ALL enemies.", n),
                Effect::DamageEqualsBlock => "Deal damage equal to Block.".into(),
                Effect::Block(n) => format!("Gain {} Block.", n),
                Effect::Draw(n) => format!("Draw {} card(s).", n),
                Effect::Energy(n) => format!("Gain {} Energy.", n),
                Effect::LoseHp(n) => format!("Lose {} HP.", n),
                Effect::Strength(n) => format!("Gain {} Strength.", n),
                Effect::Vulnerable(n) => format!("Apply {} Vulnerable.", n),
                Effect::Weak(n) => format!("Apply {} Weak.", n),
                Effect::Poison(n) => format!("Apply {} Poison.", n),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
    fn clone_box(&self) -> Box<dyn Card>;
}

impl Clone for Box<dyn Card> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

macro_rules! card {
    ($name:ident, $label:literal, $cost:expr, $kind:expr, $effects:expr) => {
        #[derive(Clone, Debug, Default)]
        pub struct $name {
            pub upgraded: bool,
        }
        impl Card for $name {
            fn name(&self) -> &'static str {
                $label
            }
            fn cost(&self) -> u8 {
                $cost(self.upgraded)
            }
            fn kind(&self) -> CardKind {
                $kind
            }
            fn upgraded(&self) -> bool {
                self.upgraded
            }
            fn upgrade(&mut self) {
                self.upgraded = true;
            }
            fn effects(&self) -> Vec<Effect> {
                $effects(self.upgraded)
            }
            fn clone_box(&self) -> Box<dyn Card> {
                Box::new(self.clone())
            }
        }
    };
}

card!(Strike, "Strike", |_u| 1, CardKind::Attack, |upgraded| {
    if upgraded { vec![Effect::Damage(9)] } else { vec![Effect::Damage(6)] }
});
card!(Defend, "Defend", |_u| 1, CardKind::Skill, |upgraded| {
    if upgraded { vec![Effect::Block(8)] } else { vec![Effect::Block(5)] }
});
card!(Bash, "Bash", |_u| 2, CardKind::Attack, |upgraded| {
    if upgraded {
        vec![Effect::Damage(10), Effect::Vulnerable(3)]
    } else {
        vec![Effect::Damage(8), Effect::Vulnerable(2)]
    }
});
card!(Anger, "Anger", |_u| 0, CardKind::Attack, |upgraded| {
    if upgraded { vec![Effect::Damage(9)] } else { vec![Effect::Damage(6)] }
});
card!(Armaments, "Armaments", |_u| 1, CardKind::Skill, |upgraded| {
    if upgraded { vec![Effect::Block(8)] } else { vec![Effect::Block(5)] }
});
card!(Bloodletting, "Bloodletting", |_u| 0, CardKind::Skill, |_upgraded| {
    vec![Effect::LoseHp(3), Effect::Energy(2)]
});
card!(BodySlam, "Body Slam", |upgraded| if upgraded { 0 } else { 1 }, CardKind::Attack, |_upgraded| {
    vec![Effect::DamageEqualsBlock]
});
card!(Cleave, "Cleave", |_u| 1, CardKind::Attack, |upgraded| {
    if upgraded { vec![Effect::DamageAll(11)] } else { vec![Effect::DamageAll(8)] }
});
card!(Clothesline, "Clothesline", |_u| 2, CardKind::Attack, |upgraded| {
    if upgraded {
        vec![Effect::Damage(10), Effect::Weak(2)]
    } else {
        vec![Effect::Damage(7), Effect::Weak(2)]
    }
});
card!(Flex, "Flex", |_u| 0, CardKind::Skill, |upgraded| {
    if upgraded { vec![Effect::Strength(4)] } else { vec![Effect::Strength(2)] }
});
card!(IronWave, "Iron Wave", |_u| 1, CardKind::Attack, |upgraded| {
    if upgraded {
        vec![Effect::Damage(8), Effect::Block(8)]
    } else {
        vec![Effect::Damage(5), Effect::Block(5)]
    }
});
card!(PommelStrike, "Pommel Strike", |_u| 1, CardKind::Attack, |upgraded| {
    if upgraded {
        vec![Effect::Damage(12), Effect::Draw(1)]
    } else {
        vec![Effect::Damage(9), Effect::Draw(1)]
    }
});
card!(ShrugItOff, "Shrug It Off", |_u| 1, CardKind::Skill, |upgraded| {
    if upgraded {
        vec![Effect::Block(11), Effect::Draw(1)]
    } else {
        vec![Effect::Block(8), Effect::Draw(1)]
    }
});
card!(Thunderclap, "Thunderclap", |_u| 1, CardKind::Attack, |upgraded| {
    if upgraded {
        vec![Effect::DamageAll(7), Effect::Vulnerable(1)]
    } else {
        vec![Effect::DamageAll(4), Effect::Vulnerable(1)]
    }
});
card!(TwinStrike, "Twin Strike", |_u| 1, CardKind::Attack, |upgraded| {
    if upgraded {
        vec![Effect::Damage(8), Effect::Damage(8)]
    } else {
        vec![Effect::Damage(5), Effect::Damage(5)]
    }
});
card!(Uppercut, "Uppercut", |_u| 2, CardKind::Attack, |upgraded| {
    if upgraded {
        vec![Effect::Damage(16), Effect::Weak(2), Effect::Vulnerable(2)]
    } else {
        vec![Effect::Damage(13), Effect::Weak(1), Effect::Vulnerable(1)]
    }
});

pub fn starter_deck() -> Vec<Box<dyn Card>> {
    (0..5)
        .map(|_| Box::new(Strike { upgraded: false }) as Box<dyn Card>)
        .chain((0..4).map(|_| Box::new(Defend { upgraded: false }) as Box<dyn Card>))
        .chain(std::iter::once(Box::new(Bash {
            upgraded: false,
        }) as Box<dyn Card>))
        .collect()
}

pub fn reward_choices(rng: &mut rand::rngs::StdRng) -> Vec<Box<dyn Card>> {
    use rand::Rng;
    let pool: Vec<Box<dyn Card>> = vec![
        Box::new(Strike { upgraded: false }),
        Box::new(Defend { upgraded: false }),
        Box::new(Bash { upgraded: false }),
        Box::new(Anger { upgraded: false }),
        Box::new(Armaments { upgraded: false }),
        Box::new(Bloodletting { upgraded: false }),
        Box::new(BodySlam { upgraded: false }),
        Box::new(Cleave { upgraded: false }),
        Box::new(Clothesline { upgraded: false }),
        Box::new(Flex { upgraded: false }),
        Box::new(IronWave { upgraded: false }),
        Box::new(PommelStrike { upgraded: false }),
        Box::new(ShrugItOff { upgraded: false }),
        Box::new(Thunderclap { upgraded: false }),
        Box::new(TwinStrike { upgraded: false }),
        Box::new(Uppercut { upgraded: false }),
    ];
    let mut chosen = Vec::new();
    let mut indices: Vec<usize> = (0..pool.len()).collect();
    for _ in 0..3 {
        if indices.is_empty() {
            break;
        }
        let pick = rng.gen_range(0..indices.len());
        let idx = indices.remove(pick);
        chosen.push(pool[idx].clone());
    }
    chosen
}

pub fn debug_deck() -> Vec<Box<dyn Card>> {
    vec![
        Box::new(Strike { upgraded: false }),
        Box::new(Defend { upgraded: false }),
        Box::new(Bash { upgraded: false }),
        Box::new(Anger { upgraded: false }),
        Box::new(Armaments { upgraded: false }),
        Box::new(Bloodletting { upgraded: false }),
        Box::new(BodySlam { upgraded: false }),
        Box::new(Cleave { upgraded: false }),
        Box::new(Clothesline { upgraded: false }),
        Box::new(Flex { upgraded: false }),
        Box::new(IronWave { upgraded: false }),
        Box::new(PommelStrike { upgraded: false }),
        Box::new(ShrugItOff { upgraded: false }),
        Box::new(Thunderclap { upgraded: false }),
        Box::new(TwinStrike { upgraded: false }),
        Box::new(Uppercut { upgraded: false }),
    ]
}
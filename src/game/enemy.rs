use crate::game::powers::Powers;

#[derive(Clone, Debug)]
pub struct Enemy {
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub block: i32,
    pub powers: Powers,
    pub intent: Intent,
    pub move_index: usize,
    pub moves: Vec<EnemyMove>,
}

#[derive(Clone, Debug)]
pub enum Intent {
    Attack(i32),
    Defend(i32),
    Buff(String),
    Debuff(String),
    Unknown,
}

#[derive(Clone, Debug)]
pub struct EnemyMove {
    pub name: String,
    pub intent: Intent,
    pub action: MoveAction,
}

#[derive(Clone, Debug)]
pub enum MoveAction {
    Attack(i32),
    AttackTimes(i32, i32),
    GainBlock(i32),
    GainStrength(i32),
    ApplyWeak(i32),
    ApplyVulnerable(i32),
}

impl Enemy {
    pub fn new(name: &str, hp: i32, moves: Vec<EnemyMove>) -> Self {
        let intent = moves
            .first()
            .map(|m| m.intent.clone())
            .unwrap_or(Intent::Unknown);
        Self {
            name: name.into(),
            hp,
            max_hp: hp,
            block: 0,
            powers: Powers::default(),
            intent,
            move_index: 0,
            moves,
        }
    }

    pub fn take_damage(&mut self, amount: i32) -> i32 {
        let mut dmg = amount;
        dmg = (dmg - self.block).max(0);
        self.block = (self.block - amount).max(0);
        let applied = dmg.min(self.hp).max(0);
        self.hp -= applied;
        applied
    }

    pub fn is_dead(&self) -> bool {
        self.hp <= 0
    }
}

pub fn cultist() -> Enemy {
    Enemy::new(
        "Cultist",
        48,
        vec![
            EnemyMove {
                name: "Dark Strike".into(),
                intent: Intent::Attack(6),
                action: MoveAction::Attack(6),
            },
            EnemyMove {
                name: "Incantation".into(),
                intent: Intent::Buff("Ritual".into()),
                action: MoveAction::GainStrength(3),
            },
        ],
    )
}

pub fn jaw_worm() -> Enemy {
    Enemy::new(
        "Jaw Worm",
        40,
        vec![
            EnemyMove {
                name: "Chomp".into(),
                intent: Intent::Attack(11),
                action: MoveAction::Attack(11),
            },
            EnemyMove {
                name: "Bellow".into(),
                intent: Intent::Buff("Block+Str".into()),
                action: MoveAction::GainBlock(5),
            },
        ],
    )
}

pub fn louse_red() -> Enemy {
    Enemy::new(
        "Red Louse",
        25,
        vec![EnemyMove {
            name: "Bite".into(),
            intent: Intent::Attack(6),
            action: MoveAction::Attack(6),
        }],
    )
}

pub fn slime_small() -> Enemy {
    Enemy::new(
        "Acid Slime (S)",
        28,
        vec![EnemyMove {
            name: "Corrosive Spit".into(),
            intent: Intent::Attack(7),
            action: MoveAction::Attack(7),
        }],
    )
}

pub fn basic_encounter() -> Vec<Enemy> {
    vec![cultist(), jaw_worm()]
}

pub fn single_enemy() -> Vec<Enemy> {
    vec![cultist()]
}

pub fn random_encounter(node: crate::game::map::NodeType, rng: &mut impl rand::Rng) -> Vec<Enemy> {
    match node {
        crate::game::map::NodeType::Elite => {
            if rng.r#gen::<f64>() < 0.5 {
                vec![cultist(), jaw_worm()]
            } else {
                vec![cultist(), louse_red(), louse_red()]
            }
        }
        crate::game::map::NodeType::Boss => {
            vec![cultist(), jaw_worm(), cultist()]
        }
        _ => match rng.gen_range(0..4) {
            0 => vec![cultist()],
            1 => vec![jaw_worm()],
            2 => vec![louse_red(), louse_red()],
            _ => vec![slime_small()],
        },
    }
}
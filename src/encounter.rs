use rand::seq::IndexedRandom;
use crate::attack::{Attack, AttackTarget};
use crate::combatant::Combatant;
use crate::element::Element;

pub const BOSS_INTERVAL: usize = 5;
pub const FINAL_BOSS_NAME: &str = "Astral Tyrant";

#[derive(Clone)]
pub struct EncounterOption {
    pub enemies: Vec<Combatant>
}

impl EncounterOption {
    pub fn unique_elements(&self) -> Vec<Element> {
        let mut elements = Vec::new();
        for enemy in &self.enemies {
            if !elements.contains(&enemy.element) {
                elements.push(enemy.element);
            }
        }
        elements
    }

    pub fn boss_name(&self) -> Option<&'static str> {
        self.enemies.iter().find(|e| e.is_boss).map(|e| e.name)
    }
}

pub struct EnemyTemplate {
    pub tier: usize,
    pub combatant: Combatant,
}

struct BattleRules{
    min_enemies: usize,
    max_enemies: usize,
    min_tier: usize,
    max_tier: usize,
    max_high_tier: usize,
}

pub fn enemy_roster() -> Vec<EnemyTemplate> {
    vec![
        EnemyTemplate {
            tier: 1,
            combatant: Combatant {
                name: "Frost Slime",
                hp: 45,
                max_hp: 45,
                mana: 0,
                max_mana: 20,
                mana_regen: 2,
                element: Element::Ice,
                attacks: vec![Attack {
                    name: "Chill Bump",
                    element: Element::Ice,
                    target: AttackTarget::Single,
                    base_damage: 6,
                    mp_cost: 0,
                    mp_gain: 0,
                }],
                flat_damage_bonus: 0,
                element_bonuses: [0.0; Element::COUNT],
                is_boss: false,
                potions: 0,
                max_potions: 0,
            },
        },
        EnemyTemplate {
            tier: 1,
            combatant: Combatant {
                name: "Ember Imp",
                hp: 40,
                max_hp: 40,
                mana: 0,
                max_mana: 20,
                mana_regen: 2,
                element: Element::Fire,
                attacks: vec![Attack {
                    name: "Spark Scratch",
                    element: Element::Fire,
                    target: AttackTarget::Single,
                    base_damage: 8,
                    mp_cost: 0,
                    mp_gain: 0,
                }],
                flat_damage_bonus: 0,
                element_bonuses: [0.0; Element::COUNT],
                is_boss: false,
                potions: 0,
                max_potions: 0,
            },
        },
        EnemyTemplate {
            tier: 1,
            combatant: Combatant {
                name: "Volt Wisp",
                hp: 35,
                max_hp: 35,
                mana: 0,
                max_mana: 20,
                mana_regen: 2,
                element: Element::Lightning,
                attacks: vec![Attack {
                    name: "Static Zap",
                    element: Element::Lightning,
                    target: AttackTarget::Single,
                    base_damage: 7,
                    mp_cost: 0,
                    mp_gain: 0,
                }],
                flat_damage_bonus: 0,
                element_bonuses: [0.0; Element::COUNT],
                is_boss: false,
                potions: 0,
                max_potions: 0,
            },
        },
        EnemyTemplate{
            tier: 2,
            combatant: Combatant {
                name: "Ice Golem",
                hp: 80,
                max_hp: 80,
                mana: 0,
                max_mana: 20,
                mana_regen: 2,
                element: Element::Ice,
                attacks: vec![
                    Attack {
                        name: "Slam",
                        element: Element::Ice,
                        target: AttackTarget::Single,
                        base_damage: 10,
                        mp_cost: 0,
                        mp_gain: 0,
                    }],
                flat_damage_bonus: 0,
                element_bonuses: [0.0; Element::COUNT],
                is_boss: false,
                potions: 0,
                max_potions: 0,
        }},
        EnemyTemplate{
            tier: 2,
            combatant: Combatant {
            name: "Fire Golem",
            hp: 80,
            max_hp: 80,
            mana: 0,
            max_mana: 20,
            mana_regen: 2,
            element: Element::Fire,
            attacks: vec![
                Attack {
                    name: "Slam",
                    element: Element::Fire,
                    target: AttackTarget::Single,
                    base_damage: 10,
                    mp_cost: 0,
                    mp_gain: 0,
                }],
            flat_damage_bonus: 0,
            element_bonuses: [0.0; Element::COUNT],
            is_boss: false,
            potions: 0,
            max_potions: 0,
            }
        },
        EnemyTemplate{
            tier: 2,
            combatant: Combatant {
            name: "Water Golem",
            hp: 80,
            max_hp: 80,
            mana: 0,
            max_mana: 20,
            mana_regen: 2,
            element: Element::Water,
            attacks: vec![
                Attack {
                    name: "Slam",
                    element: Element::Water,
                    target: AttackTarget::Single,
                    base_damage: 10,
                    mp_cost: 0,
                    mp_gain: 0,
                }],
            flat_damage_bonus: 0,
            element_bonuses: [0.0; Element::COUNT],
            is_boss: false,
            potions: 0,
            max_potions: 0,
            }
        },
        EnemyTemplate{
            tier: 2,
            combatant: Combatant {
                name: "Electric Golem",
                hp: 80,
                max_hp: 80,
                mana: 0,
                max_mana: 20,
                mana_regen: 2,
                element: Element::Lightning,
                attacks: vec![
                    Attack {
                        name: "Slam",
                        element: Element::Lightning,
                        target: AttackTarget::Single,
                        base_damage: 10,
                        mp_cost: 0,
                        mp_gain: 0,
                    }],
                flat_damage_bonus: 0,
                element_bonuses: [0.0; Element::COUNT],
                is_boss: false,
                potions: 0,
                max_potions: 0,
            }
        },
        EnemyTemplate {
            tier: 3,
            combatant: Combatant {
                name: "Storm Titan",
                hp: 130,
                max_hp: 130,
                mana: 0,
                max_mana: 20,
                mana_regen: 2,
                element: Element::Lightning,
                attacks: vec![Attack {
                    name: "Thunder Cleave",
                    element: Element::Lightning,
                    target: AttackTarget::Single,
                    base_damage: 16,
                    mp_cost: 0,
                    mp_gain: 0,
                }],
                flat_damage_bonus: 0,
                element_bonuses: [0.0; Element::COUNT],
                is_boss: false,
                potions: 0,
                max_potions: 0,
            },
        },
        EnemyTemplate {
            tier: 3,
            combatant: Combatant {
                name: "Abyssal Hydra",
                hp: 140,
                max_hp: 140,
                mana: 0,
                max_mana: 20,
                mana_regen: 2,
                element: Element::Water,
                attacks: vec![Attack {
                    name: "Maelstrom",
                    element: Element::Water,
                    target: AttackTarget::Single,
                    base_damage: 15,
                    mp_cost: 0,
                    mp_gain: 0,
                }],
                flat_damage_bonus: 0,
                element_bonuses: [0.0; Element::COUNT],
                is_boss: false,
                potions: 0,
                max_potions: 0,
            },
        },
    ]
}

fn boss_roster() -> Vec<Combatant> {
    vec![
        Combatant::boss(
            "Ignis Warden",
            220,
            30,
            10,
            Element::Fire,
            vec![
                Attack {
                    name: "Cinder Slam",
                    element: Element::Fire,
                    target: AttackTarget::Single,
                    base_damage: 12,
                    mp_cost: 0,
                    mp_gain: 0,
                },
                Attack {
                    name: "Cataclysm Flare",
                    element: Element::Fire,
                    target: AttackTarget::Single,
                    base_damage: 34,
                    mp_cost: 30,
                    mp_gain: 0,
                },
            ],
        ),
        Combatant::boss(
            "Glacier Sovereign",
            240,
            40,
            10,
            Element::Ice,
            vec![
                Attack {
                    name: "Permafrost Claw",
                    element: Element::Ice,
                    target: AttackTarget::Single,
                    base_damage: 11,
                    mp_cost: 0,
                    mp_gain: 0,
                },
                Attack {
                    name: "Absolute Zero",
                    element: Element::Ice,
                    target: AttackTarget::Single,
                    base_damage: 38,
                    mp_cost: 40,
                    mp_gain: 0,
                },
            ],
        ),
        Combatant::boss(
            "Storm Colossus",
            200,
            20,
            10,
            Element::Lightning,
            vec![
                Attack {
                    name: "Arc Strike",
                    element: Element::Lightning,
                    target: AttackTarget::Single,
                    base_damage: 13,
                    mp_cost: 0,
                    mp_gain: 0,
                },
                Attack {
                    name: "Thunder Verdict",
                    element: Element::Lightning,
                    target: AttackTarget::Single,
                    base_damage: 28,
                    mp_cost: 20,
                    mp_gain: 0,
                },
            ],
        ),
        Combatant::boss(
            "Abyssal Leviathan",
            230,
            30,
            10,
            Element::Water,
            vec![
                Attack {
                    name: "Crushing Tide",
                    element: Element::Water,
                    target: AttackTarget::Single,
                    base_damage: 12,
                    mp_cost: 0,
                    mp_gain: 0,
                },
                Attack {
                    name: "Maelstrom",
                    element: Element::Water,
                    target: AttackTarget::Single,
                    base_damage: 35,
                    mp_cost: 30,
                    mp_gain: 0,
                },
            ],
        ),
    ]
}

fn rules_for_battle(battle_number: usize) -> BattleRules {
    match battle_number {
        1 => BattleRules { min_enemies: 1, max_enemies: 2, min_tier: 1, max_tier: 1, max_high_tier: 2 },
        2 => BattleRules { min_enemies: 2, max_enemies: 3, min_tier: 1, max_tier: 1, max_high_tier: 3 },
        3 => BattleRules { min_enemies: 2, max_enemies: 3, min_tier: 1, max_tier: 2, max_high_tier: 1 },
        4 => BattleRules { min_enemies: 2, max_enemies: 3, min_tier: 1, max_tier: 2, max_high_tier: 2 },
        5 => BattleRules { min_enemies: 1, max_enemies: 2, min_tier: 2, max_tier: 2, max_high_tier: 2 },
        6 => BattleRules { min_enemies: 2, max_enemies: 3, min_tier: 2, max_tier: 2, max_high_tier: 3 },
        7 => BattleRules { min_enemies: 2, max_enemies: 3, min_tier: 2, max_tier: 3, max_high_tier: 1 },
        8 => BattleRules { min_enemies: 2, max_enemies: 3, min_tier: 2, max_tier: 3, max_high_tier: 2 },
        9 => BattleRules { min_enemies: 1, max_enemies: 2, min_tier: 3, max_tier: 3, max_high_tier: 2 },
        _ => BattleRules { min_enemies: 2, max_enemies: 3, min_tier: 3, max_tier: 3, max_high_tier: 3 },
    }
}

pub fn generate_encounter(battle_number: usize, defeated_bosses: &[&'static str], endless_mode: bool) -> Vec<Combatant> {
    if is_boss_battle(battle_number) {
        return generate_boss_encounter(battle_number, defeated_bosses, endless_mode);
    }
    let roster = enemy_roster();
    pick_enemies(&roster, battle_number)
}

fn pick_enemies(roster: &[EnemyTemplate], battle_number: usize) -> Vec<Combatant> {
    if roster.is_empty() {
        return Vec::new();
    }

    let rules = rules_for_battle(battle_number);
    let mut pool: Vec<&EnemyTemplate> = roster
        .iter()
        .filter(|e| e.tier >= rules.min_tier && e.tier <= rules.max_tier)
        .collect();

    if pool.is_empty() {
        let max_available = roster.iter().map(|e| e.tier).max().unwrap_or(1);
        pool = roster.iter().filter(|e| e.tier == max_available).collect();
    }

    let low_pool: Vec<&EnemyTemplate> = pool
        .iter()
        .copied()
        .filter(|e| e.tier < rules.max_tier)
        .collect();

    let max_count = if low_pool.is_empty() {
        rules.max_enemies.min(rules.max_high_tier)
    } else {
        rules.max_enemies
    }.max(1);
    let min_count = rules.min_enemies.min(max_count);

    let mut rng = rand::rng();
    let count = rand::random_range(min_count..=max_count);
    let mut enemies = Vec::with_capacity(count);
    let mut high_tier_count = 0;

    for _ in 0..count {
        let active_pool = if high_tier_count >= rules.max_high_tier && !low_pool.is_empty() {
            &low_pool
        } else {
            &pool
        };

        if let Some(template) = active_pool.choose(&mut rng) {
            if template.tier == rules.max_tier {
                high_tier_count += 1;
            }
            enemies.push(template.combatant.clone());
        }
    }
    enemies
}

pub fn generate_encounter_options(battle_number: usize, defeated_bosses: &[&'static str], endless_mode: bool) -> Vec<EncounterOption> {
    if is_boss_battle(battle_number) {
        return vec![EncounterOption { enemies: generate_boss_encounter(battle_number, defeated_bosses, endless_mode) } ];
    }

    let roster = enemy_roster();
    if roster.is_empty() {
        return Vec::new();
    }

    let option_count = rand::random_range(1..=3);
    let mut options = Vec::with_capacity(option_count);
    for _ in 0..option_count {
        let enemies = pick_enemies(&roster, battle_number);
        options.push(EncounterOption { enemies });
    }
    options
}

pub fn is_boss_battle(battle_number: usize) -> bool {
    battle_number > 0 && battle_number % BOSS_INTERVAL == 0
}

fn generate_boss_encounter(battle_number: usize, defeated_bosses: &[&'static str], _endless_mode: bool) -> Vec<Combatant> {
    let boss_number = battle_number / BOSS_INTERVAL;
    let mut boss = if defeated_bosses.len() >= boss_roster().len() {
        let mut final_b = final_boss();
        let endless_steps = boss_number.saturating_sub(boss_count()) as i32;
        if endless_steps > 0 {
            final_b.max_hp += endless_steps * 90;
            for attack in &mut final_b.attacks {
                attack.base_damage += endless_steps * 4;
            }
        }
        final_b
    } else {
        let mut roster = boss_roster();

        let mut available: Vec<Combatant> = roster.iter().filter(|b| !defeated_bosses.contains(&b.name)).cloned().collect();

        if available.is_empty() {
            available = roster;
        }

        let mut picked = available.swap_remove(rand::random_range(0..available.len()));

        let boss_rank = (battle_number / BOSS_INTERVAL).saturating_sub(1) as i32;
        if boss_rank > 0 {
            picked.max_hp += boss_rank * 90;
            picked.hp = picked.max_hp;
            for atk in &mut picked.attacks {
                atk.base_damage += boss_rank * 4;
            }
        }

        picked
    };

    boss.hp = boss.max_hp;
    vec![boss]
}

pub fn boss_count() -> usize {
    boss_roster().len() + 1
}

pub fn is_final_boss(name: &str) -> bool {
    name == FINAL_BOSS_NAME
}

pub fn is_final_boss_upcoming(
    next_battle:usize,
    defeated_bosses: &[&'static str],
    endless_mode: bool,
) -> bool {
    !endless_mode && is_boss_battle(next_battle) && defeated_bosses.len() >= boss_roster().len()
}

fn final_boss() -> Combatant {
    Combatant::boss(
        FINAL_BOSS_NAME,
        380,
        30,
        15,
        Element::Physical,
        vec![
            Attack {
                name: "Shatter Blow",
                element: Element::Physical,
                target: AttackTarget::Single,
                base_damage: 18,
                mp_cost: 0,
                mp_gain: 0,
            },
            Attack {
                name: "Oblivion Nova",
                element: Element::Physical,
                target: AttackTarget::Single,
                base_damage: 46,
                mp_cost: 30,
                mp_gain: 0,
            },
        ],
    )
}
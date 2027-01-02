use crate::element::Element;
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum AttackTarget {
    #[default]
    Single,
    AllEnemies,
}
#[derive(Debug, Clone)]
pub struct Attack {
    pub name: &'static str,
    pub element: Element,
    pub target: AttackTarget,
    pub base_damage: i32,
    pub mp_cost: i32,
    pub mp_gain: i32,
}

pub fn starter_attacks() -> Vec<Attack> {
    vec![
        Attack {
            name: "Strike",
            element: Element::Physical,
            target: AttackTarget::Single,
            base_damage: 10,
            mp_cost: 0,
            mp_gain: 15,
        },
        Attack {
            name: "Ember",
            element: Element::Fire,
            target: AttackTarget::Single,
            base_damage: 15,
            mp_cost: 10,
            mp_gain: 0,
        },
        Attack {
            name: "Frost",
            element: Element::Ice,
            target: AttackTarget::Single,
            base_damage: 15,
            mp_cost: 10,
            mp_gain: 0,
        },
        Attack {
            name: "Spark",
            element: Element::Lightning,
            target: AttackTarget::Single,
            base_damage: 15,
            mp_cost: 10,
            mp_gain: 0,
        },
        Attack {
            name: "Splash",
            element: Element::Water,
            target: AttackTarget::Single,
            base_damage: 15,
            mp_cost: 10,
            mp_gain: 0,
        },
    ]
}
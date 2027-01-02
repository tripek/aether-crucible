use bevy::prelude::Component;
use crate::attack::Attack;
use crate::element::Element;

#[derive(Component)]
pub struct Enemy;
#[derive(Component)]
pub struct Player;

#[derive(Component, Debug, Clone)]
pub struct Combatant {
    pub name: &'static str,
    pub hp: i32,
    pub max_hp: i32,
    pub mana: i32,
    pub max_mana: i32,
    pub mana_regen: i32,
    pub element: Element,
    pub attacks: Vec<Attack>,
    pub flat_damage_bonus: i32,
    pub element_bonuses: [f32; Element::COUNT],
    pub is_boss: bool,
}

impl Combatant {
    pub fn new(
        name: &'static str,
        max_hp: i32,
        mana: i32,
        max_mana: i32,
        mana_regen: i32,
        element: Element,
        attacks: Vec<Attack>,
    ) -> Self {
        Self {
            name,
            hp: max_hp,
            max_hp,
            mana: mana.clamp(0, max_mana),
            max_mana,
            mana_regen,
            element,
            attacks,
            flat_damage_bonus: 0,
            element_bonuses: [0.0; Element::COUNT],
            is_boss: false,
        }
    }

    pub fn enemy(
        name: &'static str,
        max_hp: i32,
        element: Element,
        attacks: Vec<Attack>,
    ) -> Self {
        Self::new(name, max_hp, 0, 20, 2, element, attacks)
    }

    pub fn boss(
        name: &'static str,
        max_hp: i32,
        max_mana: i32,
        mana_regen: i32,
        element: Element,
        attacks: Vec<Attack>,
    ) -> Self {
        let mut c = Self::new(name, max_hp, 0, max_mana, mana_regen, element, attacks);
        c.is_boss = true;
        c
    }

    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }

    pub fn take_damage(&mut self, amount: i32) {
        self.hp = (self.hp - amount).max(0);
    }

    pub fn spend_mana(&mut self, amount: i32) -> bool {
        if self.mana < amount {
            return false;
        }
        self.mana -= amount;
        true
    }

    pub fn gain_mana(&mut self, amount: i32) {
        self.mana = (self.mana + amount).min(self.max_mana);
    }

    pub fn regen_mana(&mut self) {
        self.gain_mana(self.mana_regen);
    }

    pub fn heal(&mut self, amount: i32) {
        self.hp = (self.hp + amount.max(0)).min(self.max_hp);
    }

    pub fn restore_mana_percentage(&mut self, pct: f32) {
        let amount = (self.max_mana as  f32 * pct).round() as i32;
        self.gain_mana(amount);
    }

    pub fn heal_percentage(&mut self, pct: f32) {
        let amount  = (self.max_hp as f32 * pct).round() as i32;
        self.heal(amount);
    }

    pub fn add_element_bonus(&mut self, element: Element, pct: f32) {
        self.element_bonuses[element.index()] += pct;
    }

    pub fn element_bonus(&self, element: Element) ->f32 {
        self.element_bonuses[element.index()]
    }

    pub fn element_multiplier(&self, element: Element) -> f32 {
        1.0 + self.element_bonus(element)
    }

    pub fn effective_base_damage(&self, attack: &Attack) -> i32 {
        let base = (attack.base_damage + self.flat_damage_bonus) as f32;
        (base * self.element_multiplier(attack.element)).round() as i32
    }

    pub fn calculate_damage(&self, attack: &Attack, target_element: Element) -> i32 {
        let base = (attack.base_damage + self.flat_damage_bonus) as f32;
        let matchup = attack.element.multiplier(target_element);
        let bonus = self.element_multiplier(attack.element);
        (base * bonus * matchup).round() as i32
    }

    pub fn add_flat_damage_bonus(&mut self, amount: i32) {
        self.flat_damage_bonus += amount;
    }

    pub fn choose_enemy_attack(&mut self) -> Attack {
        if let Some(special) = self
            .attacks
            .iter()
            .skip(1)
            .find(|attack| attack.mp_cost > 0 && self.mana >= attack.mp_cost)
            .cloned()
        {
            self.spend_mana(special.mp_cost);
            return special;
        }

        let basic = self.attacks[0].clone();
        self.gain_mana(basic.mp_gain);
        self.regen_mana();
        basic
    }
}
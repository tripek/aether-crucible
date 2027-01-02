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
    pub attacks: Vec<Attack>
}

impl Combatant {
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

}
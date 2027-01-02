use bevy::prelude::*;
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Element {
    Physical,
    Fire,
    Ice,
    Lightning,
    Water,
}


impl Element {
    pub const COUNT: usize = 5;
    // Returns damage multiplier against a defender's element
    // Cycle: Fire -> Ice -> Lightning -> Water -> Fire
    pub fn multiplier(self, defender: Element) -> f32 {
        use Element::*;
        match (self, defender) {
            (Fire, Ice) | (Ice, Lightning) | (Lightning, Water) | (Water, Fire) => 2.0,
            (Ice, Fire) | (Lightning, Ice) |(Water, Lightning) | (Fire, Water) => 0.5,
            _ => 1.0
        }
    }

    pub fn color(&self) -> Color {
        match self {
            Element::Fire => Color::srgb(1.0,0.35,0.2),
            Element::Ice => Color::srgb(0.3,0.7,1.0),
            Element::Lightning => Color::srgb(1.0,0.9,0.25),
            Element::Water => Color::srgb(0.2,0.2,1.0),
            _ => Color::WHITE,
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Element::Physical => "PHYS",
            Element::Fire => "FIRE",
            Element::Ice => "ICE",
            Element::Lightning => "LTNG",
            Element::Water => "WATR",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Element::Physical => 0,
            Element::Fire => 1,
            Element::Ice => 2,
            Element::Lightning => 3,
            Element::Water => 4,
        }
    }
}
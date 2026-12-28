#[derive(Debug, Clone)]
pub enum Element {
    Physical,
    Fire,
    Ice,
    Lightning,
    Water,
}


impl Element {
    // Returns damage multiplier against a defender's element
    // Cycle: Fire -> Ice -> Lightning -> Water -> Fire
    pub fn multiplier(self, defender: Element) -> f32 {
        use Element::*;
        match (self, defender) {
            (Fire, Ice) | (Ice, Lightning) | (Lightning, Water) | (Water, Fire) => 1.5,
            (Ice, Fire) | (Lightning, Ice) |(Water, Lightning) | (Fire, Water) => 0.5,
            _ => 1.0
        }
    }
}
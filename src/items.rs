#[derive(Clone)]
#[derive(Default)]
pub struct Item{
    pub Name: String,
    pub Health: f64 = 0.0,
    pub Atk: f64 = 0.0,
    pub Arm: f64 = 0.0,
    pub Atk_Spd: f64 = 0.0,
    pub _Crit_Dmg: f64 = 0.0,
    pub _Mana: u16 = 0,
    pub AP: f64 = 0.0,
    pub MR: u16 = 0,
    pub Crit_Chance: f32 = 0.0,
    pub _Range: u8 = 0,
    pub Mana_Regen:f32 = 0.0,
    pub _durability:f64 = 0.0,
}

pub fn itempool() -> Vec<Item>{
    let itempool = vec! 
    [
        let chain_vest: Item = Item
        {
            Name = "chain_vest".to_string(),
            Arm = 20,
            ..
        }
        
        let negatron_cloak= Item
        {
            Name = "negatron_cloak".to_string(),
            MR = 20,
            ..
        }

        let bf_sword = Item
        {
            Name = "bf_sword".to_string(),
            Atk = 0.1,
            ..
        }

        let giants_belt = Item
        {
            Name = "giants_belt".to_string(),
            Health = 150,
            ..
        }

        let tear = Item
        {
            Name = "tear".to_string(),
            Mana_Regen = 1,
            ..
        }

        let recurve_bow = Item
        {
            Name = "recurve_bow".to_string(),
            Atk_Spd = 0.1,
            ..
        }

        let nlr = Item
        {
            Name = "nlr".to_string(),
            AP = 0.1,
            ..
        }

        let sparring_gloves = Item
        {
            Name "sparring_gloves".to_string(),
            Crit_Chance = .2,
            ..
        }

        let spatula = Item
        {
            Name "spatula".to_string(),
            ..
        }

    ];
    itempool
}

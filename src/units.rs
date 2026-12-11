const MT : &str = "Magic Tank";
const AT : &str = "Attack Tank";
const MM : &str = "Magic Marksman";
const MC : &str = "Magic Caster";
const HS : &str = "Hybrid Specialist";
const AF : &str = "Attack Fighter";
const MF : &str = "Magic Fighter";
const AC : &str = "Attack Caster";
const AM : &str = "Attack Marksman";

#[derive(Clone)]
pub struct Unit{
    pub Name: String,
    pub Class: String,
    pub Star_Level: u8,
    pub Health: f64,
    pub Atk: f64,
    pub Arm: f64,
    pub Atk_Spd: f64,
    pub Crit_Dmg: f64,
    pub Mana: u16,
    pub AP: u16,
    pub MR: u16,
    pub Crit_Chance: f32,
    pub Range: u8,
}

pub fn unitpool() -> Vec<Unit>{
    let mut units = Vec::new();
    let Kobuko =Unit {
    
        Name: "Kobuko".to_string(),
        Class: MT.to_string(),
        Star_Level: 1,
        Health: 700.0,
        Atk: 65.0,
        Arm: 40.0,
        Atk_Spd: 0.6,
        Crit_Dmg: 1.4,
        Mana: 40,
        AP: 100,
        MR: 40,
        Crit_Chance: 0.25,
        Range: 1,
    };
    units.push(Kobuko);
    let Ziggs = Unit {
    
        Name: "Ziggs".to_string(),
        Class: MM.to_string(),
        Star_Level: 1,
        Health: 500.0, 
        Atk: 10.0, 
        Arm: 25.0,
        Atk_Spd: 0.7,
        Crit_Dmg: 1.4,
        Mana: 0,
        AP: 100,
        MR: 25,
        Crit_Chance: 0.25,
        Range: 4,
    };
    units.push(Ziggs);
    let Gnar = Unit {
    
        Name: "Gnar".to_string(),
        Class: HS.to_string(),
        Star_Level: 1,
        Health: 500.0,
        Atk: 40.0,
        Arm: 25.0,
        Atk_Spd: 0.7,
        Crit_Dmg: 1.4,
        Mana: 0,
        AP: 100,
        MR: 25,
        Crit_Chance: 0.25,
        Range: 4,
    };
    units.push(Gnar);
    let Lillia = Unit {
    
        Name: "Lillia".to_string(),
        Class: MT.to_string(),
        Star_Level: 1,
        Health: 700.0,
        Atk: 45.0,
        Arm: 40.0,
        Atk_Spd: 0.6,
        Crit_Dmg: 1.4,
        Mana: 40,
        AP: 100,
        MR: 40,
        Crit_Chance: 0.25,
        Range: 1,
    };
    units.push(Lillia);
    let Neeko = Unit {
        
        Name: "Neeko".to_string(),
        Class: MC.to_string(),
        Star_Level: 1,
        Health: 500.0,
        Atk: 30.0,
        Arm: 25.0,
        Atk_Spd: 0.7,
        Crit_Dmg: 1.4,
        Mana: 0,
        AP: 100,
        MR: 25,
        Crit_Chance: 0.25,
        Range: 4,
    };
    units.push(Neeko);
    let Olaf = Unit {
    
        Name: "Olaf".to_string(),
        Class: AT.to_string(),
        Star_Level: 1,
        Health: 650.0,
        Atk: 60.0,
        Arm: 40.0,
        Atk_Spd: 0.6,
        Crit_Dmg: 1.4,
        Mana: 0,
        AP: 100,
        MR: 40,
        Crit_Chance: 0.25,
        Range: 1,
    };
    units.push(Olaf);
    let Taric = Unit {
        
        Name: "Taric".to_string(),
        Class: MT.to_string(),
        Star_Level: 1,
        Health: 700.0,
        Atk: 65.0,
        Arm: 40.0,
        Atk_Spd: 0.65,
        Crit_Dmg: 1.4,
        Mana: 30,
        AP: 100,
        MR: 40,
        Crit_Chance: 0.25,
        Range: 1,
    };
    units.push(Taric);
    let Kayn = Unit {
    
        Name: "Kayn".to_string(),
        Class: AF.to_string(),
        Star_Level: 1,
        Health: 650.0,
        Atk: 42.0,
        Arm: 35.0,
        Atk_Spd: 0.75 ,
        Crit_Dmg: 1.4,
        Mana: 0,
        AP: 100,
        MR: 35,
        Crit_Chance: 0.25,
        Range: 1,
    };
    units.push(Kayn);
    let Elise = Unit {
        
        Name: "Elise".to_string(),
        Class: MT.to_string(),
        Star_Level: 1,
        Health: 700.0,
        Atk: 50.0,
        Arm: 40.0,
        Atk_Spd: 0.6,
        Crit_Dmg: 1.4,
        Mana: 60,
        AP: 100,
        MR: 40,
        Crit_Chance: 0.25,
        Range: 1,
    };
    units.push(Elise);
    let Zoe = Unit {
    
        Name: "Zoe".to_string(),
        Class: MC.to_string(),
        Star_Level: 1,
        Health: 500.0,
        Atk: 30.0, 
        Arm: 25.0,
        Atk_Spd: 0.7,
        Crit_Dmg: 1.4,
        Mana: 15,
        AP: 100,
        MR: 25,
        Crit_Chance: 0.25,
        Range: 4,
    };
    units.push(Zoe);
    let Katarina = Unit {
    
        Name: "Katarina".to_string(),
        Class: MF.to_string(),
        Star_Level: 1,
        Health: 650.0,
        Atk: 30.0,
        Arm: 35.0,
        Atk_Spd: 0.75,
        Crit_Dmg: 1.4,
        Mana: 0,
        AP: 100,
        MR: 35,
        Crit_Chance: 0.25,
        Range: 1,
    };
    units.push(Katarina);
    let Varus = Unit {
    
        Name: "Varus".to_string(),
        Class: AC.to_string(),
        Star_Level: 1,
        Health: 500.0,
        Atk: 35.0,
        Arm: 25.0,
        Atk_Spd: 0.7,
        Crit_Dmg: 1.4,
        Mana: 30,
        AP: 100,
        MR: 25,
        Crit_Chance: 0.25,
        Range: 4,
    };
    units.push(Varus);
    let Kennen = Unit {
    
        Name: "Kennen".to_string(),
        Class: MT.to_string(),
        Star_Level: 1,
        Health: 700.0,
        Atk: 45.0,
        Arm: 45.0,
        Atk_Spd: 0.65,
        Crit_Dmg: 1.4,
        Mana: 0,
        AP: 100,
        MR: 45,
        Crit_Chance: 0.25,
        Range: 1,
    };
    units.push(Kennen);
    let Sett = Unit {
    
        Name: "Sett".to_string(),
        Class: AT.to_string(),
        Star_Level: 1,
        Health: 700.0,
        Atk: 45.0,
        Arm: 30.0,
        Atk_Spd: 0.6,
        Crit_Dmg: 1.4,
        Mana: 30,
        AP: 100,
        MR: 30,
        Crit_Chance: 0.25,
        Range: 1,
    };
    units.push(Sett);
    let Yunara = Unit {

        Name: "Yunara".to_string(),
        Class: AM.to_string(),
        Star_Level: 1,
        Health: 500.0,
        Atk: 50.0,
        Arm: 25.0,
        Atk_Spd: 0.7,
        Crit_Dmg: 1.4,
        Mana: 50,
        AP: 100,
        MR: 25,
        Crit_Chance: 0.25,
        Range: 4,
    };
    units.push(Yunara);
    units
}

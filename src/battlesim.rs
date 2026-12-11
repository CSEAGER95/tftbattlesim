use crate::units::*;

pub fn battleSim(mut selections: Vec<Unit>){
    let mut alive: bool = true;

    for unit in &selections {
        println!("{}", unit.Name);
        println!("{}", unit.Health);
        println!("{}", unit.Arm);
        println!("{}", unit.Atk); 
        println!("{}", unit.Atk_Spd);
        println!("{}", unit.Crit_Chance);
        println!("{}\n", unit.Crit_Dmg);
    }

    loop 
    {
        //let pmd: f32 = selection[1].Atk * 100 / (100+selection[0].Arm);
        //selections[0].Health = selections[0].Health - pmd;
        selections[0].Health = selections[0].Health - selections[1].Atk;
        println!("{}", selections[0].Health);
        for a in &selections
        {
            if a.Health <= 0.0
                {
                    println!("{} has died", a.Name);
                    alive = false;
                    break;
                }
         
        }
        if alive == false{break;}
    }
}

fn itemchecker() {
    
}

fn statuschecker() {
    
}

fn maincombat() {
    
}

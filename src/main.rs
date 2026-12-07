mod units;
mod battlesim;

use crate::units::*;
use std::io;
//comment
fn main() {
    let unitpool: Vec<Unit> = units::unitpool();
    let mut meleeunits = Vec::new();
    let mut rangedunits = Vec::new();

    for a in &unitpool {
        if a.Range == 1
        {
            meleeunits.push(a);
            println!("is melee");
        }
        else
        {
            rangedunits.push(a);
            println!("is ranged");
        }



        println!("{}", a.Name);
        println!("{}", a.Class);
        println!("{}", a.Health.to_string());
        println!("{}", a.Atk.to_string());
        println!("{}", a.Arm.to_string());
        println!("{}", a.Atk_Spd.to_string());
        println!("{}", a.Crit_Dmg.to_string());
        println!("{}", a.Crit_Dmg.to_string());
        println!("{}", a.Mana.to_string());
        println!("{}", a.AP.to_string());
        println!("{}", a.MR.to_string());
        println!("{}", a.Crit_Chance.to_string());
        println!("{}", a.Range.to_string());
        println!("\n");
    }
    
    let selections = champtionselection(unitpool);
    println!("Selected fighters:");
    for unit in &selections {
        println!("{} {}", unit.Name, unit.Class);
    }
    battlesim::battleSim(selections);
}

fn compare(mut a: Vec<Unit>) -> Vec<Unit>
{
    a.sort_by_key(|x| x.Health);
    a
}

fn champtionselection(unitpool: Vec<Unit>) -> Vec<Unit> 
{

    let orderedvec = compare(unitpool);
    let mut b = 1;
    for unit in &orderedvec {
        println!("{}.) {} {} {} ",b, unit.Name, unit.Class, unit.Health);
        b+= 1;
    }
    
    println!("select 2 fighers");
    println!("fighter 1:");
    let fighter1: u8;
    let fighter2: u8;
    loop {
        let mut choice1 = String::new();

        io::stdin()
            .read_line(&mut choice1)
            .expect("Failed to read line");

        let choice1: u8 = match choice1.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        if choice1 < b && choice1 > 0
        {
            fighter1 = choice1;
            break;
        }
    } 
    loop {
        let mut choice2 = String::new();

        io::stdin()
            .read_line(&mut choice2)
            .expect("Failed to read line");

        let choice2: u8 = match choice2.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        if choice2 < b && choice2 > 0
        {
            fighter2 = choice2;
            break;
        }
    }
    let mut retVec: Vec<Unit> = Vec::new();
    retVec.push(orderedvec[(fighter1-1) as usize].clone());
    retVec.push(orderedvec[(fighter2-1) as usize].clone());
    retVec
}


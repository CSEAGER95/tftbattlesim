#![feature(default_field_values)]

mod units;
mod battlesim;
mod items;

use crate::units::*;
use crate::items::*;

use std::io;

fn main() {
    let unitpool: Vec<Unit> = units::unitpool();

        println!("{}", a.Name);
        println!("\n");
    
    
    let selections = champtionselection(unitpool);
    println!("Selected fighters:");
    for unit in &selections {
        println!("{} {}", unit.Name, unit.Class);
    }
    battlesim::battleSim(selections);
}

fn compare(a: Vec<Unit>) -> Vec<Unit>
{
    //a.sort_by_key(|x| x.Health);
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

fn item_selection() -> Vec<Item> 
{
    let mut retVec: Vec<Item> = Vec::new();
    let itempool: Vec<Item> = items::itempool();
    let mut b = 1;
    for Item in &itempool {
        println!("{} {}) ",b, Item.Name);
        b+= 1;
    }
    
    println!("select items, press 0 to finish");
    loop {
        let mut choice = String::new();

        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read line");

        let choice: u8 = match choice.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        if choice != 0 && choice < b && choice > 0
        {
            println!("you selected {}", itempool[(choice-1) as usize].Name);
            retVec.push(itempool[(choice-1) as usize].clone());
        }
        else if choice == 0
        {
            break;
        }
        else 
        {
            println!("invalid choice");
        }
    } 
    retVec
}


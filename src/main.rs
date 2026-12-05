use rand::RngExt;
use std::io::{self};
use std::process::Command;
use std::sync::Mutex;

struct Time {
    day: i32,
    hour: i32,
}

static GAME_TIME: Mutex<Time> = Mutex::new(Time { day: 0, hour: 0 });

struct GInventory {
    wood: i32,
    food: i32,
}

struct Player {
    health: i32,
    hunger: i32,
    temperature: i32,
    state: String,
    inventory: GInventory,
    nearby: Vec<Recipe>,
    coins: i32,
    village: Option<Village>,
}

#[derive(PartialEq, Eq)]
enum Item {
    Wood,
    Food,
    Nothing,
}

struct Offers {
    item: Item,
    buy_price: i32,
    sell_price: i32,
}

struct Village {
    name: String,
    offers: Vec<Offers>,
}

struct Recipe {
    recipe: &'static str,
    wood: i32,
    durability: i32,
}

static RECIPES: [Recipe; 3] = [
    Recipe {
        recipe: "campfire",
        wood: 30,
        durability: 8,
    },
    Recipe {
        recipe: "house",
        wood: 150,
        durability: 500,
    },
    Recipe {
        recipe: "bed",
        wood: 50,
        durability: 200,
    },
];

enum Commands {
    Help,
    Quit,
    Wait,
    Inventory,
    Forage,
    Eat,
    Gather,
    Build,
    Nearby,
    Walk,
    Sell,
    Buy,
    Unknown,
}

fn parse_commands(input: &str) -> Commands {
    match input {
        "help" => Commands::Help,
        "wait" => Commands::Wait,
        "quit" | "q" | "ex" | "exit" => Commands::Quit,
        "inv" | "inventory" => Commands::Inventory,
        "f" | "forage" => Commands::Forage,
        "g" | "gather" => Commands::Gather,
        "build" => Commands::Build,
        "near" | "nearby" | "n" => Commands::Nearby,
        "e" | "eat" => Commands::Eat,
        "walk" | "w" => Commands::Walk,
        "sell" | "s" => Commands::Sell,
        "buy" | "b" => Commands::Buy,
        _ => Commands::Unknown,
    }
}

fn parse_items(input: &str) -> Item {
    match input {
        "wood" => Item::Wood,
        "food" => Item::Food,
        _ => Item::Nothing,
    }
}

fn translate_items(item: &Item) -> &str {
    match item {
        Item::Food => "food",
        Item::Wood => "wood",
        Item::Nothing => "unknown",
    }
}

fn find_recipe(name: &str) -> Option<&'static Recipe> {
    for recipe in RECIPES.iter() {
        if name == recipe.recipe {
            return Some(recipe);
        }
    }
    None
}

impl Village {
    fn new(n: &str) -> Village {
        let mut v = Village {
            name: n.to_string(),
            offers: Vec::new(),
        };

        let mut rng = rand::rng();

        v.offers.push(Offers {
            item: Item::Food,
            buy_price: rng.random_range(3..20),
            sell_price: rng.random_range(1..5),
        });

        v.offers.push(Offers {
            item: Item::Wood,
            buy_price: rng.random_range(1..10),
            sell_price: rng.random_range(1..4),
        });

        return v;
    }

    fn find_item(&self, item: &Item) -> Option<&Offers> {
        for i in self.offers.iter() {
            if i.item == *item {
                return Some(i);
            }
        }
        None
    }
}

impl Player {
    fn deplete_hunger(&mut self, hungerIncrease: i32) {
        self.hunger = (self.hunger + hungerIncrease).clamp(0, 100);
    }

    fn take_damage(&mut self, amount: i32) {
        self.health = (self.health - amount).clamp(0, 100);
    }

    fn is_dead(&self) -> bool {
        if self.state == "Dead".to_string() {
            true
        } else {
            false
        }
    }

    fn get_offers(&self) {
        match &self.village {
            Some(v) => {
                for offer in &v.offers {
                    println!(
                        "Type: {}\nHow much they are willing to buy: {}\nHow much they are willing to sell it: {}",
                        translate_items(&offer.item),
                        offer.sell_price,
                        offer.buy_price
                    );
                }
            }
            None => {
                println!("Couldn't find a village you are in.");
            }
        }
    }

    fn describe(&self) -> &str {
        if self.health <= 0 {
            "Dead"
        } else if self.temperature <= 0 {
            "Freezing to death"
        } else if self.temperature >= 70 {
            "In extreme heat"
        } else if self.hunger >= 100 {
            "Starving badly"
        } else if self.hunger >= 60 {
            "Hungry"
        } else {
            "Perfectly fine"
        }
    }

    fn forage(&mut self) {
        if self.is_dead() {
            return;
        }

        let mut rng = rand::rng();
        if rng.random_range(1..=10) <= 4 {
            let amount = rng.random_range(1..=3);
            self.inventory.food += amount;
            println!("You foraged {} berries.", amount);
        } else {
            println!("You find nothing.");
        }
    }

    fn gather(&mut self) {
        if self.is_dead() {
            return;
        }

        let mut rng = rand::rng();
        if rng.random_range(1..=10) <= 7 {
            let amount = rng.random_range(1..=5);
            self.inventory.wood += amount;
            println!("You foraged {} sticks.", amount);
        } else {
            println!("You find nothing.");
        }
    }

    fn eat(&mut self, amount: i32) {
        if self.is_dead() {
            return;
        }

        if amount > 0 && self.hunger > 5 && self.inventory.food >= amount {
            self.inventory.food -= amount;
            self.hunger = (self.hunger - amount * 2).clamp(0, 100);
            self.health = (self.health + amount).clamp(0, 100);
        } else {
            println!("You do not have food or not hungry or you are asking for too much..");
        }
    }

    fn walk(&mut self) {
        if self.is_dead() {
            return;
        }

        let mut rng = rand::rng();
        let village_names = ["Threlkeld", "Kamouraska", "Elinmylly", "Rotherhithe"];
        if rng.random_range(1..=10) <= 2 {
            let r1 = rng.random_range(0..village_names.len());

            self.village = Some(Village::new(village_names[r1]));
            println!("You found a village called: {}.", village_names[r1]);
        } else {
            println!("You find nothing.");
            self.village = None;
        }
    }

    fn build(&mut self, recipe_type: &str) {
        match find_recipe(recipe_type) {
            Some(recipe) => {
                if self.inventory.wood >= recipe.wood {
                    println!("Built: {}", recipe.recipe);
                    println!("And it will survive until {} ticks", recipe.durability);
                    self.nearby.push(Recipe {
                        recipe: recipe.recipe,
                        wood: recipe.wood,
                        durability: recipe.durability,
                    });
                    self.inventory.wood -= recipe.wood;
                } else {
                    println!("You don't have enough wood");
                }
            }

            None => {
                println!("Not found, Buildables are: Campfire, House, Bed");
            }
        }
    }

    fn sell(&mut self, item: &str, amount: i32) {
        match &self.village {
            Some(v) => {
                let target_item = parse_items(item);

                if amount <= 0 || target_item == Item::Nothing {
                    println!(
                        "You cannot buy 0 or negatives or the item type is simply not available."
                    );
                } else {
                    if target_item == Item::Food {
                        let food = v.find_item(&target_item).unwrap();

                        if self.inventory.food < amount {
                            println!("You don't have enough to sell");
                        } else {
                            self.inventory.food -= amount;
                            self.coins += food.sell_price * amount;
                            println!(
                                "The village accepted the deal and you got {}.",
                                food.sell_price * amount
                            )
                        }
                    }

                    if target_item == Item::Wood {
                        let wood = v.find_item(&target_item).unwrap();

                        if self.inventory.wood < amount {
                            println!("You don't have enough to sell");
                            return;
                        } else {
                            self.inventory.wood -= amount;
                            self.coins += wood.sell_price * amount;

                            println!(
                                "The village accepted the deal and you got {}.",
                                wood.sell_price * amount
                            );
                        }
                    }
                }
            }

            None => {
                println!("You are currently not in a village");
                return;
            }
        }
    }

    fn buy(&mut self, item: &str, amount: i32) {
        match &self.village {
            Some(v) => {
                let target_item = parse_items(item);

                if amount <= 0 || target_item == Item::Nothing {
                    println!(
                        "You cannot buy 0 or negatives or the item type is simply not available."
                    );
                } else {
                    if target_item == Item::Food {
                        let food = v.find_item(&target_item).unwrap();

                        if self.coins < food.buy_price * amount {
                            println!("You don't have enough to buy");
                        } else {
                            self.inventory.food += amount;
                            self.coins -= food.sell_price * amount;
                            println!(
                                "The village accepted the deal and you got {} of {}.",
                                food.buy_price * amount,
                                translate_items(&food.item)
                            )
                        }
                    }

                    if target_item == Item::Wood {
                        let wood = v.find_item(&target_item).unwrap();

                        if self.coins < wood.buy_price {
                            println!("You don't have enough to buy");
                        } else {
                            self.inventory.wood += amount;
                            self.coins -= wood.sell_price * amount;
                            println!(
                                "The village accepted the deal and you got {} of {}.",
                                amount,
                                translate_items(&wood.item)
                            )
                        }
                    }
                }
            }

            None => {
                println!("You are currently not in a village");
                return;
            }
        }
    }
}

fn in_time(plr: &mut Player) {
    let mut time = GAME_TIME.lock().unwrap();

    time.hour += 1;

    if time.hour >= 24 {
        time.hour = 0;
        time.day += 1;
    }

    if time.hour <= 6 {
        plr.temperature -= 5;
    }

    if time.hour > 12 {
        plr.temperature += 2;
    }
}

fn simulate(plr: &mut Player) {
    if plr.is_dead() {
        println!("You're dead");
        return;
    }

    if plr.hunger >= 100 {
        plr.take_damage(5);
    }

    if plr.temperature <= 0 {
        plr.take_damage(7);
    }

    if plr.temperature >= 70 {
        plr.take_damage(10);
    }

    match &plr.village {
        Some(_) => {
            plr.temperature += 1;
        }
        None => {}
    }

    plr.deplete_hunger(1);

    in_time(plr);

    for near in &mut plr.nearby {
        if near.recipe == "campfire" {
            plr.temperature += 5;
        }
        near.durability -= 1;
    }

    plr.nearby.retain(|near| near.durability > 0);

    plr.state = plr.describe().to_string();
}

fn get_time() -> (i32, i32) {
    let time = GAME_TIME.lock().unwrap();
    (time.hour, time.day)
}

fn main() {
    let mut plr = Player {
        health: 100,
        hunger: 0,
        state: String::from("Perfectly fine"),
        temperature: 37,
        inventory: GInventory { wood: 0, food: 0 },
        nearby: Vec::new(),
        coins: 100,
        village: None,
    };

    Command::new("clear")
        .status()
        .expect("Failed to process the clear command");

    loop {
        let (hour, day) = get_time();

        if plr.is_dead() {
            break;
        }

        println!(
            "Player Information: \nHealth: {}, Hunger: {}, State: {}, Body Temperature: {}, Coins: {}",
            plr.health, plr.hunger, plr.state, plr.temperature, plr.coins
        );

        match &plr.village {
            Some(v) => {
                println!(
                    "You are currently staying at the village called: {}",
                    v.name
                );
            }
            None => {}
        }

        println!(
            "Amount of resources you have - Wood: {}, Food: {}",
            plr.inventory.wood, plr.inventory.food
        );
        println!("Current day: {}\nCurrent hour: {}", day, hour);

        println!("Action > ");

        let mut input = String::new();

        io::stdin().read_line(&mut input).unwrap();

        simulate(&mut plr);

        match parse_commands(input.trim()) {
            Commands::Help => println!("Available Commands: status, q/quit/e/exit"),
            Commands::Wait => {
                println!("You wait for a bit...");

                for _ in 0..10 {
                    simulate(&mut plr);
                    if plr.is_dead() {
                        println!("You're dead");
                        break;
                    }
                }
                if plr.is_dead() {
                    break;
                }
            }
            Commands::Quit => break,
            Commands::Inventory => {
                println!(
                    "1. Food: {}, 2. Wood: {}",
                    plr.inventory.food, plr.inventory.wood
                );
            }
            Commands::Forage => {
                plr.forage();
            }
            Commands::Gather => {
                plr.gather();
            }
            Commands::Build => {
                println!("What do you want to build? > ");

                let mut response = String::new();

                io::stdin().read_line(&mut response).unwrap();

                plr.build(response.trim().to_lowercase().as_str());
            }
            Commands::Nearby => {
                if !plr.nearby.is_empty() {
                    println!("Everything you built: ");
                    for near in &plr.nearby {
                        println!("Name: {}\nDurability: {}", near.recipe, near.durability);
                    }
                } else {
                    println!("You don't have any placeables built, Maybe use the command build?");
                }
            }
            Commands::Eat => {
                println!("How much are you asking? > ");

                let mut response = String::new();

                io::stdin().read_line(&mut response).unwrap();

                match response.trim().parse::<i32>() {
                    Ok(amount) => plr.eat(amount),
                    Err(_) => {
                        println!("That is not a number!");
                    }
                }
            }
            Commands::Walk => {
                plr.walk();
                for _ in 1..7 {
                    simulate(&mut plr);
                }
            }
            Commands::Sell => {
                let mut item = String::new();
                let mut amount = String::new();

                plr.get_offers();

                println!("Types: wood, food");
                println!("What type of item are you selling? > ");

                io::stdin().read_line(&mut item).unwrap();

                println!("Alright, now how much of the item do you wish to sell? > ");

                io::stdin().read_line(&mut amount).unwrap();

                match amount.trim().to_lowercase().parse::<i32>() {
                    Ok(a) => plr.sell(&item.trim().to_lowercase(), a),
                    Err(_) => {
                        println!("This is not a number or a valid type.");
                    }
                }
            }
            Commands::Buy => {
                let mut item = String::new();
                let mut amount = String::new();

                plr.get_offers();

                println!("Types: wood, food");
                println!("What type of item are you buying? > ");

                io::stdin().read_line(&mut item).unwrap();

                println!("Alright, now how much of the item do you wish to buy? > ");

                io::stdin().read_line(&mut amount).unwrap();

                match amount.trim().to_lowercase().parse::<i32>() {
                    Ok(a) => plr.buy(&item.trim().to_lowercase(), a),
                    Err(_) => {
                        println!("This is not a number or a valid type.");
                    }
                }
            }
            Commands::Unknown => println!("Unknown Command"),
        }
    }
}

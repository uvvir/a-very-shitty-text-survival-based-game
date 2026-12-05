pub struct Recipe {
    pub recipe: &'static str,
    pub wood: i32,
    pub durability: i32,
}

pub static RECIPES: [Recipe; 3] = [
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

pub fn find_recipe(name: &str) -> Option<&'static Recipe> {
    for recipe in RECIPES.iter() {
        if name == recipe.recipe {
            return Some(recipe);
        }
    }
    None
}

//! Crafting recipes, on the base game's crafting table. They are written in
//! `assets/recipes/*.toml`; `build.rs` checks those files and turns them into `RECIPES` when the
//! mod is built.

use base_api::recipes::CRAFTING;
use weft_sdk::Registry;

pub enum Recipe {
    Shaped {
        result: &'static str,
        count: u32,
        /// Rows of letters, a space for an empty cell.
        pattern: &'static [&'static str],
        /// What each letter of the pattern is: an item name or a `#tag`.
        key: &'static [(char, &'static str)],
    },
    // For recipe files to use; none does yet.
    #[allow(dead_code)]
    Shapeless {
        result: &'static str,
        count: u32,
        inputs: &'static [&'static str],
    },
}

/// Every recipe of every file, in the order of the file names.
static RECIPES: &[Recipe] = include!(concat!(env!("OUT_DIR"), "/recipes.rs"));

pub fn register(r: &mut Registry) {
    for recipe in RECIPES {
        match recipe {
            Recipe::Shaped {
                result,
                count,
                pattern,
                key,
            } => drop(r.shaped(&CRAFTING, result, *count, pattern, key)),
            // Crafting takes no time: that is for processing recipes.
            Recipe::Shapeless {
                result,
                count,
                inputs,
            } => drop(r.shapeless(&CRAFTING, result, *count, inputs, 0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(recipe: &Recipe) -> &'static str {
        match recipe {
            Recipe::Shaped { result, .. } | Recipe::Shapeless { result, .. } => result,
        }
    }

    #[test]
    fn every_item_and_block_with_a_name_can_be_crafted() {
        // Frames and the pump's hose are put up by machines and have no item; oil comes in
        // buckets, the ground of a seep is found, quarries bring up rubble, and the steel works
        // make the rest. Base's recipes pack steel ingots into a block. Steam comes from boilers,
        // muddy water from flotation cells, a refinery's products from refineries, plastic from
        // the polymerizer and the molding press, and sulfuric acid from the acid tank.
        const NOT_CRAFTED: [&str; 38] = [
            "gantry_frame",
            "composite_frame",
            "lashed_frame",
            "iron_frame",
            "steel_frame",
            "pump_hose",
            "oil",
            "oil_bucket",
            "oily_dirt",
            "oil_sand",
            "rubble",
            "ore_rubble",
            "creosote",
            "creosote_bucket",
            "coke",
            "sulfur",
            "steel_bloom",
            "slag",
            "steel_ingot",
            "steel_block",
            "steam",
            "muddy_water",
            "muddy_water_bucket",
            "tar",
            "tar_bucket",
            "lubricant",
            "lubricant_bucket",
            "diesel",
            "diesel_bucket",
            "gas",
            "gas_bucket",
            "plastic_pellet",
            "plastic_sheet",
            "plastic_gear",
            "plastic_pipe",
            "composite_panel",
            "sulfuric_acid",
            "sulfuric_acid_bucket",
        ];
        let lang = include_str!("../assets/lang/en_us.lang");
        let named = lang.lines().filter_map(|line| {
            let name = line.split(" = ").next()?;
            let name = name
                .strip_prefix("item.cogwork.")
                .or(name.strip_prefix("block.cogwork."))?;
            (!name.contains('.')).then_some(name)
        });
        for name in named.filter(|name| !NOT_CRAFTED.contains(name)) {
            let recipes = RECIPES.iter().filter(|r| result(r) == name).count();
            assert_eq!(recipes, 1, "{name}: one recipe");
        }
    }

    #[test]
    fn processing_machines_take_any_smooth_rock() {
        for machine in ["millstone", "grinding_mill", "clarifier"] {
            let recipe = RECIPES.iter().find(|recipe| result(recipe) == machine);
            let Some(Recipe::Shaped { key, .. }) = recipe else {
                panic!("no shaped recipe for {machine}");
            };
            assert!(
                key.contains(&('S', "#smooth_rock")),
                "{machine} takes smooth rock"
            );
        }
    }

    #[test]
    fn a_recipe_reads_as_its_file_writes_it() {
        let cog = RECIPES.iter().find(|r| result(r) == "wooden_cog");
        let Some(Recipe::Shaped {
            count,
            pattern,
            key,
            ..
        }) = cog
        else {
            panic!("no shaped recipe for wooden_cog");
        };
        assert_eq!(*count, 1, "one if the file says nothing");
        assert_eq!(*pattern, [" s ", "s s", " s "], "the pattern");
        assert_eq!(*key, [('s', "#stick")], "the key");
    }
}

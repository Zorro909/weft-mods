//! Cogwork's sound events. Their files are `assets/sounds/<file><n>.ogg`, one picked at random,
//! made with `tools/sfx.sh` from the prompts in `sounds.tsv`. The workshop clips are trimmed
//! to their cycles and levelled by family after generation.

use weft_sdk::{Component, Registry, Sound, World, sound_categories, value};

value! {
    /// Local time of the next work sound. Silence while unloaded costs no catch-up.
    #[derive(Default)]
    pub struct Cue {
        pub next: u64,
    }
}

pub static CUE: Component<Cue> = Component::named("cogwork:work_cue");

impl Cue {
    fn due(&mut self, now: u64, period: u64) -> bool {
        if now < self.next {
            return false;
        }
        self.next = now.saturating_add(period);
        true
    }
}

/// Call only while working. Short jobs can start between any two world ticks.
pub fn due(world: &World, owner: u64, period: u64) -> bool {
    world
        .component_mut(owner, &CUE)
        .is_some_and(|cue| cue.due(world.game_time(), period))
}

pub static SPRING_STROKE: Sound = Sound::named("engine.spring_stroke");
pub static EMBER_STROKE: Sound = Sound::named("engine.ember_stroke");
pub static EMBER_IGNITE: Sound = Sound::named("engine.ember_ignite");
pub static OVERHEAT: Sound = Sound::named("engine.overheat");
pub static COOLED: Sound = Sound::named("engine.cooled");
pub static TUBE_PULL: Sound = Sound::named("tube.pull");
pub static TUBE_VOID: Sound = Sound::named("tube.void");
pub static TUBE_JAM: Sound = Sound::named("tube.jam_drop");
pub static FRAME_PLACE: Sound = Sound::named("excavator.frame_place");
pub static DRILL: Sound = Sound::named("excavator.drill");
pub static EXCAVATOR_DONE: Sound = Sound::named("excavator.done");
pub static CRAFT: Sound = Sound::named("bench.craft");
pub static SCRAPE: Sound = Sound::named("leveler.scrape");
pub static FILL: Sound = Sound::named("leveler.fill");
pub static WRENCH: Sound = Sound::named("tool.wrench");
pub static SURVEY: Sound = Sound::named("marker.survey");
pub static PUMP_BORE: Sound = Sound::named("pump.bore");
pub static PUMP_DRAW: Sound = Sound::named("pump.draw");
pub static TIMBER_PUMP: Sound = Sound::named("timber_pump.stroke");
pub static OIL_ENGINE_STROKE: Sound = Sound::named("oil_engine.stroke");
pub static GRIND: Sound = Sound::named("millstone.grind");
pub static SHAKE: Sound = Sound::named("sieve.shake");
pub static TIMBER_DIG: Sound = Sound::named("timber_quarry.dig");
pub static TIMBER_FRAME: Sound = Sound::named("timber_quarry.frame_place");
pub static WATER_WHEEL: Sound = Sound::named("water_wheel.creak");
pub static WIND: Sound = Sound::named("engine.wind");
pub static SHAKER_SCREEN: Sound = Sound::named("shaker_screen.rattle");
pub static GRINDING_MILL: Sound = Sound::named("grinding_mill.grind");
pub static HAND_BELLOWS: Sound = Sound::named("hand_bellows.pump");
pub static DRIVEN_BELLOWS: Sound = Sound::named("driven_bellows.pump");
pub static WASHER: Sound = Sound::named("washer.slosh");
pub static BLAST_FURNACE: Sound = Sound::named("blast_furnace.roar");
pub static ANVIL_CLANG: Sound = Sound::named("forge_anvil.clang");
pub static STEAM_CHUFF: Sound = Sound::named("steam_engine.chuff");
pub static TRIP_HAMMER: Sound = Sound::named("trip_hammer.strike");
pub static BOILER_HISS: Sound = Sound::named("boiler.hiss");
pub static FLOTATION: Sound = Sound::named("flotation_cell.bubble");
pub static CORE_DRILL: Sound = Sound::named("core_drill.grind");
pub static REFINERY_RUMBLE: Sound = Sound::named("refinery.rumble");
pub static REFINERY_VENT: Sound = Sound::named("refinery.vent");
pub static POLYMERIZER: Sound = Sound::named("polymerizer.bubble");
pub static PRESS: Sound = Sound::named("molding_press.thump");
pub static BIT_SWAP: Sound = Sound::named("bit_magazine.swap");
pub static THUMP: Sound = Sound::named("seismic_thumper.thump");
pub static ACID_FIZZ: Sound = Sound::named("leaching_vat.fizz");
pub static GHOST: Sound = Sound::named("ui.ghost");

/// The sounds heard in the world: files, volume, lowest and highest pitch, and the blocks they
/// carry (fading out on the way there): heavy machinery far, small parts close.
static IN_WORLD: [(&Sound, &str, f32, f32, f32, f32); 45] = [
    (&SPRING_STROKE, "engine/spring_stroke", 0.5, 0.9, 1.1, 24.0),
    (&EMBER_STROKE, "engine/ember_stroke", 0.5, 0.9, 1.05, 40.0),
    (&EMBER_IGNITE, "engine/ember_ignite", 0.7, 0.9, 1.1, 24.0),
    (&OVERHEAT, "engine/overheat", 1.0, 0.95, 1.05, 48.0),
    (&COOLED, "engine/cooled", 0.7, 0.95, 1.05, 32.0),
    (&TUBE_PULL, "tube/pull", 0.5, 0.85, 1.15, 16.0),
    (&TUBE_VOID, "tube/void", 0.6, 0.9, 1.1, 16.0),
    (&TUBE_JAM, "tube/jam_drop", 0.8, 0.9, 1.1, 20.0),
    (&FRAME_PLACE, "excavator/frame_place", 0.6, 0.85, 1.1, 40.0),
    (&DRILL, "excavator/drill", 0.7, 0.9, 1.1, 48.0),
    (&EXCAVATOR_DONE, "excavator/done", 1.0, 1.0, 1.0, 64.0),
    (&CRAFT, "bench/craft", 0.7, 0.95, 1.05, 24.0),
    (&SCRAPE, "leveler/scrape", 0.6, 0.85, 1.1, 32.0),
    (&FILL, "leveler/fill", 0.6, 0.85, 1.1, 32.0),
    (&WRENCH, "tool/wrench", 0.8, 0.95, 1.05, 12.0),
    (&SURVEY, "marker/survey", 0.8, 1.0, 1.0, 32.0),
    (&PUMP_BORE, "pump/bore", 0.6, 0.85, 1.1, 32.0),
    (&PUMP_DRAW, "pump/draw", 0.7, 0.9, 1.1, 32.0),
    (&TIMBER_PUMP, "timber_pump/stroke", 0.5, 0.9, 1.1, 16.0),
    (
        &OIL_ENGINE_STROKE,
        "oil_engine/stroke",
        1.0,
        0.9,
        1.05,
        56.0,
    ),
    (&GRIND, "millstone/grind", 0.7, 0.9, 1.1, 16.0),
    (&SHAKE, "sieve/shake", 0.6, 0.9, 1.1, 12.0),
    (&TIMBER_DIG, "timber_quarry/dig", 0.7, 0.9, 1.1, 24.0),
    (
        &TIMBER_FRAME,
        "timber_quarry/frame_place",
        0.6,
        0.9,
        1.1,
        20.0,
    ),
    (&WATER_WHEEL, "water_wheel/creak", 0.6, 0.85, 1.1, 24.0),
    (&WIND, "engine/wind", 0.7, 0.95, 1.1, 12.0),
    (&SHAKER_SCREEN, "shaker_screen/rattle", 0.8, 0.9, 1.1, 40.0),
    (&GRINDING_MILL, "grinding_mill/grind", 1.0, 0.9, 1.05, 40.0),
    (&HAND_BELLOWS, "bellows/whoosh", 0.7, 0.9, 1.1, 16.0),
    (&DRIVEN_BELLOWS, "bellows/whoosh", 0.8, 0.75, 0.85, 24.0),
    (&WASHER, "washer/slosh", 0.9, 0.9, 1.1, 24.0),
    (&BLAST_FURNACE, "blast_furnace/roar", 1.0, 0.9, 1.05, 48.0),
    (&ANVIL_CLANG, "forge_anvil/clang", 1.0, 0.92, 1.08, 40.0),
    (&STEAM_CHUFF, "steam_engine/chuff", 0.65, 0.92, 1.05, 48.0),
    (&TRIP_HAMMER, "trip_hammer/strike", 1.0, 0.92, 1.05, 48.0),
    (&BOILER_HISS, "boiler/hiss", 0.6, 0.9, 1.1, 24.0),
    (&FLOTATION, "flotation_cell/bubble", 0.9, 0.9, 1.1, 32.0),
    (&CORE_DRILL, "core_drill/grind", 0.8, 0.92, 1.08, 24.0),
    (&REFINERY_RUMBLE, "refinery/rumble", 1.0, 0.95, 1.05, 48.0),
    (&REFINERY_VENT, "refinery/vent", 0.9, 0.9, 1.1, 40.0),
    (&POLYMERIZER, "polymerizer/bubble", 0.9, 0.9, 1.1, 32.0),
    (&PRESS, "molding_press/thump", 1.0, 0.92, 1.05, 48.0),
    (&BIT_SWAP, "bit_magazine/swap", 0.8, 0.95, 1.05, 20.0),
    (&THUMP, "seismic_thumper/thump", 1.0, 0.9, 1.05, 64.0),
    (&ACID_FIZZ, "leaching_vat/fizz", 0.7, 0.9, 1.1, 20.0),
];

pub fn register(r: &mut Registry) {
    r.entity_component(&CUE, Cue::default(), 0);
    for &(sound, file, volume, low, high, range) in &IN_WORLD {
        r.sound(sound)
            .files(&[&format!("{file}*")])
            .volume(volume)
            .pitch(low, high)
            .range(range);
    }
    r.sound(&GHOST)
        .files(&["ui/ghost*"])
        .category(&sound_categories::UI)
        .volume(0.5);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_jobs_always_have_one_sound_even_between_world_beats() {
        for (ticks, period) in [(14, 30), (20, 34)] {
            for start in 0..period {
                let mut cue = Cue::default();
                let heard: Vec<_> = (start..start + ticks)
                    .filter(|&now| cue.due(now, period))
                    .collect();
                assert_eq!(heard, [start]);
                assert!(!cue.due(start + period - 1, period));
                assert!(cue.due(start + period, period));
                assert!(!cue.due(start + period, period), "same tick");
            }
        }
    }

    #[test]
    fn every_sound_has_files() {
        let sounds = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sounds");
        let files = IN_WORLD.iter().map(|entry| entry.1).chain(["ui/ghost"]);
        for file in files {
            assert!(
                sounds.join(format!("{file}1.ogg")).is_file(),
                "no file for {file}"
            );
        }
    }
}

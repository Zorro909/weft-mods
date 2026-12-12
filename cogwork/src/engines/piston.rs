//! The spring and ember engines' piston plate rides up and down the trunk. The block's
//! orientation turns the plate and trunk together. The plate is transparent in the middle
//! so its top and bottom faces don't flicker where they meet the trunk.

use weft_sdk::{Holder, World, comps::BLOCK_ANIMATION_PROGRESS};

use super::Kind;

pub const SPRING_MODEL: &str = "block/spring_piston";
pub const EMBER_MODEL: &str = "block/ember_piston";
/// The stroke clip plays in either direction, with the plate at rest at both ends.
pub const CLIP: &str = "stroke";
/// Ticks the piston takes to rise or fall, and to rest at each end.
const TRAVEL: u32 = 6;
const REST: u32 = 3;
/// Ticks of one stroke including both rests.
const STROKE_TICKS: u32 = 2 * (TRAVEL + REST);

/// Ticks into the stroke all pistons keep time with, at the world's `time`.
fn shared(time: u64) -> u32 {
    (time % STROKE_TICKS as u64) as u32
}

/// Whether a stroke begins at `time`.
fn begins(time: u64) -> bool {
    shared(time) == 0
}

/// Whether a piston making a stroke has just reached the top at `time`: once a stroke.
pub fn at_top(time: u64) -> bool {
    shared(time) == TRAVEL
}

/// Whether the piston makes a stroke at `time`, having made one the tick before or not (`was`).
/// A stroke begins with every shared one while the engine runs, so all pistons rise and fall
/// together, and one begun goes on to its end: a stopped engine finishes its stroke and rests.
pub fn stroking(was: bool, running: bool, time: u64) -> bool {
    if begins(time) { running } else { was }
}

/// A block has a single clip. In the spring model the middle 15 ticks are the stroke.
/// At each end another 10 ticks turn the crank with the plate down.
const WIND_TICKS: u32 = 10;
const CLIP_TICKS: u32 = STROKE_TICKS - REST + 2 * WIND_TICKS;
const LOW: f32 = WIND_TICKS as f32 / CLIP_TICKS as f32;
const HIGH: f32 = 1.0 - LOW;

/// Turns the handle on the resting side of the current stroke.
pub fn wind(world: &World, owner: Holder) {
    let current = world
        .component(owner, &BLOCK_ANIMATION_PROGRESS)
        .unwrap_or_default();
    world.set_component(owner, &BLOCK_ANIMATION_PROGRESS, wind_target(current));
}

fn wind_target(current: f32) -> f32 {
    if current <= 0.0 {
        LOW
    } else if current < 0.5 {
        0.0
    } else if current < 1.0 {
        1.0
    } else {
        HIGH
    }
}

/// Starts a stroke by switching to the other end of the clip. The clip takes 15 ticks
/// in either direction, leaving 3 ticks at rest before the next stroke can start.
pub fn show(world: &World, owner: Holder, kind: Kind, stroking: bool, time: u64) {
    let current = || world.component(owner, &BLOCK_ANIMATION_PROGRESS);
    if let Some(target) = stroke_target(stroking, time, current) {
        let target = match kind {
            Kind::Spring => target.clamp(LOW, HIGH),
            Kind::Ember => target,
        };
        world.set_component(owner, &BLOCK_ANIMATION_PROGRESS, target);
    }
}

/// The opposite clip end at the start of an active stroke.
fn stroke_target(stroking: bool, time: u64, current: impl FnOnce() -> Option<f32>) -> Option<f32> {
    (stroking && begins(time)).then(|| 1.0 - current().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_running_piston_alternates_clip_ends_at_each_stroke_start() {
        let first = stroke_target(true, 0, || None);
        assert_eq!(first, Some(1.0), "a new piston starts at the other end");
        let second = stroke_target(true, u64::from(STROKE_TICKS), || first);
        assert_eq!(
            second,
            Some(0.0),
            "the next stroke plays back to the first end"
        );
        let third = stroke_target(true, u64::from(STROKE_TICKS) * 2, || second);
        assert_eq!(third, first, "successive strokes keep alternating");
    }

    #[test]
    fn a_piston_only_changes_target_at_the_start_of_an_active_stroke() {
        assert_eq!(
            stroke_target(false, 0, || panic!("a stopped piston keeps its target")),
            None
        );
        for tick in 1..STROKE_TICKS {
            assert_eq!(
                stroke_target(true, u64::from(tick), || panic!(
                    "the stroke is in progress"
                )),
                None,
                "target stays fixed at tick {tick}"
            );
        }
    }

    #[test]
    fn a_stroke_begins_only_with_the_shared_one() {
        let start = 5 * STROKE_TICKS as u64;
        assert!(stroking(false, true, start), "running at its start");
        assert!(!stroking(false, true, start + 1), "started late: waits");
        assert!(!stroking(false, false, start), "not running");
        let begun: Vec<u64> = (start..start + 3 * STROKE_TICKS as u64)
            .filter(|&time| begins(time))
            .collect();
        assert_eq!(begun.len(), 3, "once a stroke: {begun:?}");
    }

    #[test]
    fn a_stopped_engine_finishes_its_stroke_and_rests() {
        let start = 2 * STROKE_TICKS as u64;
        let mut stroke = stroking(false, true, start);
        for time in start + 1..start + STROKE_TICKS as u64 {
            stroke = stroking(stroke, false, time);
            assert!(stroke, "still on its way at {time}");
        }
        stroke = stroking(stroke, false, start + STROKE_TICKS as u64);
        assert!(!stroke, "at rest when the next would begin");
    }

    #[test]
    fn the_piston_reaches_the_top_once_a_stroke() {
        let tops: Vec<u64> = (0..2 * STROKE_TICKS as u64)
            .filter(|&time| at_top(time))
            .collect();
        assert_eq!(tops.len(), 2, "once in each of two strokes: {tops:?}");
        assert_eq!(tops[0], TRAVEL as u64, "after rising");
    }

    /// The animated model paths that the two engine blocks register.
    const MODELS: [&str; 2] = [SPRING_MODEL, EMBER_MODEL];

    #[test]
    fn winding_at_either_end_keeps_the_plate_down() {
        assert_eq!(wind_target(0.0), LOW);
        assert_eq!(wind_target(LOW), 0.0);
        assert_eq!(wind_target(HIGH), 1.0);
        assert_eq!(wind_target(1.0), HIGH);
        let model = include_str!("../../assets/models/block/spring_piston.geo.json");
        assert!(
            model.contains("\"name\": \"crank\""),
            "the crank is on the block"
        );
    }

    #[test]
    fn both_directions_through_the_clip_make_the_same_stroke() {
        for model in MODELS {
            let path = assets().join(format!("animations/{model}.animation.json"));
            let json = std::fs::read_to_string(&path).expect("the piston animation exists");
            let clip: serde_json::Value =
                serde_json::from_str(&json).expect("the piston animation is JSON");
            let stroke = &clip["animations"][format!("animation.piston.{CLIP}")];
            let duration = STROKE_TICKS - REST;
            let lead = if model == SPRING_MODEL { WIND_TICKS } else { 0 };
            assert_eq!(
                stroke["animation_length"],
                seconds(duration + 2 * lead),
                "{model}: duration"
            );
            let positions = &stroke["bones"]["plate"]["position"];
            for (tick, height) in [(0, 0), (TRAVEL, 8), (TRAVEL + REST, 8), (duration, 0)] {
                let time = seconds(tick + lead).to_string();
                let time = if tick + lead == 0 { "0.0" } else { &time };
                assert_eq!(
                    positions[time],
                    serde_json::json!([0, height, 0]),
                    "{model}: the piston is at height {height} at {time}s"
                );
            }
            assert_eq!(
                positions.as_object().unwrap().len(),
                4,
                "{model}: four keys"
            );
        }
    }

    fn seconds(ticks: u32) -> f64 {
        f64::from(ticks) / 20.0
    }

    fn assets() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
    }

    /// The texels of the texture `name`, in rows of (red, green, blue, alpha).
    fn texels(name: &str) -> Vec<Vec<[u8; 4]>> {
        let path = assets().join(format!("textures/{name}.png"));
        let file = std::fs::File::open(&path).expect("the texture did not open");
        let decoder = png::Decoder::new(std::io::BufReader::new(file));
        let mut reader = decoder.read_info().expect("the texture is not a PNG");
        let size = reader
            .output_buffer_size()
            .expect("the texture is too large");
        let mut bytes = vec![0; size];
        let frame = reader
            .next_frame(&mut bytes)
            .expect("the texture did not decode");
        assert_eq!(frame.color_type, png::ColorType::Rgba, "{name}: with alpha");
        let row = |texels: &[u8]| texels.chunks(4).map(|t| [t[0], t[1], t[2], t[3]]).collect();
        bytes[..frame.buffer_size()]
            .chunks(frame.line_size)
            .map(row)
            .collect()
    }

    #[test]
    fn the_plate_is_clear_only_where_the_trunk_goes_through() {
        // Where the model's unwrap puts the 16 by 16 top and bottom, and the trunk's 8 by 8 in
        // them.
        let faces = [16, 32];
        let trunk = 4..12;
        for model in MODELS {
            let texels = texels(model);
            for (left, x, y) in faces
                .iter()
                .flat_map(|&left| (0..16).flat_map(move |x| (0..16).map(move |y| (left, x, y))))
            {
                let clear = texels[y][left + x][3] == 0;
                let in_trunk = trunk.contains(&x) && trunk.contains(&y);
                assert_eq!(clear, in_trunk, "{model} at {x}, {y} of the face at {left}");
            }
        }
    }

    #[test]
    fn the_resting_plate_sits_four_texels_above_the_block_floor() {
        for model in MODELS {
            let path = assets().join(format!("models/{model}.geo.json"));
            let json = std::fs::read_to_string(&path).expect("the piston model exists");
            let model: serde_json::Value =
                serde_json::from_str(&json).expect("the piston model is JSON");
            let plate = &model["minecraft:geometry"][0]["bones"][0]["cubes"][0];
            assert_eq!(
                plate["origin"],
                serde_json::json!([-8, 4, -8]),
                "sits on the base"
            );
            assert_eq!(
                plate["size"],
                serde_json::json!([16, 4, 16]),
                "fits its block"
            );
        }
    }
}

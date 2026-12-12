//! Stock for the workshop models. Boards run along the grain of the trough.
//! Uprights use the same oak without the seams between boards.

use super::processing::{GRANITE, OAK};
use super::{COPPER, IRON, Picture, Rgba, noise};

const STEEL: [Rgba; 4] = [
    [0x64, 0x66, 0x6a, 255],
    [0x82, 0x84, 0x89, 255],
    [0x96, 0x98, 0x9b, 255],
    [0xae, 0xb0, 0xb2, 255],
];

pub fn all() -> Vec<(&'static str, Picture)> {
    let mut boards = Picture::filled(OAK[0]);
    boards.each(|x, y, _| match y % 4 {
        0 => [0x68, 0x46, 0x28, 255],
        1 => [0xd6, 0xa2, 0x60, 255],
        _ => timber(x, y),
    });
    let mut post = Picture::filled(OAK[0]);
    post.each(|x, y, _| timber(y, x));
    vec![
        ("block/workshop_boards", boards),
        ("block/workshop_post", post),
        ("block/workshop_iron", Picture::surface(&IRON[..2], 353)),
        ("block/workshop_steel", Picture::surface(&STEEL[1..], 355)),
        ("block/workshop_copper", Picture::surface(&COPPER[2..], 357)),
        (
            "block/millstone_granite",
            Picture::surface(&GRANITE[1..], 359),
        ),
        ("block/workshop_bolt", bolt()),
        ("block/workshop_outlet", outlet()),
    ]
}

pub fn timber(x: usize, y: usize) -> Rgba {
    if noise(x / 4, y, 349).is_multiple_of(6) {
        OAK[1]
    } else {
        OAK[2 + noise(x, y, 351) as usize % 2]
    }
}

/// A square bolt on a dark iron keeper, repeated every four pixels.
fn bolt() -> Picture {
    let mut picture = Picture::filled(IRON[0]);
    picture.each(|x, y, _| match (x % 4, y % 4) {
        (1, 1) => STEEL[3],
        (2, 1) | (1, 2) => STEEL[2],
        (2, 2) => STEEL[0],
        (_, 0) => IRON[1],
        _ => IRON[0],
    });
    picture
}

fn outlet() -> Picture {
    let mut picture = Picture::filled(IRON[1]);
    picture.rect((0, 0), (4, 1), STEEL[3]);
    picture.rect((1, 1), (3, 3), [0x1d, 0x1b, 0x1a, 255]);
    picture
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    #[test]
    fn filling_the_vat_changes_only_its_window_and_surface() {
        let empty: Value =
            serde_json::from_str(include_str!("../../assets/models/block/leaching_vat.json"))
                .expect("empty vat model");
        let full: Value = serde_json::from_str(include_str!(
            "../../assets/models/block/leaching_vat_acid.json"
        ))
        .expect("full vat model");
        let shell = empty["elements"].as_array().expect("empty vat parts");
        let filled = full["elements"].as_array().expect("full vat parts");
        assert_eq!(filled.len(), shell.len() + 1);
        for part in shell {
            let other = filled
                .iter()
                .find(|other| other["name"] == part["name"])
                .expect("every part stays in place");
            if part["name"] == "sight_glass" {
                assert_eq!(part["from"], other["from"]);
                assert_eq!(part["to"], other["to"]);
                assert_eq!(part["faces"]["north"]["texture"], "#black");
                assert_eq!(other["faces"]["north"]["texture"], "#acid");
            } else {
                assert_eq!(part, other);
            }
        }
        assert!(filled.iter().any(|part| part["name"] == "sight_glass"));
        assert!(
            filled
                .iter()
                .any(|part| part["faces"]["up"]["texture"] == "#acid" && part["name"] == "acid")
        );
    }
}

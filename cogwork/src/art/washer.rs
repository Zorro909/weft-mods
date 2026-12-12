//! The picture of the washer's paddle: six oak blades on an iron axle. The open spokes
//! leave the water visible through the wheel.

use super::processing::OAK;
use super::workshop::timber;
use super::{CLEAR, IRON, Picture, Unwrap, noise};

/// The paddle's texture and where its model's unwrap puts each box: the blades, spokes, collars and axle.
const SIZE: (usize, usize) = (64, 32);
const BOARD: Unwrap = Unwrap::new((0, 0), (8, 2, 1));
const SPOKE: Unwrap = Unwrap::new((0, 4), (1, 6, 1));
const COLLAR: Unwrap = Unwrap::new((0, 12), (1, 4, 4));
const AXLE: Unwrap = Unwrap::new((24, 0), (14, 3, 3));

pub fn all() -> Vec<(&'static str, Picture)> {
    vec![("entity/washer_paddle", paddle())]
}

/// The paddle: oak boards rimmed in wet, dark oak, on an iron axle.
fn paddle() -> Picture {
    let mut picture = Picture::sized(SIZE.0, SIZE.1, CLEAR);
    BOARD.paint(&mut picture, timber);
    let rim = |x, y, edge| if edge { OAK[0] } else { timber(x, y) };
    BOARD.paint_caps(&mut picture, rim);
    AXLE.paint(&mut picture, |x, y| {
        if noise(x, y, 331).is_multiple_of(4) {
            IRON[1]
        } else {
            IRON[2]
        }
    });
    // The two iron pins line up with the spokes.
    BOARD.paint_ends(&mut picture, |x, y, edge| {
        if matches!(x % 9, 2 | 7) {
            if y == 1 { IRON[3] } else { IRON[1] }
        } else if edge && matches!(x % 9, 1 | 8) {
            OAK[0]
        } else {
            timber(x, y)
        }
    });
    SPOKE.paint(&mut picture, timber);
    COLLAR.paint(&mut picture, |_, _| IRON[1]);
    picture
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_box_of_the_paddle_is_painted() {
        let paddle = paddle();
        assert_ne!(paddle.get(2, 0)[3], 0, "the board's top");
        assert_ne!(paddle.get(5, 2)[3], 0, "its face");
        assert_ne!(paddle.get(1, 6)[3], 0, "the spoke");
        assert_ne!(paddle.get(5, 17)[3], 0, "the collar");
        assert_ne!(paddle.get(30, 4)[3], 0, "the axle");
    }
}

//! Lines of positions in the encoding of Google's polyline algorithm, which
//! MOTIS, HAFAS and `OpenTripPlanner` send the path of a leg in.

use crate::Coordinate;

/// The positions of an encoded line that has `precision` digits after the
/// decimal point. A text that breaks off or is no such line gives the
/// positions before the fault: a path is no reason to fail an answer.
pub(crate) fn decode(text: &str, precision: u8) -> Vec<Coordinate> {
    let scale = 10_f64.powi(i32::from(precision));
    let mut characters = text.bytes();
    let (mut latitude, mut longitude) = (0_i32, 0_i32);
    let mut path = Vec::new();
    // Each position is the difference to the one before.
    while let (Some(north), Some(east)) = (number(&mut characters), number(&mut characters)) {
        latitude = latitude.wrapping_add(north);
        longitude = longitude.wrapping_add(east);
        path.push(Coordinate {
            latitude: f64::from(latitude) / scale,
            longitude: f64::from(longitude) / scale,
        });
    }
    path
}

/// The next number: five bits per character from the lowest on, a sixth
/// bit that says whether more follow, and the sign in the lowest bit of all.
fn number(characters: &mut impl Iterator<Item = u8>) -> Option<i32> {
    let mut bits = 0_i64;
    for shift in (0..35).step_by(5) {
        let character = i64::from(characters.next()?.checked_sub(63)?);
        if character >= 64 {
            return None;
        }
        bits |= (character & 31) << shift;
        if character < 32 {
            let value = if bits & 1 == 1 {
                !(bits >> 1)
            } else {
                bits >> 1
            };
            return i32::try_from(value).ok();
        }
    }
    None
}

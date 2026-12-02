//! What an app needs to draw a trip on a map and to show line badges: the
//! path of a leg and the colors of a line.

use proptest::prelude::*;
use publictransport::{
    Coordinate, DeparturesQuery, HafasOptions, HttpRequest, HttpResponse, Leg, LegKind, Network,
    Protocol, Rgb, Trips, TripsQuery,
};
use serde_json::{Value, json};

const EFA: &[u8] = include_bytes!("fixtures/efa/vvo-trip.json");
const MOTIS: &[u8] = include_bytes!("fixtures/motis/transitous-plan.json");
const MOTIS_DEPARTURES: &[u8] = include_bytes!("fixtures/motis/transitous-stoptimes.json");
/// Two trips through Leipzig. The second rides tram 9, which goes on as tram
/// 10 from Connewitzer Kreuz: one section and one path for both lines.
const HAFAS: &[u8] = include_bytes!("fixtures/hafas/nasa-same-vehicle.json");
const HAFAS_COLORS: &[u8] = include_bytes!("fixtures/hafas/vbb-trip.json");
const OTP: &[u8] = include_bytes!("fixtures/otp/entur-trip-path.json");
const TRIAS: &[u8] = include_bytes!("fixtures/trias/vvo-trip-path.xml");
const OJP: &[u8] = include_bytes!("fixtures/ojp/vrr-trip-path.xml");

/// How far a path may start or end from the stop of its leg. The server
/// places a station elsewhere than its platform: by 46 m at Dresden-Neustadt
/// in the EFA recording. The shortest recorded ride ends 485 m from its
/// start, so a reversed path is farther off, as are swapped axes and a wrong
/// precision.
const NEAR_METERS: f64 = 100.0;

const WHITE: Rgb = rgb(255, 255, 255);

const fn rgb(red: u8, green: u8, blue: u8) -> Rgb {
    Rgb { red, green, blue }
}

/// A network with all that any protocol needs to build a request and to
/// parse an answer.
fn network(protocol: Protocol) -> Network {
    Network::new("test", "Test", "https://example.org/base", protocol)
        .with_timezone("Europe/Berlin")
        .with_requestor_ref("OpenService")
        .with_hafas(HafasOptions::new(
            r#"{"type":"WEB","id":"TEST"}"#,
            r#"{"type":"AID","aid":"test"}"#,
            "1.33",
        ))
}

fn respond(body: impl AsRef<[u8]>) -> HttpResponse {
    HttpResponse {
        status: 200,
        headers: Vec::new(),
        body: body.as_ref().to_vec(),
    }
}

#[expect(clippy::panic, reason = "an answer that cannot be read fails the test")]
fn trips(protocol: Protocol, body: impl AsRef<[u8]>) -> Trips {
    network(protocol)
        .parse_trips(&TripsQuery::new("a", "b"), &respond(body))
        .unwrap_or_else(|error| panic!("{protocol:?}: {error}"))
}

/// The legs that are rides, over all trips in their order.
fn rides(trips: &Trips) -> Vec<&Leg> {
    let legs = trips.trips.iter().flat_map(|trip| &trip.legs);
    legs.filter(|leg| matches!(leg.kind, LegKind::Transit { .. }))
        .collect()
}

/// Name, color and text color of the line of every ride.
fn badges(trips: &Trips) -> Vec<(&str, Option<Rgb>, Option<Rgb>)> {
    let legs = trips.trips.iter().flat_map(|trip| &trip.legs);
    legs.filter_map(Leg::line)
        .map(|line| (line.name.as_str(), line.color, line.text_color))
        .collect()
}

fn text(request: &HttpRequest) -> &str {
    std::str::from_utf8(request.body.as_deref().unwrap_or_default()).unwrap_or_default()
}

/// The MOTIS recording with other values in the first leg of its first trip.
fn motis_with(fields: &Value) -> String {
    let mut answer: Value = serde_json::from_slice(MOTIS).unwrap_or_default();
    if let (Some(leg), Some(fields)) = (
        answer
            .pointer_mut("/itineraries/0/legs/0")
            .and_then(Value::as_object_mut),
        fields.as_object(),
    ) {
        leg.extend(fields.clone());
    }
    answer.to_string()
}

/// Positions as an encoded polyline: per position and axis the difference
/// to the one before as an integer, its sign moved to the lowest bit, in
/// groups of five bits from the lowest, each plus 63 as a character.
fn polyline(positions: &[(i64, i64)]) -> String {
    let mut encoded = String::new();
    let mut before = (0, 0);
    for &(latitude, longitude) in positions {
        for difference in [latitude - before.0, longitude - before.1] {
            let mut rest = u64::try_from((difference << 1) ^ (difference >> 63)).unwrap_or(0);
            loop {
                let more = if rest >= 0x20 { 0x20 } else { 0 };
                let group = u8::try_from(rest & 0x1f).unwrap_or(0);
                encoded.push(char::from(63 + (group | more)));
                rest >>= 5;
                if more == 0 {
                    break;
                }
            }
        }
        before = (latitude, longitude);
    }
    encoded
}

/// A number of digits after the decimal point and positions all over the
/// globe as integers of that precision.
fn positions() -> impl Strategy<Value = (u32, Vec<(i64, i64)>)> {
    (5_u32..=6).prop_flat_map(|precision| {
        let unit = 10_i64.pow(precision);
        let position = (-90 * unit..=90 * unit, -180 * unit..=180 * unit);
        (Just(precision), prop::collection::vec(position, 1..20))
    })
}

/// The number of rides guards against a recording whose rides went missing.
/// In the HAFAS one it counts the ride that changes its line as two legs,
/// each with its own part of the path.
#[test]
fn every_ride_has_its_path_from_where_it_departs_to_where_it_arrives() {
    let answers = [
        (Protocol::Efa, EFA, 6),
        (Protocol::Motis, MOTIS, 7),
        (Protocol::HafasMgate, HAFAS, 3),
        (Protocol::OtpTransmodel, OTP, 3),
        (Protocol::Trias, TRIAS, 1),
        (Protocol::Ojp1, OJP, 1),
    ];
    for (protocol, body, count) in answers {
        let trips = trips(protocol, body);
        let rides = rides(&trips);
        assert_eq!(rides.len(), count, "{protocol:?}");
        for ride in rides {
            let ends = [
                (ride.path.first(), &ride.departure.stop),
                (ride.path.last(), &ride.arrival.stop),
            ];
            for (position, stop) in ends {
                let (Some(position), Some(at)) = (position, stop.coordinate) else {
                    unreachable!("{protocol:?}: no path or no position of {}", stop.name)
                };
                let distance = position.distance_meters(at);
                assert!(
                    distance < NEAR_METERS,
                    "{protocol:?}: {distance} m from {}",
                    stop.name
                );
            }
        }
    }
}

/// The server's path has 29 positions, and its eleventh is Connewitzer
/// Kreuz, where the line changes.
#[test]
fn rides_of_a_vehicle_that_changes_its_line_share_the_position_of_the_change() {
    let trips = trips(Protocol::HafasMgate, HAFAS);
    let [_, nine, ten] = rides(&trips)[..] else {
        unreachable!("tram 16, then tram 9 that becomes tram 10")
    };
    assert_eq!((nine.path.len(), ten.path.len()), (11, 19));
    assert_eq!(nine.path.last(), ten.path.first());
}

proptest! {
    /// The recordings are all from Europe and have one precision each, so
    /// they show neither a negative coordinate nor the other precision.
    #[test]
    fn encoded_polyline_gives_its_positions_at_the_precision_it_names(
        (precision, positions) in positions(),
    ) {
        let geometry = json!({
            "points": polyline(&positions),
            "precision": precision,
            "length": positions.len(),
        });
        let trips = trips(Protocol::Motis, motis_with(&json!({"legGeometry": geometry})));
        let path = trips.trips.first().and_then(|trip| trip.legs.first()).map(|leg| &leg.path);

        #[expect(clippy::cast_precision_loss, reason = "at most 180 with six more digits")]
        let degrees = |value: i64| value as f64 / f64::from(10_u32.pow(precision));
        let expected: Vec<_> = positions
            .iter()
            .map(|&(latitude, longitude)| Coordinate {
                latitude: degrees(latitude),
                longitude: degrees(longitude),
            })
            .collect();
        let path = path.filter(|path| path.len() == expected.len());
        prop_assert!(path.is_some(), "{} positions expected: {path:?}", expected.len());
        for (found, expected) in path.into_iter().flatten().zip(&expected) {
            let off = (found.latitude - expected.latitude)
                .abs()
                .max((found.longitude - expected.longitude).abs());
            prop_assert!(off < 1e-9, "{found:?} for {expected:?}");
        }
    }
}

/// `OpenTripPlanner` sends only the fields that the query names. The
/// requests of the other protocols are compared as a whole in their tests.
#[test]
fn opentripplanner_trips_query_asks_for_the_path_and_the_colors() {
    let request = network(Protocol::OtpTransmodel)
        .trips_request(&TripsQuery::new("a", "b"))
        .unwrap();
    let body: Value = serde_json::from_str(text(&request)).unwrap();
    let mut graphql = body["query"].as_str().unwrap_or_default().to_owned();
    graphql.retain(|character| !character.is_whitespace());
    for fields in ["pointsOnLink{points}", "presentation{colourtextColour}"] {
        assert!(graphql.contains(fields), "{fields} in {graphql}");
    }
}

/// A path only decorates a trip. The API of MOTIS has changed its precision
/// between versions, so a geometry of another shape is the likely case.
#[test]
fn path_that_cannot_be_read_is_empty_and_keeps_the_answer() {
    let answer = motis_with(&json!({"legGeometry": {"points": "_p~iF~ps|U"}}));
    let trips = trips(Protocol::Motis, answer);
    let first = trips.trips.first().and_then(|trip| trip.legs.first());
    assert_eq!(first.map(|leg| leg.path.len()), Some(0));
    assert_eq!(trips.trips.len(), 6);
}

#[test]
fn motis_lines_have_the_route_colors_in_trips_and_departures() {
    let trips = trips(Protocol::Motis, MOTIS);
    assert_eq!(
        badges(&trips).first(),
        Some(&("3", Some(rgb(0xe5, 0x00, 0x5a)), Some(WHITE)))
    );

    let departures = network(Protocol::Motis)
        .parse_departures(&DeparturesQuery::new("stop"), &respond(MOTIS_DEPARTURES))
        .unwrap();
    // Bus 400 is the one line of the recording without colors.
    for (name, colors) in [
        ("10", (Some(rgb(0xf9, 0xb0, 0x00)), Some(rgb(0, 0, 0)))),
        ("400", (None, None)),
    ] {
        let found: Vec<_> = departures
            .iter()
            .filter(|departure| departure.line.name == name)
            .map(|departure| (departure.line.color, departure.line.text_color))
            .collect();
        assert!(!found.is_empty(), "no departure of line {name}");
        assert!(found.iter().all(|found| *found == colors), "{found:?}");
    }
}

#[test]
fn color_is_written_as_css_does() {
    assert_eq!(rgb(0xe5, 0x00, 0x5a).hex(), "#e5005a");
}

/// The three rides are S-Bahn lines, whose shared icon is white on green.
#[test]
fn hafas_lines_have_the_colors_of_their_icon() {
    let trips = trips(Protocol::HafasMgate, HAFAS_COLORS);
    let colors: Vec<_> = badges(&trips)
        .into_iter()
        .map(|(_, color, text_color)| (color, text_color))
        .collect();
    assert_eq!(colors, [(Some(rgb(0, 145, 84)), Some(WHITE)); 3]);
}

#[test]
fn opentripplanner_lines_have_the_colors_of_their_presentation_if_it_has_any() {
    let trips = trips(Protocol::OtpTransmodel, OTP);
    assert_eq!(
        badges(&trips),
        [
            ("FLY2", None, None),
            ("R12", Some(rgb(0xdf, 0x20, 0x27)), Some(WHITE)),
            ("FLY1", None, None),
        ]
    );
}

/// A number parser takes the signs for digits, and cutting the text into
/// bytes splits the euro signs.
#[test]
fn color_that_is_not_six_hex_digits_is_none_and_keeps_the_answer() {
    let answer = motis_with(&json!({"routeColor": "+1+2+3", "routeTextColor": "€€"}));
    let trips = trips(Protocol::Motis, answer);
    assert_eq!(badges(&trips).first(), Some(&("3", None, None)));
    assert_eq!(trips.trips.len(), 6);
}

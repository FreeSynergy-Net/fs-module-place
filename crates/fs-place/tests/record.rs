//! The rules of a place.
//!
//! Pattern: Specification test – each rule of `PlaceRecord` and its parts, from outside.

use fs_place::{
    Bounds, License, PlaceField, PlaceName, PlaceProblem, PlaceRecord, Position, Radius, SearchTerm,
};
use fs_types::{GeoPoint, Location, RelativeTo};

fn point(lat: f64, lon: f64) -> GeoPoint {
    GeoPoint::from_lat_lon(lat, lon).unwrap()
}

fn bounds(lat: f64, lon: f64, metres: Option<u32>) -> Bounds {
    Bounds::around(&Position::new(
        point(lat, lon),
        metres.map(Radius::from_metres),
    ))
}

#[test]
fn a_place_needs_a_name_of_one_line() {
    assert_eq!(PlaceName::parse("  "), Err(PlaceProblem::NoName));
    assert!(PlaceName::parse("a\nb").is_err());
    assert!(PlaceName::parse(&"x".repeat(1025)).is_err());
    assert!(SearchTerm::parse("").is_err());
    assert_eq!(
        PlaceRecord::from_location(&Location::new()),
        Err(PlaceProblem::NoName)
    );
}

#[test]
fn a_radius_needs_coordinates_and_is_whole_metres() {
    assert_eq!(
        Position::from_parts(None, Some(Radius::from_metres(5))),
        Err(PlaceProblem::RadiusWithoutCoordinates)
    );
    for bad in ["-1", "+1", "1.5", "", "10 m", "4294967296"] {
        assert!(Radius::parse(bad).is_err(), "{bad}");
    }
    assert_eq!(Radius::parse("0").unwrap().metres(), 0);
}

#[test]
fn removing_the_coordinates_removes_the_radius() {
    let record = PlaceRecord::new(PlaceName::parse("Hall").unwrap())
        .unwrap()
        .with_position(Some(Position::new(
            point(50.0, 8.0),
            Some(Radius::from_metres(10)),
        )))
        .with_position(None);
    assert_eq!(record.position(), None);
    assert_eq!(record.bounds(), None);
}

#[test]
fn a_location_with_a_part_that_is_not_held_is_refused() {
    let named = Location::new().with_name("Room 1").unwrap();
    let cases = [
        (
            named
                .clone()
                .with_relative_to(Some(RelativeTo::Start))
                .unwrap(),
            PlaceField::RelativeTo,
        ),
        (
            named.clone().with_description("upstairs").unwrap(),
            PlaceField::Description,
        ),
        (
            named.clone().with_location_types(&["office"]).unwrap(),
            PlaceField::LocationTypes,
        ),
    ];
    for (location, field) in cases {
        assert_eq!(
            PlaceRecord::from_location(&location),
            Err(PlaceProblem::NotStored(field))
        );
    }
    assert!(PlaceRecord::from_location(&named).is_ok());
}

#[test]
fn a_licence_is_an_spdx_expression() {
    for good in ["ODbL-1.0", "CC-BY-4.0 OR MIT", "LicenseRef-city-data"] {
        assert!(License::parse(good).is_ok(), "{good}");
    }
    for bad in ["", "free", "https://example.org/licence"] {
        assert!(License::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_box_holds_the_circle() {
    let p = bounds(50.0, 8.0, None);
    assert_eq!(
        (p.west(), p.south(), p.east(), p.north()),
        (8.0, 50.0, 8.0, 50.0)
    );
    let c = bounds(50.0, 8.0, Some(1000));
    // 1000 m are at least 0.00898 degrees of latitude and 0.0139 degrees of longitude at 50 degrees north.
    assert!(c.north() - 50.0 >= 0.00898 && 50.0 - c.south() >= 0.00898);
    assert!(c.east() - 8.0 >= 0.0139 && 8.0 - c.west() >= 0.0139);
}

#[test]
fn the_box_crosses_the_antimeridian_and_covers_a_pole() {
    let a = bounds(0.0, 179.999, Some(1000));
    assert!(a.west() > a.east(), "{a:?}");
    let pole = bounds(90.0, 12.0, None);
    assert_eq!((pole.west(), pole.east()), (-180.0, 180.0));
    let near = bounds(89.999, 12.0, Some(1000));
    assert_eq!(
        (near.west(), near.east(), near.north()),
        (-180.0, 180.0, 90.0)
    );
}

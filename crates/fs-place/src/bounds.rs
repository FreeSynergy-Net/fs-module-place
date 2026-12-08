//! The box around a place, derived from its position.
//!
//! Pattern: Value object, computed (never typed in). The rules of the fs-maps box carry over: `west > east` means the box
//! crosses the antimeridian; a place that is only a pole is at every longitude.

use crate::Position;

/// The smallest radius of curvature of WGS 84 in metres (meridian at the equator). Dividing by it can only make the box
/// larger than the circle, never smaller.
const CURVATURE_MIN: f64 = 6_335_439.0;

/// Pattern: Value Object – degrees, WGS 84.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    west: f64,
    south: f64,
    east: f64,
    north: f64,
}

fn wrap(lon: f64) -> f64 {
    if lon > 180.0 {
        lon - 360.0
    } else if lon < -180.0 {
        lon + 360.0
    } else {
        lon
    }
}

impl Bounds {
    /// The box around the circle of `position` (a point when it has no radius).
    #[must_use]
    pub fn around(position: &Position) -> Self {
        let (lat, lon) = (position.point().lat(), position.point().lon());
        let angle = position
            .radius()
            .map_or(0.0, |r| f64::from(r.metres()) / CURVATURE_MIN);
        let south = (lat - angle.to_degrees()).max(-90.0);
        let north = (lat + angle.to_degrees()).min(90.0);
        // A circle that reaches a pole holds every longitude (as does the pole itself).
        let all_longitudes = north >= 90.0 || south <= -90.0;
        let (west, east) = if all_longitudes {
            (-180.0, 180.0)
        } else {
            let half = (angle.sin() / lat.to_radians().cos())
                .min(1.0)
                .asin()
                .to_degrees();
            (wrap(lon - half), wrap(lon + half))
        };
        Self {
            west,
            south,
            east,
            north,
        }
    }

    /// Western edge.
    #[must_use]
    pub fn west(&self) -> f64 {
        self.west
    }

    /// Southern edge.
    #[must_use]
    pub fn south(&self) -> f64 {
        self.south
    }

    /// Eastern edge; less than `west` for a box over the antimeridian.
    #[must_use]
    pub fn east(&self) -> f64 {
        self.east
    }

    /// Northern edge.
    #[must_use]
    pub fn north(&self) -> f64 {
        self.north
    }
}

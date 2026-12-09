//! What the history of a place keeps, and that it can be forgotten.
//!
//! Pattern: Scenario test over the real store, reading the log rows themselves.

mod common;

use std::fmt::Write;
use std::sync::Arc;
use std::sync::atomic::AtomicI64;

use common::{actor, open};
use fs_objects::v5::Store;
use fs_place::{
    PlaceError, PlaceName, PlaceRead, PlaceRecord, PlaceWrite, Position, StorePlaces, StoredPlace,
};
use fs_types::{Address, AddressKind, GeoPoint, ObjectId};

fn at(address: Address, latitude: f64) -> PlaceRecord {
    PlaceRecord::new(PlaceName::parse("Home").unwrap())
        .unwrap()
        .with_address(Some(address))
        .with_position(Some(Position::new(
            GeoPoint::new(latitude, 8.25, None, None).unwrap(),
            None,
        )))
}

fn town(name: &str) -> Address {
    Address::new(&[(AddressKind::Locality, name)], "DE", "").unwrap()
}

async fn change(places: &StorePlaces, old: &StoredPlace, record: PlaceRecord) -> StoredPlace {
    places
        .update(&actor(), old.id, old.revision, record)
        .await
        .unwrap()
}

/// Every row of the log, as text.
async fn log_of(path: &str) -> String {
    let store = Store::open(path, 1_800_000_000_000).await.unwrap();
    let c = store.read().await;
    let mut out = String::new();
    for table in ["activity", "activity_change"] {
        let rows = c
            .query(&format!("SELECT * FROM {table}"), Vec::new())
            .await
            .unwrap();
        for row in rows {
            writeln!(out, "{row:?}").unwrap();
        }
    }
    out
}

#[tokio::test]
async fn forgetting_the_history_drops_old_addresses_and_coordinates_of_a_living_place() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("place.db");
    let path = path.to_str().unwrap();
    let time = Arc::new(AtomicI64::new(1_800_000_000_000));
    let now = {
        let places = open(path, &time).await;
        let made = places
            .create(&actor(), at(town("Oldtown"), 51.5))
            .await
            .unwrap();
        change(&places, &made, at(town("Newtown"), 49.5)).await
    };
    let before = log_of(path).await;
    assert!(
        before.contains("Oldtown") && before.contains("51.5"),
        "{before}"
    );
    {
        let places = open(path, &time).await;
        places.forget_history(&actor(), now.id).await.unwrap();
        assert_eq!(places.get(now.id).await.unwrap(), Some(now.clone()));
        let nobody: ObjectId = "01900000-0000-7000-8000-000000000009".parse().unwrap();
        assert_eq!(
            places.forget_history(&actor(), nobody).await,
            Err(PlaceError::NotFound(nobody))
        );
    }
    let after = log_of(path).await;
    for gone in ["Oldtown", "51.5"] {
        assert!(!after.contains(gone), "{after}");
    }
}

#[tokio::test]
async fn a_change_of_the_address_that_looks_the_same_is_in_the_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("place.db");
    let path = path.to_str().unwrap();
    let time = Arc::new(AtomicI64::new(1_800_000_000_000));
    let parts = [(AddressKind::Locality, "Town")];
    let other = [(AddressKind::Region, "Town")];
    let full = "Care of the porter";
    // Each step differs from the one before in one thing `display()` does not show.
    let steps = [
        Address::new(&parts, "DE", full).unwrap(),
        Address::new(&parts, "AT", full).unwrap(),
        Address::new(&other, "AT", full).unwrap(),
        Address::new(&other, "AT", "Town").unwrap(),
        Address::new(&other, "AT", "").unwrap(),
    ];
    {
        let places = open(path, &time).await;
        let mut now = places
            .create(&actor(), at(steps[0].clone(), 50.0))
            .await
            .unwrap();
        for address in &steps[1..] {
            now = change(&places, &now, at(address.clone(), 50.0)).await;
        }
    }
    let store = Store::open(path, 1_800_000_000_000).await.unwrap();
    let c = store.read().await;
    let rows = c
        .query(
            "SELECT 1 FROM activity_change WHERE field = 'address'",
            Vec::new(),
        )
        .await
        .unwrap();
    assert_eq!(rows.len(), steps.len() - 1);
}

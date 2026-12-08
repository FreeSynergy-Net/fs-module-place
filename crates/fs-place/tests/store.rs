//! The repository over the v5 store.
//!
//! Pattern: Scenario test over the real store (file and memory).

use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use fs_objects::v5::{Clock, Store};
use fs_place::{
    License, PageSize, PlaceError, PlaceName, PlaceRead, PlaceRecord, PlaceWrite, Position,
    Provenance, Radius, SearchTerm, StorePlaces,
};
use fs_types::{
    Address, AddressKind, BasicValue, GeoPoint, Link, ObjectName, PersonArt, PersonRef, Reference,
    Revision,
};

const DAY: i64 = 86_400_000;

fn actor() -> PersonRef {
    PersonRef {
        id: Reference::parse("urn:uuid:01900000-0000-7000-8000-000000000001").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

async fn open(path: &str, time: &Arc<AtomicI64>) -> StorePlaces {
    let clock = Clock::from_counter(time.clone());
    let store = Store::open(path, clock.now()).await.unwrap();
    StorePlaces::over(store, clock).await.unwrap()
}

async fn memory() -> (StorePlaces, Arc<AtomicI64>) {
    let time = Arc::new(AtomicI64::new(1_800_000_000_000));
    (open(":memory:", &time).await, time)
}

fn named(name: &str) -> PlaceRecord {
    PlaceRecord::new(PlaceName::parse(name).unwrap()).unwrap()
}

fn full(name: &str, address: Address) -> PlaceRecord {
    named(name)
        .with_address(Some(address))
        .with_position(Some(Position::new(
            GeoPoint::new(50.1109, 8.6821, Some(112.0), Some(5.0)).unwrap(),
            Some(Radius::from_metres(30)),
        )))
        .with_provenance(
            Provenance::new()
                .with_origin(Some(
                    Link::parse("https://www.openstreetmap.org/node/1").unwrap(),
                ))
                .with_attribution(Some(ObjectName::parse("attribution.osm").unwrap()))
                .with_license(Some(License::parse("ODbL-1.0").unwrap())),
        )
}

fn size(n: u32) -> PageSize {
    PageSize(NonZeroU32::new(n).unwrap())
}

#[tokio::test]
async fn every_field_comes_back_as_it_was_written_after_a_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("place.db");
    let path = path.to_str().unwrap();
    let time = Arc::new(AtomicI64::new(1_800_000_000_000));
    let parts = [
        (AddressKind::Name, "Main Street"),
        (AddressKind::Number, "1"),
        (AddressKind::Locality, "Town"),
    ];
    let addresses = [
        Address::new(&parts, "DE", "").unwrap(),
        Address::new(&parts, "", "Main Street 1\nTown").unwrap(),
        Address::new(&parts, "", "Main Street, 1, Town").unwrap(),
        Address::new(&[], "", "[1,2]").unwrap(),
    ];
    let mut written = Vec::new();
    {
        let places = open(path, &time).await;
        for (i, a) in addresses.into_iter().enumerate() {
            let record = full(&format!("{{place}} {i}"), a);
            written.push(places.create(&actor(), record).await.unwrap());
        }
        written.push(places.create(&actor(), named("bare")).await.unwrap());
    }
    let places = open(path, &time).await;
    for w in written {
        assert_eq!(places.get(w.id).await.unwrap(), Some(w));
    }
}

#[tokio::test]
async fn an_update_needs_the_current_revision_and_replaces_the_address() {
    let (places, _) = memory().await;
    let address = Address::new(&[(AddressKind::Locality, "Town")], "DE", "").unwrap();
    let made = places
        .create(&actor(), full("Hall", address))
        .await
        .unwrap();
    let changed = places
        .update(&actor(), made.id, made.revision, named("New hall"))
        .await
        .unwrap();
    assert_eq!(changed.revision, Revision(2));
    assert_eq!(places.get(made.id).await.unwrap(), Some(changed));
    let late = places
        .update(&actor(), made.id, made.revision, named("Late"))
        .await;
    assert_eq!(
        late,
        Err(PlaceError::Changed {
            current: Revision(2)
        })
    );
    let still = places.get(made.id).await.unwrap().unwrap();
    assert_eq!(still.record.name().as_str(), "New hall");
}

#[tokio::test]
async fn list_and_search_are_ordered_paged_and_ignore_capitals() {
    let (places, _) = memory().await;
    for name in ["Zoo", "Äpfel Hof", "bakery", "Bakery Two"] {
        places.create(&actor(), named(name)).await.unwrap();
    }
    let names = |p: &fs_types::Page<fs_place::StoredPlace>| {
        p.items
            .iter()
            .map(|s| s.record.name().as_str().to_owned())
            .collect::<Vec<_>>()
    };
    let first = places.list(None, size(2)).await.unwrap();
    assert_eq!(names(&first), ["bakery", "Bakery Two"]);
    let rest = places.list(first.next.as_ref(), size(2)).await.unwrap();
    assert_eq!(names(&rest), ["Zoo", "Äpfel Hof"]);
    assert_eq!(rest.next, None);
    let term = |t| SearchTerm::parse(t).unwrap();
    let found = places.search(&term("BAKE"), None, size(10)).await.unwrap();
    assert_eq!(names(&found), ["bakery", "Bakery Two"]);
    let umlaut = places.search(&term("äPF"), None, size(10)).await.unwrap();
    assert_eq!(names(&umlaut), ["Äpfel Hof"]);
    // Characters that mean something to SQL are only characters.
    for odd in ["%", "_", "'"] {
        let none = places.search(&term(odd), None, size(10)).await.unwrap();
        assert!(none.items.is_empty(), "{odd}");
    }
    let bad = places
        .list(Some(&fs_types::PageCursor("x".into())), size(1))
        .await;
    assert!(matches!(bad, Err(PlaceError::BadCursor)));
}

#[tokio::test]
async fn a_deleted_place_is_gone_for_reading_and_later_for_good() {
    let (places, time) = memory().await;
    let made = places.create(&actor(), named("Gone")).await.unwrap();
    places
        .delete(&actor(), made.id, made.revision)
        .await
        .unwrap();
    assert_eq!(places.get(made.id).await.unwrap(), None);
    let listed = places.list(None, size(5)).await.unwrap();
    assert_eq!(listed.items.len(), 0);
    let term = SearchTerm::parse("gone").unwrap();
    let found = places.search(&term, None, size(5)).await.unwrap();
    assert_eq!(found.items.len(), 0);
    let again = places.delete(&actor(), made.id, Revision(2)).await;
    assert_eq!(again, Err(PlaceError::NotFound(made.id)));
    let write = places
        .update(&actor(), made.id, Revision(2), named("Back"))
        .await;
    assert_eq!(write, Err(PlaceError::NotFound(made.id)));
    assert_eq!(places.forget_expired(&actor()).await.unwrap(), 0);
    time.fetch_add(31 * DAY, Ordering::SeqCst);
    assert_eq!(places.forget_expired(&actor()).await.unwrap(), 1);
}

#[tokio::test]
async fn forgetting_for_good_leaves_no_row_of_the_place_not_even_in_the_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("place.db");
    let path = path.to_str().unwrap();
    let time = Arc::new(AtomicI64::new(1_800_000_000_000));
    {
        let places = open(path, &time).await;
        let address = Address::new(&[(AddressKind::Locality, "Town")], "DE", "").unwrap();
        let made = places
            .create(&actor(), full("Home", address))
            .await
            .unwrap();
        let changed = places
            .update(
                &actor(),
                made.id,
                made.revision,
                full("Home", {
                    Address::new(&[(AddressKind::Locality, "City")], "DE", "").unwrap()
                }),
            )
            .await
            .unwrap();
        places
            .delete(&actor(), made.id, changed.revision)
            .await
            .unwrap();
        time.fetch_add(31 * DAY, Ordering::SeqCst);
        assert_eq!(places.forget_expired(&actor()).await.unwrap(), 1);
    }
    let store = Store::open(path, time.load(Ordering::SeqCst))
        .await
        .unwrap();
    let c = store.read().await;
    for table in [
        "objects",
        "place_record",
        "place_address",
        "activity",
        "activity_change",
    ] {
        let rows = c
            .query(&format!("SELECT 1 FROM {table}"), Vec::new())
            .await
            .unwrap();
        assert!(rows.is_empty(), "{table} still has rows");
    }
}

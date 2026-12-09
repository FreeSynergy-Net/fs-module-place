//! A failure of the store leaves as a code; the engine's words stay local.
//!
//! Pattern: Scenario test over the real store.

mod common;

use std::sync::Arc;
use std::sync::atomic::AtomicI64;

use common::{actor, open};
use fs_objects::v5::spec::{Col, Logical, Table};
use fs_objects::v5::{Clock, Domain, Step, Store};
use fs_place::{
    DOMAIN, FaultCode, PlaceError, PlaceName, PlaceRead, PlaceRecord, PlaceWrite, StoreFault,
    StorePlaces,
};

fn fault(error: PlaceError) -> StoreFault {
    let shown = error.to_string();
    let debugged = format!("{error:?}");
    let PlaceError::Unavailable(fault) = error else {
        panic!("{shown}");
    };
    assert_eq!(shown, format!("unavailable: {}", fault.code().as_str()));
    let words = fault.detail().for_local_log();
    assert!(!words.is_empty() && !debugged.contains(words), "{debugged}");
    fault
}

const OTHER: &[Table] = &[Table {
    name: "other_thing",
    cols: &[Col::req("id", Logical::Text)],
    constraints: &["PRIMARY KEY (id)"],
    indexes: &[],
}];

#[tokio::test]
async fn the_store_of_another_program_is_foreign() {
    let store = Store::open(":memory:", 1).await.unwrap();
    let other = Domain::new("other", "another program", OTHER, &[Step::Create(OTHER)]);
    store.register_domain(&other, 1).await.unwrap();
    let clock = Clock::from_counter(Arc::new(AtomicI64::new(2)));
    let refused = StorePlaces::over(store, clock).await.err().unwrap();
    let fault = fault(refused);
    assert_eq!(fault.code(), FaultCode::ForeignStore);
    assert!(fault.detail().for_local_log().contains(DOMAIN.prefix));
}

#[tokio::test]
async fn a_row_that_does_not_read_back_is_damaged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("place.db");
    let path = path.to_str().unwrap();
    let time = Arc::new(AtomicI64::new(1_800_000_000_000));
    let record = PlaceRecord::new(PlaceName::parse("Hall").unwrap()).unwrap();
    let made = open(path, &time)
        .await
        .create(&actor(), record)
        .await
        .unwrap();
    {
        let store = Store::open(path, 1_800_000_000_000).await.unwrap();
        let c = store.begin().await.unwrap();
        let done = c
            .run("UPDATE place_record SET coordinates = 'nowhere'")
            .await;
        c.finish(done).await.unwrap();
    }
    let error = open(path, &time).await.get(made.id).await.unwrap_err();
    assert_eq!(fault(error).code(), FaultCode::DamagedRow);
}

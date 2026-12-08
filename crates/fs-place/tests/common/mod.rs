//! What the store tests share.
//!
//! Pattern: Object Mother – the actor and a store with a clock the test moves.

use std::sync::Arc;
use std::sync::atomic::AtomicI64;

use fs_objects::v5::{Clock, Store};
use fs_place::StorePlaces;
use fs_types::{PersonArt, PersonRef, Reference};

pub fn actor() -> PersonRef {
    PersonRef {
        id: Reference::parse("urn:uuid:01900000-0000-7000-8000-000000000001").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

pub async fn open(path: &str, time: &Arc<AtomicI64>) -> StorePlaces {
    let clock = Clock::from_counter(time.clone());
    let store = Store::open(path, clock.now()).await.unwrap();
    StorePlaces::over(store, clock).await.unwrap()
}

pub async fn memory() -> (StorePlaces, Arc<AtomicI64>) {
    let time = Arc::new(AtomicI64::new(1_800_000_000_000));
    (open(":memory:", &time).await, time)
}

//! Review point S5: a column added later is no break. The tables of version 1 stay frozen; step 2 adds a nullable column at
//! the end, and what version 1 wrote is still there.
//!
//! Pattern: Migration test against the real store.

use fs_objects::v5::spec::{Col, Logical, Table};
use fs_objects::v5::{Domain, Error, Step, Store};
use fs_place::DOMAIN;

const ADD: &str = "ALTER TABLE place_record ADD COLUMN description TEXT";

#[tokio::test]
async fn a_later_column_is_a_new_step_and_keeps_the_rows() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("place.db");
    let path = path.to_str().unwrap();
    let record = DOMAIN.tables[0];
    let id = "01900000-0000-7000-8000-000000000002";
    {
        let store = Store::open(path, 1).await.unwrap();
        store.register_domain(&DOMAIN, 1).await.unwrap();
        let c = store.begin().await.unwrap();
        // The envelope is not what is tested here: foreign keys wait, the row goes in alone.
        let r = async {
            c.run("PRAGMA defer_foreign_keys = ON").await?;
            c.run(&format!(
                "INSERT INTO objects (id, type, name, name_sort, attributed_to_id, attributed_to_art, published, updated, rev) \
                 VALUES ('{id}', 'Place', 'Hall', 'hall', 'urn:uuid:{id}', 'person', 1, 1, 1)"
            ))
            .await?;
            c.run(&format!(
                "INSERT INTO place_record (id, name) VALUES ('{id}', 'Hall')"
            ))
            .await
        }
        .await;
        c.finish(r).await.unwrap();
    }
    let mut cols = record.cols.to_vec();
    cols.push(Col::opt("description", Logical::FreeText));
    let tables: &'static [Table] = Box::leak(Box::new([
        Table {
            cols: cols.leak(),
            ..record
        },
        DOMAIN.tables[1],
    ]));
    let steps: &'static [Step] = Box::leak(Box::new([DOMAIN.steps[0], Step::Sql(ADD)]));
    let next = Domain::new(DOMAIN.prefix, DOMAIN.about, tables, steps);
    {
        let store = Store::open(path, 2).await.unwrap();
        store.register_domain(&next, 2).await.unwrap();
        let c = store.read().await;
        let rows = c
            .query("SELECT name, description FROM place_record", Vec::new())
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
    }
    // The older version refuses the newer file instead of guessing.
    let store = Store::open(path, 3).await.unwrap();
    let old = store.register_domain(&DOMAIN, 3).await;
    assert!(matches!(old, Err(Error::Newer { .. })), "{old:?}");
}

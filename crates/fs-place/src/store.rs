//! Places in a v5 store.
//!
//! Pattern: Adapter – [`StorePlaces`] is [`PlaceRead`] and [`PlaceWrite`] over `fs_objects::v5`: envelope (revision, trash),
//! typed history and the tables of [`crate::DOMAIN`], one transaction per write.

use async_trait::async_trait;
use fs_objects::v5::codec::{id_value, int, text};
use fs_objects::v5::log::{self, FieldChange, Kind};
use fs_objects::v5::log_codec::LogValue;
use fs_objects::v5::{Clock, Conn, Store, envelope, new_id, purge};
use fs_types::{ObjectId, Page, PageCursor, PersonRef, Revision};
use turso::Value;

use crate::rows::{SELECT, read, store_error, write};
use crate::{
    DOMAIN, PageSize, PlaceError, PlaceRead, PlaceRecord, PlaceWrite, SearchTerm, StoredPlace,
};

/// The AS2 type of the envelope.
const AS2_TYPE: &str = "Place";

/// Pattern: Adapter – the store of one installation's places.
pub struct StorePlaces {
    store: Store,
    clock: Clock,
}

/// The changed fields of a place, as history rows.
fn changes(old: &PlaceRecord, new: &PlaceRecord) -> Vec<FieldChange> {
    old.field_texts()
        .into_iter()
        .zip(new.field_texts())
        .filter(|(a, b)| a.1 != b.1)
        .map(|((field, old), (_, new))| FieldChange {
            field: field.as_str().to_owned(),
            row_key: None,
            old: old.map(LogValue::Text),
            new: new.map(LogValue::Text),
        })
        .collect()
}

async fn one(c: &Conn<'_>, id: ObjectId) -> Result<Option<StoredPlace>, PlaceError> {
    let rows = c
        .query(&format!("{SELECT} AND p.id = ?"), vec![id_value(id)])
        .await
        .map_err(store_error)?;
    match rows.first() {
        Some(row) => read(c, row).await.map(Some),
        None => Ok(None),
    }
}

impl StorePlaces {
    /// Over an opened store (the caller chose the file, and whether it is encrypted); registers the tables of the module.
    ///
    /// # Errors
    /// `Unavailable` when the store belongs to another program, is newer than this version, or a step fails.
    pub async fn over(store: Store, clock: Clock) -> Result<Self, PlaceError> {
        store
            .register_domain(&DOMAIN, clock.now())
            .await
            .map_err(store_error)?;
        Ok(Self { store, clock })
    }

    async fn page(
        &self,
        term: Option<&SearchTerm>,
        after: Option<&PageCursor>,
        size: PageSize,
    ) -> Result<Page<StoredPlace>, PlaceError> {
        let offset: u32 = after
            .map(|c| c.0.parse().map_err(|_| PlaceError::BadCursor))
            .transpose()?
            .unwrap_or(0);
        let size = size.0.get();
        let mut sql = SELECT.to_owned();
        let mut params: Vec<Value> = Vec::new();
        if let Some(term) = term {
            sql.push_str(" AND instr(o.name_sort, ?) > 0");
            params.push(text(&term.key()));
        }
        // One more than asked for says whether another page follows.
        sql.push_str(" ORDER BY o.name_sort, o.id LIMIT ? OFFSET ?");
        params.push(int(i64::from(size) + 1));
        params.push(int(i64::from(offset)));
        let c = self.store.read().await;
        let rows = c.query(&sql, params).await.map_err(store_error)?;
        let mut items = Vec::new();
        for row in rows.iter().take(size as usize) {
            items.push(read(&c, row).await?);
        }
        let next = (rows.len() > size as usize)
            .then(|| offset.checked_add(size))
            .flatten()
            .map(|n| PageCursor(n.to_string()));
        Ok(Page { items, next })
    }
}

#[async_trait]
impl PlaceRead for StorePlaces {
    async fn get(&self, id: ObjectId) -> Result<Option<StoredPlace>, PlaceError> {
        one(&self.store.read().await, id).await
    }

    async fn list(
        &self,
        after: Option<&PageCursor>,
        size: PageSize,
    ) -> Result<Page<StoredPlace>, PlaceError> {
        self.page(None, after, size).await
    }

    async fn search(
        &self,
        term: &SearchTerm,
        after: Option<&PageCursor>,
        size: PageSize,
    ) -> Result<Page<StoredPlace>, PlaceError> {
        self.page(Some(term), after, size).await
    }
}

#[async_trait]
impl PlaceWrite for StorePlaces {
    async fn create(
        &self,
        actor: &PersonRef,
        record: PlaceRecord,
    ) -> Result<StoredPlace, PlaceError> {
        let now = self.clock.now();
        let id = new_id(now).map_err(store_error)?;
        let c = self.store.begin().await.map_err(store_error)?;
        let done = async {
            envelope::insert(&c, id, AS2_TYPE, record.name().as_str(), actor, now)
                .await
                .map_err(store_error)?;
            write(&c, id, &record).await?;
            log::log(&c, id, Kind::Create, actor, now, &[])
                .await
                .map_err(store_error)
        }
        .await;
        finish(c, done).await?;
        Ok(StoredPlace {
            id,
            revision: Revision(1),
            record,
        })
    }

    async fn update(
        &self,
        actor: &PersonRef,
        id: ObjectId,
        expected: Revision,
        record: PlaceRecord,
    ) -> Result<StoredPlace, PlaceError> {
        let now = self.clock.now();
        let c = self.store.begin().await.map_err(store_error)?;
        let done = async {
            let old = one(&c, id).await?.ok_or(PlaceError::NotFound(id))?;
            let revision = envelope::bump(&c, id, expected, Some(record.name().as_str()), now)
                .await
                .map_err(store_error)?;
            write(&c, id, &record).await?;
            log::log(
                &c,
                id,
                Kind::Update,
                actor,
                now,
                &changes(&old.record, &record),
            )
            .await
            .map_err(store_error)?;
            Ok(revision)
        }
        .await;
        let revision = finish(c, done).await?;
        Ok(StoredPlace {
            id,
            revision,
            record,
        })
    }

    async fn delete(
        &self,
        actor: &PersonRef,
        id: ObjectId,
        expected: Revision,
    ) -> Result<(), PlaceError> {
        let now = self.clock.now();
        let c = self.store.begin().await.map_err(store_error)?;
        let done = async {
            // Only a place of this module, and only a living one.
            one(&c, id).await?.ok_or(PlaceError::NotFound(id))?;
            envelope::trash(&c, id, expected, now)
                .await
                .map_err(store_error)?;
            log::log(&c, id, Kind::Delete, actor, now, &[])
                .await
                .map_err(store_error)
        }
        .await;
        finish(c, done).await
    }

    async fn forget_history(&self, _actor: &PersonRef, id: ObjectId) -> Result<(), PlaceError> {
        let c = self.store.begin().await.map_err(store_error)?;
        let done = async {
            // Only a place of this module, and only a living one.
            one(&c, id).await?.ok_or(PlaceError::NotFound(id))?;
            log::purge_log(&c, id).await.map_err(store_error)
        }
        .await;
        finish(c, done).await
    }

    async fn forget_expired(&self, actor: &PersonRef) -> Result<usize, PlaceError> {
        let now = self.clock.now();
        let c = self.store.begin().await.map_err(store_error)?;
        let done = purge::sweep(&c, &DOMAIN, now, actor)
            .await
            .map(|s| s.objects)
            .map_err(store_error);
        finish(c, done).await
    }
}

/// Commit on `Ok`; on `Err` roll back and give the error of the module back unchanged.
async fn finish<T>(c: Conn<'_>, done: Result<T, PlaceError>) -> Result<T, PlaceError> {
    match done {
        Ok(v) => c.finish(Ok(v)).await.map_err(store_error),
        Err(e) => {
            let rolled: fs_objects::v5::Result<()> =
                Err(fs_objects::v5::Error::Unavailable(String::new()));
            let _ = c.finish(rolled).await;
            Err(e)
        }
    }
}

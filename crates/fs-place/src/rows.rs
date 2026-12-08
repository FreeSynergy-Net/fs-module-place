//! Between a [`PlaceRecord`] and its rows.
//!
//! Pattern: Adapter – typed values to engine values and back; what is read back goes through the same constructors as input,
//! so a damaged row is an error, never a half place.

use fs_objects::v5::Conn;
use fs_objects::v5::codec::Row;
use fs_objects::v5::codec::{
    get_id, get_int, get_opt_int, get_opt_text, get_text, id_value, int, opt_int, opt_text, text,
};
use fs_types::{Address, AddressKind, BasicValue, GeoPoint, Link, ObjectId, ObjectName, Revision};
use turso::Value;

use crate::tables::{ADDRESS, RECORD};
use crate::{
    License, PlaceError, PlaceName, PlaceRecord, Position, Provenance, Radius, StoredPlace,
};

/// The columns a read selects: revision first, then `place_record` in order up to the licence.
pub(crate) const SELECT: &str = "SELECT o.rev, p.id, p.name, p.address_full, p.address_country, p.coordinates, p.radius, \
     p.origin, p.attribution, p.license FROM objects o JOIN place_record p ON p.id = o.id WHERE o.deleted IS NULL";

pub(crate) fn store_error(e: fs_objects::v5::Error) -> PlaceError {
    use fs_objects::v5::Error as E;
    match e {
        E::NotFound(id) => PlaceError::NotFound(id),
        E::Changed { current } => PlaceError::Changed { current },
        other => PlaceError::Unavailable(other.to_string()),
    }
}

fn damaged<E>(_: E) -> PlaceError {
    PlaceError::Unavailable("damaged row: place".to_owned())
}

/// The `full` text to keep: none when the components alone give the very same address back.
fn full_of(address: &Address) -> Option<String> {
    let parts: Vec<(AddressKind, &str)> = address
        .components()
        .iter()
        .map(|(k, v)| (k.clone(), v.as_str()))
        .collect();
    let from_parts = Address::new(&parts, address.country_code(), "");
    (from_parts.ok().as_ref() != Some(address)).then(|| address.display())
}

/// Write the row of a place and replace its address components (inside the caller's transaction).
pub(crate) async fn write(c: &Conn<'_>, id: ObjectId, r: &PlaceRecord) -> Result<(), PlaceError> {
    let address = r.location().address();
    let position = r.position();
    let bounds = r.bounds();
    let provenance = r.provenance();
    let real = |v: Option<f64>| v.map_or(Value::Null, Value::Real);
    let row = vec![
        id_value(id),
        text(r.name().as_str()),
        opt_text(address.and_then(full_of).as_deref()),
        opt_text(address.map(Address::country_code).filter(|c| !c.is_empty())),
        opt_text(position.map(|p| p.point().to_geo_uri()).as_deref()),
        opt_int(
            position
                .and_then(|p| p.radius())
                .map(|r| i64::from(r.metres())),
        ),
        opt_text(provenance.origin().map(BasicValue::canonical).as_deref()),
        opt_text(provenance.attribution().map(ObjectName::as_str)),
        opt_text(provenance.license().map(License::as_str)),
        real(bounds.map(|b| b.west())),
        real(bounds.map(|b| b.south())),
        real(bounds.map(|b| b.east())),
        real(bounds.map(|b| b.north())),
    ];
    c.upsert(&RECORD, &["id"], row).await.map_err(store_error)?;
    c.exec(
        "DELETE FROM place_address WHERE place = ?",
        vec![id_value(id)],
    )
    .await
    .map_err(store_error)?;
    let components = address.map(Address::components).unwrap_or_default();
    for (seq, (kind, value)) in components.iter().enumerate() {
        let row = vec![
            id_value(id),
            int(i64::try_from(seq).map_err(damaged)?),
            text(kind.as_str()),
            text(value),
        ];
        c.insert(&ADDRESS, row).await.map_err(store_error)?;
    }
    Ok(())
}

async fn address_of(
    c: &Conn<'_>,
    id: ObjectId,
    full: Option<String>,
    country: Option<String>,
) -> Result<Option<Address>, PlaceError> {
    let rows = c
        .query(
            "SELECT kind, value FROM place_address WHERE place = ? ORDER BY seq",
            vec![id_value(id)],
        )
        .await
        .map_err(store_error)?;
    let mut parts = Vec::with_capacity(rows.len());
    for r in &rows {
        parts.push((
            AddressKind::from_text(&get_text(r, 0).map_err(store_error)?),
            get_text(r, 1).map_err(store_error)?,
        ));
    }
    if parts.is_empty() && full.is_none() {
        return Ok(None);
    }
    let parts: Vec<(AddressKind, &str)> =
        parts.iter().map(|(k, v)| (k.clone(), v.as_str())).collect();
    Address::new(
        &parts,
        country.as_deref().unwrap_or_default(),
        full.as_deref().unwrap_or_default(),
    )
    .map(Some)
    .map_err(damaged)
}

/// The place of one row of [`SELECT`].
pub(crate) async fn read(c: &Conn<'_>, row: &Row) -> Result<StoredPlace, PlaceError> {
    let opt = |i| get_opt_text(row, i).map_err(store_error);
    let revision = u64::try_from(get_int(row, 0).map_err(store_error)?).map_err(damaged)?;
    let id = get_id(row, 1).map_err(store_error)?;
    let name = PlaceName::parse(&get_text(row, 2).map_err(store_error)?).map_err(damaged)?;
    let address = address_of(c, id, opt(3)?, opt(4)?).await?;
    let point = opt(5)?
        .map(|t| GeoPoint::from_geo_uri(&t).map_err(damaged))
        .transpose()?;
    let radius = get_opt_int(row, 6)
        .map_err(store_error)?
        .map(|m| u32::try_from(m).map(Radius::from_metres).map_err(damaged))
        .transpose()?;
    let provenance = Provenance::new()
        .with_origin(
            opt(7)?
                .map(|t| Link::parse(&t).map_err(damaged))
                .transpose()?,
        )
        .with_attribution(
            opt(8)?
                .map(|t| ObjectName::parse(&t).map_err(damaged))
                .transpose()?,
        )
        .with_license(
            opt(9)?
                .map(|t| License::parse(&t).map_err(damaged))
                .transpose()?,
        );
    let record = PlaceRecord::new(name)
        .map_err(damaged)?
        .with_address(address)
        .with_position(Position::from_parts(point, radius).map_err(damaged)?)
        .with_provenance(provenance);
    Ok(StoredPlace {
        id,
        revision: Revision(revision),
        record,
    })
}

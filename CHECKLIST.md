# Open work – fs-module-place

Open items for this repo. Done = tick the line in the same commit that does the work.

- [ ] 21.12. "Within" query for places · the place module must answer whether a place lies inside another, which the event search needs
- [ ] 21.12. fs-module-place P2 f4f5ca9a has own Bounds beside fs_geo::Bounds
- [ ] 21.12. Place module for locations · Places and locations are AS2 data in a place module; location is its own module
- [ ] 21.12. Place module P3 waits for the MK-1..3 and RN-2a/b steps; conditions K1 to K7 (open_encrypted) · open
- [ ] 21.12. Place rights follow the creating event · a place born from an event follows that event's audience until the person overrides it; an existing place keeps its own audience; a follow never grants write and fails closed when the event owner is gone
- [ ] 21.12. Place search within an area and GeoJSON shapes · Command for places within a bounding box
- [ ] 21.12. Places object for Windows · New crate fs-places reads the system side from fs-trusted-path; layout words as one data table; slice 2 is known_folder(id); the real Windows install smoke check is blocked by the WARP device-removed finding
- [ ] 21.12. Reverse geocoding from point to region · needs boundary data; card
- [ ] 21.12. Ways from a start to an end · Mentions get a relative-to field for start and end; the map shows the way with two pins
- [ ] 31.12. `place.within` (the maps lane, from the triage of the old fs-maps): a query by a box with antimeridian handling, the bounding box of lines and polygons, paged, invalid areas refused; the 8 rows of the old `places/within` tests carry over. Replaces the card "Place search within an area" above (same work).
- [ ] 31.12. Change feed of places: carried as host rows of the generic live read for the kind place (5 old rows), no feed code in this module.
- [ ] 31.12. GeoJSON Feature adapter (RFC 7946: context IRI, attribution, id is content; 4 old rows) as a format package behind the format trait, not in this module.
- [ ] 31.12. Frozen class sheet+natives: only the conversion, fixes, kit rows and docs land here; the cards above are the conversion of the old fs-maps places part.

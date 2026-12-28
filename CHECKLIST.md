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
- [ ] 28.12. From the triage of the legacy program fs-maps (rows not carried; the old code is replaced, the rows are the spec): (1) `place.within`: the places inside a box, paged by the store, a box over the antimeridian finds both sides, a point on the edge is inside, a non-point geometry overlaps by its bounding box and is found from both sides of the antimeridian, an invalid area is refused (old rows `a_box_finds_the_points_inside`, `a_box_over_the_antimeridian_finds_both_sides`, `non_point_geometries_overlap_by_their_bounding_box`, `a_geometry_over_the_antimeridian_is_found_from_both_sides`, `within_is_paged_by_the_store`, `invalid_areas_are_refused`, and the two edge rows of the latitude band); the box and its checks come from the Place of `fs-object-place` and the lib geometry; (2) the change feed is NOT a feed of this module: it is the object host's generic live view read for the kind place, so the five old rows (a committed write is told until the subscription ends; an update never brings a deleted place back; ...) become host rows for one kind, carried at the host; (3) the GeoJSON Feature adapter is a FORMAT (RFC 7946), so its home is a format package behind the one format trait, not this module (the context IRI and attribution, the id inside a feature is content and never the object's id, another kind of object is no place, the edges of the world are places; four old rows go to that package).


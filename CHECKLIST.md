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
- [ ] 30.12. Overlap check with the place object (fs-object-place, beside this module as the plural rule says): this crate's `Bounds` (west/south/east/north as bare f64, antimeridian rule, derived from position + radius) and the latitude/longitude ranges in `Position` repeat what the object holds (`Latitude`, `Longitude`, `Bounds` of fs-object-place, which already carry the range checks and `parts()` for the antimeridian). When the module moves to the new line: drop the own `Bounds`, the own coordinate range checks and the own geo-URI handling, keep only what the object does not hold (name, address, radius, provenance, licence, the store) and compute the derived box as a function that returns the object's `Bounds`; the field `Coordinates` is the object `place`, never a second copy of its fields (ruling of the sweep, 30.12.2026)

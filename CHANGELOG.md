# Changelog

## Unreleased

- The registry of our crates is read from the sparse index of the Repository: the address in `.cargo/config.toml` and the source lines of `Cargo.lock` are switched with the tool (`fs-ci pin-deps --registry`); no package or version changes. (AI-assisted by Claude Sonnet 5.5)

## 0.1.0 (not released)

- `fs-place`: the record `PlaceRecord` over `fs_types::Location`, the typed tables `place_record` and `place_address`
  (fs-objects v5), the ports `PlaceRead` and `PlaceWrite` with `StorePlaces`, the type `Location`, `catalog/commands.json`
  and the words in English and German.
- A store failure is `PlaceError::Unavailable(StoreFault)`: a code (`engine`, `damaged-row`, `foreign-store`,
  `newer-store`); the engine's words are only for a local log. `PlaceWrite::forget_history` forgets the history of a
  living place. The history compares the whole address (components, country code, full text).

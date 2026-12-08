# FreeSynergy place module

The one place for places: a named place kept once (AS2 `Place`; RFC 8984 `Location` with a JSContact address and `geo:`
coordinates). Programs refer to it, they keep no list of their own.

**Status: only the library `fs-place` exists** (record object, typed tables, repository, type description). There is no
service yet, so nothing can be installed or used by a program.

## Crates

- `fs-place`: `PlaceRecord` and its parts, the ports `PlaceRead` and `PlaceWrite` with the adapter `StorePlaces` over
  fs-objects v5, the type `Location` (`catalog/types.bin`), the commands as data (`catalog/commands.json`), `texts/`.

Rights are not decided in this library: the service that serves it checks them at its door.

## About the AI help

This repository is written with the help of Claude (Anthropic), an AI. The commits say so (`Co-Authored-By`). Every change
is checked by tests and by a second review before it lands on `main`.

Licence: MIT OR Apache-2.0.

## Auf Deutsch

Die eine Stelle für Orte: ein benannter Ort wird einmal gehalten, Programme verweisen darauf. Bisher gibt es nur die
Bibliothek `fs-place`, noch keinen Dienst.

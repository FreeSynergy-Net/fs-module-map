# fs-module-map

The module `map`: what a person has decided about looking at a map. It keeps saved maps (a start view, ordered layers, a style by name, who may see it) and the wish for offline map regions with their state. It does not hold places (module `place`), tile bytes or sources (`fs-lib-tiles`), terms (`fs-lib-delivery`), geometry (`fs-lib-geo`) or any drawing (component `map`).

**State: slice MP-1a, the interface commit.** One library crate, `fs-map-module`: the names, the traits `Layer` (one object per kind of layer) and `RegionState` (one object per state of an offline region), and the records `Map` and `OfflineRegion`. All bodies are `todo!()` on purpose; the traits are reviewed before any body is written. Nothing here runs yet.

The `[patch]` block in the root `Cargo.toml` is development only (the 0.7.0 interfaces line is not in the registry yet) and goes before any release. The dependencies `fs-tiles`, `fs-geo` and `fs-delivery` are pinned by git revision until those libraries are tagged.

The open work is in [CHECKLIST.md](CHECKLIST.md).

Dual licensed `MIT OR Apache-2.0`. Written with the help of an AI assistant (Claude Sonnet 5.5, Anthropic); every change is reviewed before it lands.

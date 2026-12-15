# fs-module-map

The module `map`: what a person has decided about looking at a map. It keeps saved maps (a start view, ordered layers, a style by name, who may see it) and the wish for offline map regions with their state. It does not hold places (module `place`), tile bytes or sources (`fs-lib-tiles`), terms (`fs-lib-delivery`), geometry (`fs-lib-geo`) or any drawing (component `map`).

**State: slices MP-1a to MP-1c.** Three crates. `fs-map-module`: the names, the traits `Layer` and `RegionState`, `Map` with its layers, the port `Maps` with a memory store, and the kits. `fs-map-store`: the port over the object model (a map is one AS2 `Map` record with inline `MapLayer` objects). `fs-map-service`: the module as a service (the owner only, behind the door). A store sees only the maps of the person it acts for. The offline region bodies (`OfflineRegion`, its states) are still `todo!()` (MP-3); there is no delete yet.

The `[patch]` block in the root `Cargo.toml` is development only (the 0.7.0 interfaces line is not in the registry yet) and goes before any release. The dependencies `fs-tiles`, `fs-geo` and `fs-delivery` are pinned by git revision until those libraries are tagged.

The open work is in [CHECKLIST.md](CHECKLIST.md).

Dual licensed `MIT OR Apache-2.0`. Written with the help of an AI assistant (Claude Sonnet 5.5, Anthropic); every change is reviewed before it lands.

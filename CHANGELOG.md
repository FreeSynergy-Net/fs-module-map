# Changelog

Version = tag.

## Unreleased

- Slice MP-3a: the bodies of `OfflineRegion` (`start`, `told`, `cancel`, `retry`, `remove`) and the five state objects; the state decides what it allows and what it becomes (`RegionState::start` is new); the kit table of every state against every action; refusal codes `state-forbids` and `file-differs` with words en/de. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slices MP-3b and MP-3c: the port `Regions` (create, get, list, replace, delete; own regions only) with `MemoryRegions` and `ObjectRegions`, the state records and the registry of states, the files seam `StatByRef` (temporary mirror) with a fake in the kit, the commands `region.list/get/plan/create/download/cancel/retry/remove` and the host-told `region.progress/finished/failed`, limits handed in by the composition root. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Review step K1: a cancelled region can be run again (`retry` -> planned, as a failed one); a report of tiles must not go back in tiles or bytes and not above the plan the region counts (`plan()`). Written with the help of Claude Sonnet 5.5 (Anthropic).
- Pin step: `fs-kernel-types` 0.1.13 from the registry in all crates (the dev patch for kernel-types is gone; code path `fs_kernel_types`), `fs-objects` 0.3. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice MP-1c (C3): the crate `fs-map-service` (`MapCore` behind `Guarded` with `OwnerOnly`, the seven commands, the forms rows and single-record, the start shell, `main.rs`), scenario tests over the socket. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice MP-1c (C2): `catalog/commands.json` (map.list/get/create/update, layer.add/remove/move; no delete), `catalog/forms.json` (rows, single-record), the words en/de, a contract test. A places record also reads its edges from text. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice MP-1c (C1): the port `Maps` (create, get, list, replace; the revision is `fs_types::Revision`, the `rev` of the object), `MemoryMaps`, the store kit with the privacy rows, and the crate `fs-map-store` (`ObjectMaps` over fs-objects). Pins moved to interfaces 41db408e and rpc af3f8d47. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice MP-1b: bodies of `Map`, `TilesLayer`, `PlacesLayer` and `LayerKinds`; texts en and de; the kit `fs_map_module::kit` (feature `conformance`). Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice MP-1a: repository set up; the interface crate `fs-map-module` (names, `Layer`, `RegionState`, `Map`, `OfflineRegion`) with `todo!()` bodies for the trait review. Written with the help of Claude Sonnet 5.5 (Anthropic).

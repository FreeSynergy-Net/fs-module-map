# Changelog

Version = tag.

## Unreleased

- Slice MP-1c (C1): the port `Maps` (create, get, list, replace; the revision is `fs_types::Revision`, the `rev` of the object), `MemoryMaps`, the store kit with the privacy rows, and the crate `fs-map-store` (`ObjectMaps` over fs-objects). Pins moved to interfaces 41db408e and rpc af3f8d47. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice MP-1b: bodies of `Map`, `TilesLayer`, `PlacesLayer` and `LayerKinds`; texts en and de; the kit `fs_map_module::kit` (feature `conformance`). Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice MP-1a: repository set up; the interface crate `fs-map-module` (names, `Layer`, `RegionState`, `Map`, `OfflineRegion`) with `todo!()` bodies for the trait review. Written with the help of Claude Sonnet 5.5 (Anthropic).

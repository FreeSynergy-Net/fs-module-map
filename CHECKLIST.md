# Checklist: fs-module-map

Standard behind the saved map: OGC OWS Context (OGC 14-055, GeoJSON encoding); stored as ActivityStreams 2, OWS Context only as import and export.

- [ ] MP-1a: the interface commit (traits and types, `todo!()` bodies) is reviewed by an Opus trait review before any body is written.
- [x] (15.12.2026) MP-1b: `Map`, `TilesLayer`, `PlacesLayer`, the registry, the texts (en, de) and the kit rows, with bodies.
- [ ] MP-1c: the store over the object model (fs-objects) [done, 15.12.2026: crate `fs-map-store`], the catalog [done, 15.12.2026: `catalog/commands.json`, `catalog/forms.json`, texts en/de; `types.bin` [done, 15.12.2026: MP-1d types]]. Full review before a tag (rights, audience, privacy).
- [ ] BEFORE V1: mark the map records as sensitive (ADR 0029: where a person is and what they care about) once an encrypted object store exists; today the store refuses sensitive objects without encryption, so they are not marked.
- [ ] An owner query in fs-objects: `ObjectMaps` reads all maps of the type and filters by owner in memory; ask fs-objects for an owner filter and use it.
- [ ] The limits (layers, record size, page size, zoom ceiling, default style and sharing profile) come from the settings profile store; today `Limits::standard()` hands in the shipped defaults.
- [ ] MP-1d: the service on the module kit [done in the crate `fs-map-service`, 15.12.2026: the module core behind `Guarded`, `OwnerOnly`, the shell start, the composition root; `type_registry()` and `catalog/types.bin` done 15.12.2026 (four types, golden file test), `metainfo.xml` done; still open: `.fs-rules.toml`, `commands.toml` as the source of `commands.json`, the release workflow and the module conformance suite (`fs-module` kit over the service)]. Full review before a tag.
- [ ] The four type descriptions (`describe.rs` of `fs-map-service`) are unit structs beside the records because `fs-map-module` does not depend on `fs-types`; when it does, the records implement `DescribesType` themselves (extends the one source of truth).
- [ ] MP-2: `PlacesLayer` as a stored query only (kind, group, area); the viewer resolves it with the viewer's own rights, this module never asks the place module.
- [ ] MP-3: [MP-3a done, 15.12.2026: the bodies of `OfflineRegion` and the five state objects with the table of states in the kit; the host's reports are accepted only while downloading, finished and failed are final and repeat idempotently, tiles and bytes only go up and never above the plan, a cancelled or failed region can be retried; MP-3b and MP-3c done, 15.12.2026: the port `Regions` with memory and object store, the commands `region.*`, the service wiring] `OfflineRegion` with its states; `plan` counts tiles only (no source, no request); progress arrives as the module's own commands (`region.progress`, `region.finished`). Module review.
- [x] MP-6 (core, 15.12.2026): import and export of OWS Context (OGC 14-055). The import is untrusted foreign JSON: size, layer count and depth limits come from data; a source named in it is only a name the person must enable. One Opus line.
- [ ] MP-6b: commands `map.import` and `map.export` in fs-map-service over `fs-map-ows` (the host hands in the enabled source list and the limits from the settings profile); the import result lists the skipped layers. One Opus line for MP-6 stays open.
- [ ] MP-6c (advisor answer 15.12.2026): read the KNOWN OWS Context members (`links`, `categories`, `authors`, ...) as a named list in data, ignore them explicitly under the same size, depth and count caps, and keep refusing every unknown member (kit rows for both). TAG GATE: no map tag before MP-6b and MP-6c are done.
- [ ] `SourceName` moves to `fs-tiles` (its home, separate branch there); then the one re-export line in `lib.rs` points to it and the local type goes.
- [ ] Note: a typed `GroupRef` (like `PersonRef`) in fs-kernel-types; then the group filter of the stored places query uses it instead of the plain `Reference`.
- [ ] The sharing profile uses `ProfileRef` of fs-interfaces; follow its rename to `ProfileKey`.
- [ ] The drawer registry (one drawer per layer kind) and its kit row live in the map component (card at fs-kernel-components); this module only names the kinds.
- [ ] fs-lib-tiles declares rust-version 1.99, above the project floor; it needs a written reason or a lower value (card at fs-lib-tiles). This crate follows whatever it ends at.
- [ ] Later layer kinds, each one new object behind `Layer`: GeoJSON layer, WFS layer (needs an OGC client library).
- [ ] Later: the Tour record (an AS2 ordered collection of place references; its stops resolve with the viewer's rights, never in this module).
- [ ] Later: the sharing profile of a map (a rights profile as data, never a flag this module evaluates).
- [ ] Later: layer description text; a per-layer style override once the map style catalog exists.
- [ ] Tag gates: a full review (rights, privacy, files) before the tags of MP-1c and MP-1d; the `[patch]` block goes before any tag.
- [ ] When person v0.7.0 is served in the registry: drop the person git pin (`fs-person`, `fs-person-service` in the `[patch]` block), move the rpc family (`fs-rpc`, `fs-kernel-rights`, `fs-kernel-service-kit`, `fs-kernel-service-shell`, `fs-trusted-path`) from the git rev af3f8d47 to registry 0.7.0 (tried 15.12.2026: with the old person rev 72172d8b two rpc lines break fs-person-service, 18 errors; a DEV patch to the unreviewed person rev 48b3f64e would build but is not taken), and the lock is back to one fs-objects (today 0.2.1 from the person pin and 0.3.0 here).
- [ ] Two lines of the host side stay in other repos: the host runs the region downloads on the person's own seat, and the host source list reads the saved regions from here.
- [ ] The capability keys `map.*` and `layer.*` are listed in the capability list of fs-kernel-interfaces (like `document.*`); until then they are unknown keys that a reader accepts.
- [ ] A service-account actor for a background executor: today the host-told commands (`region.progress`, `region.finished`, `region.failed`) are accepted from the owner's own seat only, through the owner rules.
- [ ] The real adapter of the files seam `StatByRef` (a mirror of `stat_by_ref` to be added to fs-kernel-storage); until then the composition root uses `NoFiles`, so no region can be finished. Delete the mirror when it lands.
- [ ] `ObjectRegions` filters by owner in memory like `ObjectMaps`: the owner query in fs-objects serves both.
- [ ] `region.remove` deletes only the record: tell the host through the change feed so it can drop its PMTiles file (card here: emit the change; card at the host side: act on it).
- [ ] A form (rows and single record) for the offline regions; today they are reached by the commands `region.list` and `region.get`.
- [ ] The tile cap of one region (`RegionLimits::tiles()`) is a floor in code (a profile may be stricter, never wider; `RegionLimits::new` clamps); the real count rule and the terms are the host's `RegionDownload`. Read it from the settings profile with the other limits.

Prepared with the help of an AI assistant (Claude).
- [ ] TAG GATE K1 (advisor, MP-1d): before any map tag the places become the released basic type `place` (a geo: URI, RFC 5870, WGS-84, `fs_types::Place`, `types.capnp` @7): the centre is ONE place field, a region two place fields (south-west and north-east corner); the `Text` lat/lon and west/south/east/north fields go, and forms and records follow in the same step. (Corrects the earlier card: there is no missing decimal type.)
- [ ] 21.12. "Not now" uses the decision standard's not-yet answer · drop the map module's own not-now code so there is only one way to say it
- [ ] 21.12. Classify the old describe folder fields and commands · every old region, layer and tour field is marked in, later, or not ours before the build
- [ ] 21.12. Counting regions without a download request · plan counts tiles from the bounds and zoom only, the executor gives terms and limit verdicts
- [ ] 21.12. Finished map region stored as a file reference, not a package name · a finished region is a file kept by the host; the released package-name type means a catalog package, so the file reference type is used instead
- [ ] 21.12. First push to main only after branch CI is green · push the first commit as main only after the branch CI is green at the named commit, or land both together; the Windows caller stays on
- [ ] 21.12. Form for offline regions
- [ ] 21.12. Full security review of the map store and the offline download · store and service for the map module and the installer-side download need full review
- [ ] 21.12. Later layer kinds
- [ ] 21.12. Layer record stays a flat memento until the ActivityStreams 2 conversion · nothing is published or tagged before that conversion lands in the same bundle
- [ ] 21.12. Map audience uses the released named-profile key · the audience is a sharing profile; reuse the released profile key (to be renamed ProfileKey by a pending rename card) instead of a new name type
- [ ] 21.12. Map group reference by record, not by name · a group is found by its person-reference record, because names change and two groups may share one
- [ ] 21.12. Map module main and phases MP-1a to MP-1d · main at 7930c1cb; init, bodies, service and types/packaging landed (aec040ab); the remaining MP-1 pieces are repin cards (started)
- [ ] 21.12. Map OWS import and service commands · MP-6 OWS import landed (50639c5e); the service commands map.import and map.export (MP-6b and MP-6c) and the known-OWS list remain
- [ ] 21.12. Map program description · the fs-maps repository becomes a description over the map module; the card is still to add to the map checklist
- [ ] 21.12. Map repin cards and the radius for the place cards · repin cards for the map module, region forms card
- [ ] 21.12. Map source name switch · switch to the tiles source-name type after the tiles release
- [ ] 21.12. Map sources provider records SC-5 · provider records only after the twelve unverified facts in the sources file are closed
- [ ] 21.12. Map sources world base package SC-4 · world base package from Natural Earth only; the licence of Protomaps is unclear
- [ ] 21.12. Map tag gates · place type, MP-6b and MP-6c commands, picture K1 gate before any tag
- [ ] 21.12. Map tile reader bodies for six tile kinds · reader bodies for six tile kinds not written
- [ ] 21.12. Mark map records as sensitive before V1 · Where a person is and what they care about is sensitive; needs an encrypted object store
- [ ] 21.12. Move SourceName to fs-lib-tiles · Its home; then one re-export line points to it
- [ ] 21.12. MP-2: PlacesLayer as a stored query only · Viewer resolves it with the viewer's own rights; this module never asks the place module
- [ ] 21.12. MP-6: OWS Context import and export · Import is untrusted foreign JSON; size, layer count and depth limits come from data
- [ ] 21.12. Offline region list and saved views reveal location and need protection · privacy class same as the tile cache, named in the security review
- [ ] 21.12. Place kind uses the released kind-name type · a place kind is a kind of place records; the checked kind-name type already exists
- [ ] 21.12. Progress answers matched inside five states · fine while the host's closed answer set stays at three; turn into objects if it grows (for example paused, throttled)
- [ ] 21.12. Real files adapter for the map module · Composition root uses NoFiles, so no offline region can finish until the real adapter exists
- [ ] 21.12. Region remove announced through the change feed · region.remove tells the host through the change feed
- [ ] 21.12. Region state returns the next state plus what is told · first map trait review says YES: each state object decides what follows and what the person is told; implementation still to build
- [ ] 21.12. Remove the person git pin when person 0.7.0 is served · Two fs-objects versions sit in the lock; the card waits for the registry
- [ ] 21.12. Source name check and display of a missing source · the module checks only its own part, the component shows source missing when drawing
- [ ] 21.12. Tour record · Named in the open lines
- [ ] 21.12. Type registry and types.bin of the service · Named in the open lines
- [ ] 21.12. MapTour as later layer kind of fs-module-map · Idea for a later layer kind in the map module.

## RESHAPE ONTO THE OBJECT LAYER (28.12.2026; plan ideas/PLAN-map-module-reshape-c8.md, Advisor1 rows M1-M6 on dc0690d8)
Target family (S ruling 28.12., asked by A1): the CORE line, not the 0.5.1 kernel line, so the module moves once: `fs-core-value`, `fs-core-time`, `fs-core-command`, `fs-core-code` (registry 0.4.0), `fs-core-contract`, `fs-core-connector`, `fs-core-door-client`, the host `fs-core-object-host` / `fs-core-object-serve` with the model `fs-object` and the store `fs-objects` of the repo fs-core-object, the sheet crate `fs-format-fsp`. New parts depend on no `fs-kernel-*` and no `fs-lib-*` crate (the core page, rule 1), as the core line of fs-module-workflow shows. Libs: `fs-geo`, `fs-tiles`, `fs-delivery` 0.0.2 still sit on the kernel line (types 0.2, interfaces 0.8): their core move is a card there and H1 waits for it or names the exact types it needs from them. CI: patch-by-sha with C2's table (fs-core-object branch unreviewed/c2-pin-members-6, `.fs/ci-patch.toml`), tool main 07eef3e2. Every head is small and goes through GitHub CI (no local build). No adapter, no shim.
- [ ] H0 (ruled 28.12.2026): `Place` (a `geo:` URI) and `PageRequest` / `PageSize` come into `fs-core-value` (card in fs-core-registry, for 0.5.0); the module uses the core `Outcome` / `Problem` instead of `Ruling` / `Why` and `contract_name` of `fs-core-contract`. `Zoom`, `Bounds`, `TileCount`, `SourceName` are built on the core `Place` and leave fs-geo / fs-tiles (the old line) for the map module's own crate of the move, or a small core-family lib if the component `fs-components-map` needs them (a component may not depend on a module): H2 decides. Consumers to move in the same wave: `fs-components-map` (uses fs-tiles and fs-delivery), fs-geo, fs-tiles, fs-delivery themselves (their end).
- [ ] H1 (M1+M2): `fs-map-module` and `fs-map-ows` move to the core crates (the sources use `contract_name`, `Ruling`, `FileRef`, `GeoPoint`, `TypeProblem`, `Keyed`, `ProfileRef`; the compile errors come from CI); the own `PageRequest` becomes the released one of `fs-core-value`. `fs-map-store` and `fs-map-service` are NOT moved (their fs-objects 0.3 / rpc 0.6 lines cannot share a graph with the core family): H1 deletes them, the sheet and natives of H4 replace them; the module is untagged and holds no user data.
- [ ] H2 (M6, K1 gate): decide where `Zoom`, `Bounds`, `TileCount`, `SourceName` live (see H0); the centre and the two corners become `place` fields; records, forms and texts follow in the same head.
- [ ] H3 (M4): drop `StatByRef`; a finished region keeps only the host's file reference.
- [ ] H4 (M3): `commands.toml` sheet (format `fsp/1`, read by `fs-format-fsp`) with the kinds `map` (name, start view place + zoom, style name, sharing profile, ordered owned part `layers`), the part kinds `tiles-layer` and `places-layer` (a stored query only), and `offline-region` (name, two place fields, zoom range, source name, state, counts, file reference); native handlers in a new crate for what the kind adds (`Layer::check`, the layer kind registry, the region transition table, the plan count, `Limits`) served through `fs-core-object-serve`; samples; the shared words add/change/delete/list/get from the host; `layer.move`, `region.plan` as module words. (The two old crates went in H1.)
- [ ] H5 (M5): `region.progress`, `region.finished`, `region.failed` host-only at the door, with kit rows for a person seat and an AI seat refused.
- [ ] H6: forms (the map list, the layer list, the region list), texts as text objects, the program `fs-maps` as a zero-code description over this module.
- [ ] Gate before any tag: full review (rights, privacy, files), the tag gates above, MP-6b and MP-6c.

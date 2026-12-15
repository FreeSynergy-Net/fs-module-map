//! The rows every kind of layer must pass.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row for the kinds it is given; the rows say what a
//! `Layer` promises and nothing about one kind. A crate that adds a kind (`GeoJSON`, WFS ...) runs them on its own samples.
//! Behind the feature `conformance`.

use fs_interfaces::object::ProfileRef;
use fs_kernel_decision::Ruling;
use fs_kernel_types::GeoPoint;
use fs_kernel_types::contract_name::CheckedName;
use fs_tiles::TileLimits;
use fs_tiles::Zoom;

use crate::{
    Layer, LayerId, LayerKinds, LayerLimit, LayerRecord, Map, MapCode, MapName, Refusal, StartView,
    StyleName,
};

/// A fresh map for the rows.
///
/// # Panics
/// Never for the fixed values used here.
#[must_use]
pub fn sample_map() -> Map {
    let start = StartView::new(
        GeoPoint::new(52.5, 13.4, None, None).expect("a point"),
        Zoom::new(5, &TileLimits::default()).expect("a zoom"),
    );
    Map::new(
        MapName::new("Kit map").expect("a name"),
        start,
        StyleName::fixed("style.map.default"),
        ProfileRef::named("owner-only").expect("a profile"),
    )
}

fn id(n: u8) -> LayerId {
    LayerId::new(fs_kernel_types::ObjectId([n; 16]))
}

fn code(verdict: &Ruling<(), Refusal>) -> Option<MapCode> {
    match verdict {
        Ruling::No(refusal) => Some(refusal.map_code()),
        _ => None,
    }
}

/// Runs every row for the kinds of `samples`. `samples` gives, on each call, a fresh list of layers whose members are
/// different kinds or contents; two calls give equal contents (the rows use the second list as the duplicates).
///
/// # Panics
/// A row that a kind does not meet.
pub fn run(kinds: &LayerKinds, samples: &dyn Fn() -> Vec<Box<dyn Layer>>) {
    accepted_then_refused_as_duplicate(samples);
    round_trip(kinds, samples);
    unknown_kind_is_refused(kinds);
    hostile_rows(samples);
}

fn accepted_then_refused_as_duplicate(samples: &dyn Fn() -> Vec<Box<dyn Layer>>) {
    let mut map = sample_map();
    for (n, layer) in (1u8..).zip(samples()) {
        assert_eq!(
            map.add_layer(id(n), layer),
            Ruling::Yes(()),
            "a layer of a fresh map is accepted"
        );
    }
    let held = map.layers().len();
    for (n, layer) in (100u8..).zip(samples()) {
        assert_eq!(
            code(&map.add_layer(id(n), layer)),
            Some(MapCode::DuplicateLayer),
            "the same content twice is refused"
        );
    }
    assert_eq!(map.layers().len(), held, "a refused layer is not kept");
}

fn round_trip(kinds: &LayerKinds, samples: &dyn Fn() -> Vec<Box<dyn Layer>>) {
    for layer in samples() {
        let record = layer.to_as2();
        assert_eq!(
            *record.kind(),
            layer.kind(),
            "the record carries the kind of the layer"
        );
        let back = kinds
            .from_as2(&record)
            .expect("a written record reads back");
        assert_eq!(
            back.to_as2(),
            record,
            "write, read, write gives the same record"
        );
        assert_eq!(back.kind(), layer.kind());
    }
}

fn unknown_kind_is_refused(kinds: &LayerKinds) {
    let record = LayerRecord::new(crate::LayerKind::fixed("layer.no-such-kind"));
    let refused = kinds.from_as2(&record).err().map(Refusal::map_code);
    assert_eq!(
        refused,
        Some(MapCode::UnknownKind),
        "an unknown kind is a refusal, never a panic"
    );
}

fn hostile_rows(samples: &dyn Fn() -> Vec<Box<dyn Layer>>) {
    // An empty or blank name never becomes a map name.
    assert!(MapName::new("").is_err());
    assert!(MapName::new("  \t ").is_err());
    // The same id twice is refused, even for a different layer.
    let mut map = sample_map();
    let mut layers = samples();
    let first = layers.remove(0);
    assert_eq!(map.add_layer(id(1), first), Ruling::Yes(()));
    if let Some(other) = layers.pop() {
        assert_eq!(
            code(&map.add_layer(id(1), other)),
            Some(MapCode::DuplicateLayer)
        );
    }
    // A map with a cap of one layer refuses the next one.
    let mut capped = sample_map().with_limit(LayerLimit::new(1));
    let mut layers = samples();
    assert_eq!(capped.add_layer(id(1), layers.remove(0)), Ruling::Yes(()));
    if let Some(next) = layers.pop() {
        assert_eq!(
            code(&capped.add_layer(id(2), next)),
            Some(MapCode::TooManyLayers)
        );
    }
    // Removing or moving what is not there is a refusal, not a panic.
    assert_eq!(code(&map.remove_layer(id(77))), Some(MapCode::NoSuchLayer));
    assert_eq!(code(&map.move_layer(id(77), 0)), Some(MapCode::NoSuchLayer));
    assert_eq!(code(&map.move_layer(id(1), 99)), Some(MapCode::BadPosition));
}

/// What a row of the table of states expects.
#[derive(Clone, Copy, Debug)]
enum Expect {
    /// Yes, and the state is now this one (the key of its name).
    Becomes(&'static str),
    /// Yes, and the state stays this one (an idempotent repeat).
    Stays,
    /// No, with this code.
    No(MapCode),
}

pub(crate) fn pmtiles(sha: u8) -> fs_kernel_types::FileRef {
    fs_kernel_types::FileRef {
        iri: <fs_kernel_types::Reference as fs_kernel_types::BasicValue>::parse(
            "https://example.org/files/1",
        )
        .expect("a reference"),
        sha256: [sha; 32],
        media_type: fs_kernel_types::MediaType("application/vnd.pmtiles".to_owned()),
    }
}

/// A region in the named state, set up through its own actions (the rows use it).
///
/// # Panics
/// A name that is no state.
#[must_use]
pub fn sample_region(state: &str) -> crate::OfflineRegion {
    use crate::{Failed, Planned};
    use fs_geo::{Bounds, Latitude, Longitude};
    use fs_tiles::{ByteSize, RegionName, TileCode, TileCount, ZoomRange};
    let limits = TileLimits::default();
    let zooms = ZoomRange::new(
        Zoom::new(3, &limits).expect("zoom"),
        Zoom::new(5, &limits).expect("zoom"),
    )
    .expect("range");
    let area = Bounds::new(
        Longitude::new(5.0).expect("lon"),
        Latitude::new(47.0).expect("lat"),
        Longitude::new(15.0).expect("lon"),
        Latitude::new(55.0).expect("lat"),
    )
    .expect("bounds");
    let mut region = crate::OfflineRegion::new(
        crate::RegionId::new(fs_kernel_types::ObjectId::new()),
        RegionName::new("Kit region").expect("name"),
        area,
        zooms,
        crate::SourceName::fixed("source.kit"),
    );
    let told = |region: &mut crate::OfflineRegion, progress: &crate::Progress| {
        assert_eq!(region.told(progress), Ruling::Yes(()), "setting up {state}");
    };
    let advanced = crate::Progress::Advanced {
        tiles: TileCount::new(2),
        bytes: ByteSize::new(50),
    };
    match state {
        "region.planned" => {}
        "region.downloading" => {
            assert_eq!(region.start(), Ruling::Yes(()));
            told(&mut region, &advanced);
        }
        "region.ready" => {
            assert_eq!(region.start(), Ruling::Yes(()));
            told(
                &mut region,
                &crate::Progress::Finished {
                    file: pmtiles(1),
                    bytes: ByteSize::new(99),
                },
            );
        }
        "region.failed" => {
            assert_eq!(region.start(), Ruling::Yes(()));
            told(
                &mut region,
                &crate::Progress::Failed {
                    code: TileCode::Policy,
                },
            );
        }
        "region.cancelled" => assert_eq!(region.cancel(), Ruling::Yes(())),
        other => panic!("no such state {other}"),
    }
    let _ = (Planned, Failed::new(TileCode::Io));
    assert_eq!(
        region.state().name().as_str(),
        state,
        "the set-up reached the state"
    );
    region
}

fn verify(
    state: &str,
    action: &str,
    expect: Expect,
    run: impl FnOnce(&mut crate::OfflineRegion) -> Ruling<(), Refusal>,
) {
    let mut region = sample_region(state);
    let verdict = run(&mut region);
    let now = region.state().name().as_str().to_owned();
    match expect {
        Expect::Becomes(next) => {
            assert_eq!(verdict, Ruling::Yes(()), "{state} + {action}");
            assert_eq!(now, next, "{state} + {action}");
        }
        Expect::Stays => {
            assert_eq!(verdict, Ruling::Yes(()), "{state} + {action}");
            assert_eq!(now, state, "{state} + {action}");
        }
        Expect::No(code) => {
            assert_eq!(code_of(&verdict), Some(code), "{state} + {action}");
            assert_eq!(
                now, state,
                "a refused action changes nothing: {state} + {action}"
            );
        }
    }
}

fn code_of(verdict: &Ruling<(), Refusal>) -> Option<MapCode> {
    code(verdict)
}

/// The rows of the states of an offline region: every state against every action (the table), and the rules the table cannot say
/// alone.
///
/// # Panics
/// A row that the states do not meet.
#[allow(
    clippy::too_many_lines,
    clippy::redundant_closure_for_method_calls,
    reason = "a table reads best as one list of one-line rows"
)]
pub fn run_states() {
    use crate::Progress;
    use Expect::{Becomes, No, Stays};
    use fs_tiles::{ByteSize, TileCode, TileCount};
    let adv = |n: u64| Progress::Advanced {
        tiles: TileCount::new(n),
        bytes: ByteSize::new(n * 100),
    };
    let fin = |sha: u8| Progress::Finished {
        file: pmtiles(sha),
        bytes: ByteSize::new(99),
    };
    let fail = |code: TileCode| Progress::Failed { code };
    let forbid = No(MapCode::StateForbids);
    let unfit = No(MapCode::Unfit);

    // state, action, expectation
    verify(
        "region.planned",
        "start",
        Becomes("region.downloading"),
        |r| r.start(),
    );
    verify(
        "region.planned",
        "cancel",
        Becomes("region.cancelled"),
        |r| r.cancel(),
    );
    verify("region.planned", "retry", forbid, |r| r.retry());
    verify("region.planned", "remove", Stays, |r| r.remove());
    verify("region.planned", "advanced", unfit, |r| r.told(&adv(1)));
    verify("region.planned", "finished", unfit, |r| r.told(&fin(1)));
    verify("region.planned", "failed", unfit, |r| {
        r.told(&fail(TileCode::Policy))
    });

    verify("region.downloading", "start", forbid, |r| r.start());
    verify(
        "region.downloading",
        "cancel",
        Becomes("region.cancelled"),
        |r| r.cancel(),
    );
    verify("region.downloading", "retry", forbid, |r| r.retry());
    verify("region.downloading", "remove", forbid, |r| r.remove());
    verify("region.downloading", "advanced", Stays, |r| r.told(&adv(2)));
    verify(
        "region.downloading",
        "advanced, tiles backwards",
        unfit,
        |r| r.told(&adv(1)),
    );
    verify(
        "region.downloading",
        "advanced, bytes backwards",
        unfit,
        |r| {
            r.told(&Progress::Advanced {
                tiles: TileCount::new(2),
                bytes: ByteSize::new(1),
            })
        },
    );
    verify(
        "region.downloading",
        "advanced, above the plan",
        unfit,
        |r| {
            let plan = r.plan().tiles().get();
            r.told(&adv(plan + 1))
        },
    );
    verify(
        "region.downloading",
        "advanced, exactly the plan",
        Stays,
        |r| {
            let plan = r.plan().tiles().get();
            r.told(&adv(plan))
        },
    );
    verify(
        "region.downloading",
        "finished",
        Becomes("region.ready"),
        |r| r.told(&fin(1)),
    );
    verify(
        "region.downloading",
        "failed",
        Becomes("region.failed"),
        |r| r.told(&fail(TileCode::TermsForbid)),
    );

    verify("region.ready", "start", forbid, |r| r.start());
    verify("region.ready", "cancel", forbid, |r| r.cancel());
    verify("region.ready", "retry", forbid, |r| r.retry());
    verify("region.ready", "remove", Stays, |r| r.remove());
    verify("region.ready", "advanced", unfit, |r| r.told(&adv(1)));
    verify(
        "region.ready",
        "finished, the same file again",
        Stays,
        |r| r.told(&fin(1)),
    );
    verify(
        "region.ready",
        "finished, another file",
        No(MapCode::FileDiffers),
        |r| r.told(&fin(2)),
    );
    verify("region.ready", "failed", unfit, |r| {
        r.told(&fail(TileCode::Io))
    });

    verify("region.failed", "start", forbid, |r| r.start());
    verify("region.failed", "cancel", forbid, |r| r.cancel());
    verify("region.failed", "retry", Becomes("region.planned"), |r| {
        r.retry()
    });
    verify("region.failed", "remove", Stays, |r| r.remove());
    verify("region.failed", "advanced", unfit, |r| r.told(&adv(1)));
    verify("region.failed", "finished", unfit, |r| r.told(&fin(1)));
    verify("region.failed", "failed, the same code again", Stays, |r| {
        r.told(&fail(TileCode::Policy))
    });
    verify("region.failed", "failed, another code", unfit, |r| {
        r.told(&fail(TileCode::Io))
    });

    // Cancelled takes no report of the host; a cancel is not a delete, so it can be run again.
    verify("region.cancelled", "start", forbid, |r| r.start());
    verify("region.cancelled", "cancel", forbid, |r| r.cancel());
    verify(
        "region.cancelled",
        "retry",
        Becomes("region.planned"),
        |r| r.retry(),
    );
    verify("region.cancelled", "remove", Stays, |r| r.remove());
    verify("region.cancelled", "advanced", unfit, |r| r.told(&adv(1)));
    verify("region.cancelled", "finished", unfit, |r| r.told(&fin(1)));
    verify("region.cancelled", "failed", unfit, |r| {
        r.told(&fail(TileCode::Io))
    });

    // No region goes ready without having been downloading, from any state but downloading.
    for state in ["region.planned", "region.failed", "region.cancelled"] {
        let mut region = sample_region(state);
        assert_eq!(
            code(&region.told(&fin(1))),
            Some(MapCode::Unfit),
            "{state} must not become ready"
        );
    }
    // A retried region starts again from the beginning.
    let mut region = sample_region("region.failed");
    assert_eq!(region.retry(), Ruling::Yes(()));
    assert_eq!(region.start(), Ruling::Yes(()));
    assert_eq!(region.state().name().as_str(), "region.downloading");
}

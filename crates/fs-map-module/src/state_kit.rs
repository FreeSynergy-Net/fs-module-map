//! The rows every state of an offline region must pass: the table of states against actions.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row of the table; re-exported by `kit`. Behind the feature
//! `conformance`.

use fs_kernel_decision::Ruling;
use fs_kernel_types::contract_name::CheckedName;

use crate::kit::code;
use crate::region_sample::{pmtiles, sample_region};
use crate::{MapCode, Refusal};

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

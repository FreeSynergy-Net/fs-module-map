//! A region in a named state, set up through its own actions, for the rows of the kits.
//!
//! Pattern: Test Data Builder - one function builds the sample the rows start from. Behind the feature `conformance`.

use fs_kernel_decision::Ruling;
use fs_kernel_types::contract_name::CheckedName;
use fs_tiles::TileLimits;
use fs_tiles::Zoom;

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

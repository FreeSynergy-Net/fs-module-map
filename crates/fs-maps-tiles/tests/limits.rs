//! The limits in force: the shipped defaults, the ceilings, the zoom check.

use fs_maps_tiles::{ByteSize, RegionName, SourceName, TileLimitValues, TileLimits};

#[test]
fn the_shipped_defaults_are_within_the_ceilings() {
    let d = TileLimits::default();
    assert!(d.tile_bytes() > ByteSize::new(0));
    assert!(d.max_zoom().level() <= 31);
    assert!(d.zoom(d.max_zoom().level()).is_ok());
}

#[test]
fn a_zoom_above_the_limit_is_refused() {
    let d = TileLimits::default();
    let above = d.max_zoom().level() + 1;
    assert!(d.zoom(above).is_err());
}

#[test]
fn a_profile_past_a_ceiling_is_refused_and_a_zero_zoom_is_valid() {
    let base = TileLimitValues {
        tile_bytes: 1,
        directory_bytes: 1,
        directory_budget: 1,
        in_flight: 1,
        max_zoom: 0,
    };
    assert!(TileLimits::within_ceilings(base).is_ok());
    assert!(
        TileLimits::within_ceilings(TileLimitValues {
            max_zoom: 32,
            ..base
        })
        .is_err()
    );
    assert!(
        TileLimits::within_ceilings(TileLimitValues {
            in_flight: 17,
            ..base
        })
        .is_err()
    );
    assert!(
        TileLimits::within_ceilings(TileLimitValues {
            tile_bytes: 0,
            ..base
        })
        .is_err()
    );
}

#[test]
fn names_are_checked() {
    assert!(RegionName::new("Köln 1").is_ok() && RegionName::new("a/b").is_err());
    assert!(SourceName::new("osm-de").is_ok() && SourceName::new("Osm").is_err());
}

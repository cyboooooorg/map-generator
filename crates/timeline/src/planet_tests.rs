use crate::fixtures::{earth_like_fixture, leaf};
use crate::{IceShell, Surface, Trace};
use science::units::{Degree, Kelvin, Metre};

#[test]
fn a_surface_without_a_shell_reads_as_before() {
    let mut trace = Trace::default();
    let mut surface = earth_like_fixture(&mut trace, 4.5)
        .surface
        .expect("a surface");
    let mut json = serde_json::to_value(&surface).unwrap();
    assert!(json.get("ice_shell").is_none());
    assert_eq!(
        serde_json::from_value::<Surface>(json.clone()).unwrap(),
        surface
    );

    surface.ice_shell = Some(leaf(
        &mut trace,
        "planet.surface.ice-shell",
        IceShell {
            thickness: Metre(20e3),
            polar_thickness: Metre(5e3),
            lid: Metre(2e3),
            ocean: Metre(1e5),
            convecting: true,
            base_temperature: Kelvin(260.0),
            vent_cap: Some(Degree(16.0)),
        },
    ));
    json = serde_json::to_value(&surface).unwrap();
    assert!(json.get("ice_shell").is_some());
    assert_eq!(serde_json::from_value::<Surface>(json).unwrap(), surface);
}

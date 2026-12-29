//! The SVG cross-section of a body: its interior layers, cut open.
//!
//! A half disc cut along its vertical diameter, the centre on the
//! left, each layer a nested half disc drawn from the outside in at its
//! true radius. A ring thinner than [`MIN_RING`] px is widened to it,
//! inward from the surface down, so the outer radius stays exact; the
//! legend gives every layer's true numbers and a note says when a ring
//! was widened. A leader line runs from each ring to its legend row.
//! Written by hand: the drawing is a few shapes and text, and the bytes
//! depend only on the profile and the style.

use std::fmt::{self, Write as _};
use std::io;
use std::path::{Path, PathBuf};

use catalogue::SystemId;
use timeline::{
    BodyState, ContractError, Designation, InteriorProfile, Layer, LayerPhase, Material,
    MatterState, Timeline, Transport,
};

use science::units::Gyr;

use crate::store::paths::export_stem;
use crate::store::write_atomic;
use crate::text::layer_label;
use crate::world_run::PresentError;

mod texture;

/// The drawn radius of the body, in px.
const DISC: f64 = 240.0;
/// The thinnest ring drawn, in px.
const MIN_RING: f64 = 2.0;
/// The centre of the cut, on the left edge of the half disc.
const CENTRE_X: f64 = 40.0;
/// The top of the half disc.
const TOP: f64 = 70.0;
/// The left edge of the legend.
const LEGEND_X: f64 = 320.0;
/// The height of a legend row.
const ROW: f64 = 24.0;
/// The width of the drawing.
const WIDTH: f64 = 980.0;
/// The fill of a material or zone the table does not know.
const FALLBACK: &str = "#999999";
/// The side of a legend swatch, in px.
const SWATCH: f64 = 16.0;
/// The gap between a leader's end and its swatch, in px.
const LEADER_GAP: f64 = 6.0;

/// How a cross-section is drawn. Both styles share the layout: the
/// true-scale radii, the legend and the leader lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CrossSectionStyle {
    /// Gradients for volume and a texture per material, phase and
    /// stellar zone, in the drawing and the legend.
    #[default]
    Textured,
    /// Flat fills, one per material and state, phase or zone.
    Schematic,
}

/// Why a cross-section could not be drawn or written.
#[derive(Debug)]
pub enum CrossSectionError {
    /// The profile has no layer.
    Empty,
    /// The innermost layer's outer radius is not above the centre.
    Radius,
    /// The profile fails `InteriorProfile::validate` (radii not
    /// increasing); shows the contract's code.
    Invalid(ContractError),
    /// The file or its directory could not be written.
    Io(io::Error),
    /// A timeline has no keyframe at its present.
    NoPresentKeyframe(PresentError),
}

impl fmt::Display for CrossSectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "adapters.cross-section.empty"),
            Self::Radius => write!(f, "adapters.cross-section.radius"),
            Self::Invalid(error) => write!(f, "{error}"),
            Self::Io(error) => write!(f, "adapters.cross-section.io: {error}"),
            Self::NoPresentKeyframe(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for CrossSectionError {}

/// The SVG cross-section of `body`'s `profile`, drawn in `style`.
///
/// The profile is checked before anything is drawn: it fails when it
/// has no layer or breaks the contract.
pub fn cross_section_svg(
    body: &Designation,
    profile: &InteriorProfile,
    style: CrossSectionStyle,
) -> Result<String, CrossSectionError> {
    let radii = checked_radii(profile)?;
    let outer = radii[radii.len() - 1];
    let (drawn, widened) = drawn_radii(&radii);
    let header = TOP + 10.0;
    let rows = (0..radii.len()).fold(0.0, |rows, _| rows + 1.0);
    let note = header + ROW * (rows + 1.5);
    let height = (TOP + 2.0 * DISC + 30.0).max(note + 20.0);
    let cy = TOP + DISC;

    let mut svg = String::new();
    let _ = writeln!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" font-family="sans-serif" font-size="14">"#
    );
    let _ = writeln!(
        svg,
        r##"<rect width="100%" height="100%" fill="#ffffff"/>"##
    );
    let textured = style == CrossSectionStyle::Textured;
    let kinds: Vec<texture::Kind> = profile.layers.iter().map(texture::kind).collect();
    if textured {
        let _ = writeln!(svg, "{}", texture::defs(&kinds, height));
    }
    let _ = writeln!(
        svg,
        r#"<text x="{CENTRE_X}" y="36" font-size="20" font-weight="bold">{} — interior, outer radius {} km</text>"#,
        escape(&body.to_string()),
        km(outer),
    );
    let half_disc = |r: f64| {
        format!(
            "M {CENTRE_X} {} A {radius} {radius} 0 0 1 {CENTRE_X} {}",
            px(cy - r),
            px(cy + r),
            radius = px(r),
        ) + " Z"
    };
    for (i, layer) in profile.layers.iter().enumerate().rev() {
        let d = half_disc(drawn[i]);
        if textured {
            let inner = if i == 0 { 0.0 } else { drawn[i - 1] };
            let label = layer_label(layer);
            let ring = texture::layer(kinds[i], i, &d, inner, drawn[i], &label);
            let _ = writeln!(svg, "{ring}");
        } else {
            let _ = writeln!(
                svg,
                r##"<path class="layer" d="{d}" fill="{fill}" stroke="#333333" stroke-width="0.5"><title>{label}</title></path>"##,
                fill = colour(layer),
                label = escape(&layer_label(layer)),
            );
        }
    }
    if textured {
        let _ = writeln!(svg, "{}", texture::volume(&half_disc(DISC)));
    }
    for (x, name) in [
        (24.0, "Layer"),
        (264.0, "Radii"),
        (474.0, "Thickness"),
        (594.0, "Share"),
    ] {
        let _ = writeln!(
            svg,
            r#"<text x="{}" y="{header}" font-weight="bold">{name}</text>"#,
            LEGEND_X + x
        );
    }
    let mut y = header;
    for (i, layer) in profile.layers.iter().enumerate().rev() {
        y += ROW;
        let inner = if i == 0 { 0.0 } else { radii[i - 1] };
        let thickness = radii[i] - inner;
        let swatch = if textured {
            texture::swatch(kinds[i], LEGEND_X, y - 13.0)
        } else {
            format!(
                r##"<rect x="{LEGEND_X}" y="{top}" width="{SWATCH}" height="{SWATCH}" fill="{fill}" stroke="#333333" stroke-width="0.5"/>"##,
                top = y - 13.0,
                fill = colour(layer),
            )
        };
        let _ = writeln!(
            svg,
            r##"<g class="row">{swatch}<text x="{label_x}" y="{y}">{label}</text><text x="{radii_x}" y="{y}">{inner}–{outer} km</text><text x="{thick_x}" y="{y}">{thickness} km</text><text x="{share_x}" y="{y}">{share}</text></g>"##,
            label_x = LEGEND_X + 24.0,
            label = escape(&layer_label(layer)),
            radii_x = LEGEND_X + 264.0,
            inner = km(inner),
            outer = km(radii[i]),
            thick_x = LEGEND_X + 474.0,
            thickness = km(thickness),
            share_x = LEGEND_X + 594.0,
            share = share(thickness / outer),
        );
    }
    if widened {
        let _ = writeln!(
            svg,
            r#"<text x="{LEGEND_X}" y="{note}" font-style="italic">Rings thinner than {MIN_RING} px are drawn {MIN_RING} px thick where there is room; the numbers are true.</text>"#
        );
    }
    let mut y = header;
    for i in (0..radii.len()).rev() {
        y += ROW;
        let inner = if i == 0 { 0.0 } else { drawn[i - 1] };
        let _ = writeln!(svg, "{}", leader(cy, inner, drawn[i], y - 13.0));
    }
    svg.push_str("</svg>\n");
    Ok(svg)
}

/// Writes the cross-section of `body` of system `system`, drawn in
/// `style`, to `<out>/<body slug>-<id8>-interior.svg`
/// (`MGS-12345-b-0123abcd-interior.svg`, `<id8>` the first 8 hex digits
/// of the system's id), creating `out` when missing, and
/// returns the path. A cut at a `date` other than the present is
/// `<out>/<body slug>-<id8>-interior-<date>.svg`, `<date>` the 16 hex
/// digits of the date's bits as the keyframe cache writes them, so that
/// it never replaces the present's. The profile is drawn first: when it
/// fails, nothing is created.
pub fn write_cross_section(
    out: &Path,
    system: SystemId,
    body: &Designation,
    profile: &InteriorProfile,
    style: CrossSectionStyle,
    date: Option<Gyr>,
) -> Result<PathBuf, CrossSectionError> {
    let svg = cross_section_svg(body, profile, style)?;
    let at = date.map_or_else(String::new, |d| format!("-{:016x}", d.0.to_bits()));
    let path = out.join(format!("{}-interior{at}.svg", export_stem(system, body)));
    write_atomic(&path, svg.as_bytes()).map_err(CrossSectionError::Io)?;
    Ok(path)
}

/// Writes the cross-section of each body's present interior of system
/// `system`, drawn in `style`, under `out` (created when missing) and
/// returns the paths, in the order of the timelines. A star without an
/// interior profile is skipped; a timeline without a keyframe at its
/// present fails with `NoPresentKeyframe`, before anything is written.
pub fn write_cross_sections(
    out: &Path,
    system: SystemId,
    timelines: &[Timeline],
    style: CrossSectionStyle,
) -> Result<Vec<PathBuf>, CrossSectionError> {
    let mut cuts = Vec::with_capacity(timelines.len());
    for timeline in timelines {
        let (_, present) =
            timeline
                .present_keyframe()
                .ok_or(CrossSectionError::NoPresentKeyframe(PresentError(
                    timeline.body,
                )))?;
        let interior = match present.state() {
            BodyState::Star(star) => star.interior.as_ref(),
            BodyState::Planet(planet) => Some(&planet.interior),
            _ => None,
        };
        if let Some(interior) = interior {
            cuts.push((timeline.body, interior));
        }
    }
    cuts.into_iter()
        .map(|(body, interior)| write_cross_section(out, system, &body, interior, style, None))
        .collect()
}

/// The outer radii in metres, checked: at least one, rising from the
/// centre (the trace already refuses a radius that is not a number).
fn checked_radii(profile: &InteriorProfile) -> Result<Vec<f64>, CrossSectionError> {
    if profile.layers.is_empty() {
        return Err(CrossSectionError::Empty);
    }
    profile.validate().map_err(CrossSectionError::Invalid)?;
    let radii: Vec<f64> = profile
        .layers
        .iter()
        .map(|layer| layer.outer_radius.value().0)
        .collect();
    if radii[0] <= 0.0 {
        return Err(CrossSectionError::Radius);
    }
    Ok(radii)
}

/// The drawn radius of each layer (centre out) and whether a ring was
/// widened: true scale, then from the surface down each ring is at
/// least [`MIN_RING`] px thick, never below the centre.
fn drawn_radii(radii: &[f64]) -> (Vec<f64>, bool) {
    let outer = radii[radii.len() - 1];
    let mut drawn: Vec<f64> = radii.iter().map(|r| r / outer * DISC).collect();
    let last = drawn.len() - 1;
    drawn[last] = DISC;
    let mut widened = false;
    for i in (0..last).rev() {
        let limit = (drawn[i + 1] - MIN_RING).max(0.0);
        if drawn[i] > limit {
            drawn[i] = limit;
            widened = true;
        }
    }
    let core_too_thin = drawn[0] < MIN_RING;
    (drawn, widened || core_too_thin)
}

/// The leader line of a layer drawn between `inner` and `outer` px from
/// the centre, whose legend swatch starts at `swatch_top`: from a dot
/// in the middle of the ring to the left of the swatch, along the ray
/// from the centre, so no two leaders cross.
fn leader(cy: f64, inner: f64, outer: f64, swatch_top: f64) -> String {
    let (end_x, end_y) = (LEGEND_X - LEADER_GAP, swatch_top + SWATCH / 2.0);
    let (dx, dy) = (end_x - CENTRE_X, end_y - cy);
    let along = (inner + outer) / 2.0 / dx.hypot(dy);
    let (x, y) = (CENTRE_X + dx * along, cy + dy * along);
    let d = format!("M {} {} L {} {}", px(x), px(y), px(end_x), px(end_y));
    format!(
        r##"<g class="leader"><path d="{d}" fill="none" stroke="#ffffff" stroke-opacity="0.8" stroke-width="2.2"/><path d="{d}" fill="none" stroke="#222222" stroke-width="0.8"/><circle cx="{}" cy="{}" r="2" fill="#222222" stroke="#ffffff" stroke-width="0.8"/></g>"##,
        px(x),
        px(y),
    )
}

/// The fill of a layer: by zone for a star; by phase for a solid mantle
/// or ice (the lower mantle darker, the ices darker with pressure); else
/// by material and state.
fn colour(layer: &Layer) -> &'static str {
    if let Some(zone) = &layer.transport {
        return match zone.value() {
            Transport::Radiative => "#ffd34d",
            Transport::Convective => "#ff8c1a",
            _ => FALLBACK,
        };
    }
    if *layer.state.value() == MatterState::Solid
        && let Some(phase) = &layer.phase
    {
        let fill = match phase.value() {
            LayerPhase::OlivinePyroxene | LayerPhase::HydratedSilicate => Some("#8b5a2b"),
            LayerPhase::BridgmanitePericlase => Some("#6b4423"),
            LayerPhase::IceIh => Some("#cfe8f5"),
            LayerPhase::IceIii => Some("#b9d9ec"),
            LayerPhase::IceV => Some("#a5cae2"),
            LayerPhase::IceVi => Some("#92b9d3"),
            LayerPhase::IceVii => Some("#7fa8c4"),
            _ => None,
        };
        if let Some(fill) = fill {
            return fill;
        }
    }
    match (layer.material.value(), layer.state.value()) {
        (Material::Iron, MatterState::Liquid) => "#c8643c",
        (Material::Iron, _) => "#8c8c96",
        (Material::Rock, MatterState::PartlyMolten) => "#c0703a",
        (Material::Rock, MatterState::Porous) => "#b09a78",
        (Material::Rock, _) => "#8b5a2b",
        (Material::RockIce, _) => "#9aa5a8",
        (Material::Water, MatterState::Solid) | (Material::Ice, _) => "#cfe8f5",
        (Material::Water, _) => "#2f6fb3",
        (Material::Steam, _) => "#e3e3e3",
        (Material::Envelope, MatterState::Liquid) => "#b89a5a",
        (Material::Envelope, _) => "#dcc48e",
        (Material::Plasma, _) => "#ffb347",
        _ => FALLBACK,
    }
}

/// A length in metres as km: one decimal under 10 km, else whole with
/// its thousands grouped by commas ("3,409,812").
fn km(metres: f64) -> String {
    let km = metres / 1000.0;
    if km != 0.0 && km < 10.0 {
        return format!("{km:.1}");
    }
    let digits = format!("{km:.0}");
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// A share of the radius in percent, one decimal; "< 0.1 %" below.
fn share(fraction: f64) -> String {
    let percent = fraction * 100.0;
    if percent < 0.05 {
        "&lt; 0.1 %".to_owned()
    } else {
        format!("{percent:.1} %")
    }
}

/// A coordinate with at most two decimals, trailing zeros dropped.
fn px(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Text made safe inside an SVG element or attribute.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::{colour, escape};
    use timeline::fixtures::leaf;
    use timeline::{Layer, LayerPhase, Material, MatterState, Trace};

    fn layer(material: Material, state: MatterState, phase: Option<LayerPhase>) -> Layer {
        let mut trace = Trace::new();
        Layer {
            outer_radius: leaf(&mut trace, "test.radius", science::units::Metre(1.0)),
            mass: leaf(&mut trace, "test.mass", science::units::Kilogram(1.0)),
            material: leaf(&mut trace, "test.material", material),
            state: leaf(&mut trace, "test.state", state),
            transport: None,
            phase: phase.map(|p| leaf(&mut trace, "test.phase", p)),
        }
    }

    #[test]
    fn the_two_mantles_have_two_shades() {
        let rock = |phase| colour(&layer(Material::Rock, MatterState::Solid, Some(phase)));
        assert_ne!(
            rock(LayerPhase::OlivinePyroxene),
            rock(LayerPhase::BridgmanitePericlase)
        );
    }

    #[test]
    fn a_hydrated_silicate_core_takes_the_upper_mantle_fill() {
        let rock = |phase| colour(&layer(Material::Rock, MatterState::Solid, Some(phase)));
        assert_eq!(rock(LayerPhase::HydratedSilicate), "#8b5a2b");
        let hydrated = layer(
            Material::Rock,
            MatterState::Solid,
            Some(LayerPhase::HydratedSilicate),
        );
        assert_eq!(
            super::texture::kind(&hydrated),
            super::texture::Kind::UpperMantle
        );
    }

    #[test]
    fn each_ice_has_its_shade() {
        let mut fills: Vec<_> = [
            LayerPhase::IceIh,
            LayerPhase::IceIii,
            LayerPhase::IceV,
            LayerPhase::IceVi,
            LayerPhase::IceVii,
        ]
        .map(|phase| colour(&layer(Material::Ice, MatterState::Solid, Some(phase))))
        .to_vec();
        fills.sort_unstable();
        fills.dedup();
        assert_eq!(fills.len(), 5, "{fills:?}");
    }

    #[test]
    fn a_layer_without_a_phase_keeps_its_fill() {
        assert_eq!(
            colour(&layer(Material::Rock, MatterState::Solid, None)),
            "#8b5a2b"
        );
        assert_eq!(
            colour(&layer(Material::Ice, MatterState::Solid, None)),
            "#cfe8f5"
        );
    }

    #[test]
    fn a_layer_not_solid_keeps_its_state_fill() {
        let molten = layer(
            Material::Rock,
            MatterState::PartlyMolten,
            Some(LayerPhase::BridgmanitePericlase),
        );
        assert_eq!(colour(&molten), "#c0703a");
    }

    #[test]
    fn text_is_escaped_for_svg() {
        assert_eq!(escape(r#"a & <b> "c""#), "a &amp; &lt;b&gt; &quot;c&quot;");
    }
}

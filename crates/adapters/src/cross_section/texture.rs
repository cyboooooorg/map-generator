//! The textured style of a cross-section: a palette of three tints per
//! kind of layer, a radial gradient per ring for volume, a sphere
//! shading over the disc, and a texture per material, phase and stellar
//! zone. Every noise is an `feTurbulence` with a fixed seed, so the
//! bytes depend only on the profile.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use timeline::{Layer, LayerPhase, Material, MatterState, Transport};

use super::{CENTRE_X, DISC, SWATCH, TOP, WIDTH, escape, px};

/// The centre of the cut, in px from the top.
const CY: f64 = TOP + DISC;

/// What a layer is drawn as: one per (base, light, dark) palette entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Kind {
    UpperMantle,
    LowerMantle,
    Rock,
    MoltenRock,
    PorousRock,
    LiquidIron,
    SolidIron,
    IceIh,
    IceIii,
    IceV,
    IceVi,
    IceVii,
    Ice,
    RockIce,
    Water,
    Steam,
    GasEnvelope,
    LiquidEnvelope,
    Convective,
    Radiative,
    Plasma,
    /// A material, state, phase or zone the table does not know.
    Unknown,
}

/// The kind of `layer`, in the order of the schematic fill: by zone for
/// a star, by phase for a solid with one, else by material and state.
pub(super) fn kind(layer: &Layer) -> Kind {
    if let Some(zone) = &layer.transport {
        return match zone.value() {
            Transport::Radiative => Kind::Radiative,
            Transport::Convective => Kind::Convective,
            _ => Kind::Unknown,
        };
    }
    if *layer.state.value() == MatterState::Solid
        && let Some(phase) = &layer.phase
    {
        let by_phase = match phase.value() {
            LayerPhase::OlivinePyroxene | LayerPhase::HydratedSilicate => Some(Kind::UpperMantle),
            LayerPhase::BridgmanitePericlase => Some(Kind::LowerMantle),
            LayerPhase::IceIh => Some(Kind::IceIh),
            LayerPhase::IceIii => Some(Kind::IceIii),
            LayerPhase::IceV => Some(Kind::IceV),
            LayerPhase::IceVi => Some(Kind::IceVi),
            LayerPhase::IceVii => Some(Kind::IceVii),
            _ => None,
        };
        if let Some(kind) = by_phase {
            return kind;
        }
    }
    match (layer.material.value(), layer.state.value()) {
        (Material::Iron, MatterState::Liquid) => Kind::LiquidIron,
        (Material::Iron, _) => Kind::SolidIron,
        (Material::Rock, MatterState::PartlyMolten) => Kind::MoltenRock,
        (Material::Rock, MatterState::Porous) => Kind::PorousRock,
        (Material::Rock, _) => Kind::Rock,
        (Material::RockIce, _) => Kind::RockIce,
        (Material::Water, MatterState::Solid) | (Material::Ice, _) => Kind::Ice,
        (Material::Water, _) => Kind::Water,
        (Material::Steam, _) => Kind::Steam,
        (Material::Envelope, MatterState::Liquid) => Kind::LiquidEnvelope,
        (Material::Envelope, _) => Kind::GasEnvelope,
        (Material::Plasma, _) => Kind::Plasma,
        _ => Kind::Unknown,
    }
}

impl Kind {
    /// The (base, light, dark) tints: the swatch, the inner edge of the
    /// ring and its outer edge.
    fn palette(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::UpperMantle => ("#9a6434", "#b98352", "#6e4421"),
            Self::LowerMantle => ("#6b4423", "#875a35", "#4a2d16"),
            Self::Rock => ("#8b5a2b", "#a87447", "#5f3c1b"),
            Self::MoltenRock => ("#c0703a", "#e09050", "#8a4a22"),
            Self::PorousRock => ("#b09a78", "#cbb795", "#8a7658"),
            Self::LiquidIron => ("#d0683a", "#f09a5a", "#9a4022"),
            Self::SolidIron => ("#8c8c96", "#b4b4be", "#5e5e68"),
            Self::IceIh => ("#dbeef8", "#f4fbff", "#b4d4e6"),
            Self::IceIii => ("#c4e0f0", "#e2f1f9", "#9fc5dc"),
            Self::IceV => ("#acd0e6", "#cde4f2", "#89b2cc"),
            Self::IceVi => ("#94bfda", "#b6d5e8", "#729fbe"),
            Self::IceVii => ("#7ca9c8", "#9cc1da", "#5a87a8"),
            Self::Ice => ("#cfe8f5", "#eef8fd", "#a8cbe0"),
            Self::RockIce => ("#9aa5a8", "#b8c2c4", "#727d80"),
            Self::Water => ("#2f6fb3", "#5592d0", "#1d4c80"),
            Self::Steam => ("#e3e3e3", "#f6f6f6", "#c2c2c2"),
            Self::GasEnvelope => ("#dcc48e", "#efdcae", "#b49a62"),
            Self::LiquidEnvelope => ("#b89a5a", "#d2b67a", "#8c7240"),
            Self::Convective => ("#ff8c1a", "#ffb04a", "#d8600a"),
            Self::Radiative => ("#ffd34d", "#ffe58a", "#f0a828"),
            Self::Plasma => ("#ffb347", "#ffcf80", "#e08a20"),
            Self::Unknown => ("#999999", "#999999", "#999999"),
        }
    }

    fn texture(self) -> Texture {
        match self {
            Self::UpperMantle | Self::Rock => Texture::Noise(Def::GrainCoarse),
            Self::LowerMantle => Texture::Noise(Def::GrainFine),
            Self::MoltenRock | Self::RockIce => Texture::Noise(Def::Mottle),
            Self::PorousRock => Texture::Noise(Def::Pores),
            Self::SolidIron => Texture::Noise(Def::Brushed),
            Self::Steam => Texture::Noise(Def::Wisps),
            Self::Convective | Self::Plasma => Texture::Noise(Def::Cells),
            Self::Ice => Texture::Noise(Def::Facets),
            Self::IceIh => Texture::Lattice(Def::LatticeIh),
            Self::IceIii => Texture::Lattice(Def::LatticeIii),
            Self::IceV => Texture::Lattice(Def::LatticeV),
            Self::IceVi => Texture::Lattice(Def::LatticeVi),
            Self::IceVii => Texture::Lattice(Def::LatticeVii),
            Self::LiquidIron | Self::Water => Texture::Sheen,
            Self::GasEnvelope => Texture::Bands(Def::BandsGas),
            Self::LiquidEnvelope => Texture::Bands(Def::BandsLiquid),
            Self::Radiative => Texture::Streaks,
            Self::Unknown => Texture::None,
        }
    }
}

/// How a ring is textured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Texture {
    /// A noise filter over the ring.
    Noise(Def),
    /// A crystal lattice over pale facets.
    Lattice(Def),
    /// A smooth diagonal highlight.
    Sheen,
    /// Soft concentric bands.
    Bands(Def),
    /// Fine radial streaks, clipped to the ring.
    Streaks,
    /// A plain fill.
    None,
}

impl Texture {
    /// The shared `<defs>` entries the texture uses.
    fn defs(self) -> &'static [Def] {
        match self {
            Self::Noise(Def::GrainCoarse) => &[Def::GrainCoarse],
            Self::Noise(Def::GrainFine) => &[Def::GrainFine],
            Self::Noise(Def::Mottle) => &[Def::Mottle],
            Self::Noise(Def::Pores) => &[Def::Pores],
            Self::Noise(Def::Brushed) => &[Def::Brushed],
            Self::Noise(Def::Wisps) => &[Def::Wisps],
            Self::Noise(Def::Cells) => &[Def::Cells],
            Self::Noise(_) => &[Def::Facets],
            Self::Lattice(Def::LatticeIh) => &[Def::Facets, Def::LatticeIh],
            Self::Lattice(Def::LatticeIii) => &[Def::Facets, Def::LatticeIii],
            Self::Lattice(Def::LatticeV) => &[Def::Facets, Def::LatticeV],
            Self::Lattice(Def::LatticeVi) => &[Def::Facets, Def::LatticeVi],
            Self::Lattice(_) => &[Def::Facets, Def::LatticeVii],
            Self::Sheen => &[Def::Sheen, Def::SheenSwatch],
            Self::Bands(Def::BandsGas) => &[Def::BandsGas],
            Self::Bands(_) => &[Def::BandsLiquid],
            Self::Streaks | Self::None => &[],
        }
    }
}

/// A shared `<defs>` entry; the order of the variants is the order in
/// the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Def {
    GrainCoarse,
    GrainFine,
    Mottle,
    Pores,
    Brushed,
    Wisps,
    Cells,
    Facets,
    Sheen,
    SheenSwatch,
    BandsGas,
    BandsLiquid,
    LatticeIh,
    LatticeIii,
    LatticeV,
    LatticeVi,
    LatticeVii,
    Volume,
}

/// An `feTurbulence` noise turned into a tinted mask cut to the shape.
struct Noise {
    kind: &'static str,
    frequency: &'static str,
    octaves: u8,
    seed: u8,
    table: &'static str,
    colour: &'static str,
}

impl Def {
    fn id(self) -> &'static str {
        match self {
            Self::GrainCoarse => "grain-coarse",
            Self::GrainFine => "grain-fine",
            Self::Mottle => "mottle",
            Self::Pores => "pores",
            Self::Brushed => "brushed",
            Self::Wisps => "wisps",
            Self::Cells => "cells",
            Self::Facets => "facets",
            Self::Sheen => "sheen",
            Self::SheenSwatch => "sheen-swatch",
            Self::BandsGas => "bands-gas",
            Self::BandsLiquid => "bands-liquid",
            Self::LatticeIh => "lat-ih",
            Self::LatticeIii => "lat-iii",
            Self::LatticeV => "lat-v",
            Self::LatticeVi => "lat-vi",
            Self::LatticeVii => "lat-vii",
            Self::Volume => "volume",
        }
    }

    fn noise(self) -> Option<Noise> {
        let noise = |kind, frequency, octaves, seed, table, colour| Noise {
            kind,
            frequency,
            octaves,
            seed,
            table,
            colour,
        };
        let fractal = "fractalNoise";
        Some(match self {
            Self::GrainCoarse => noise(fractal, "0.55", 3, 7, "0 0 0 0.35 0.7", "#2a1608"),
            Self::GrainFine => noise(fractal, "1.2", 2, 11, "0 0 0 0.4 0.8", "#1a0c04"),
            Self::Mottle => noise(fractal, "0.08", 3, 3, "0 0 0.25 0.5", "#ffffff"),
            Self::Pores => noise(fractal, "0.9", 1, 5, "0 0 0 0 0 0.8", "#3a2a18"),
            Self::Brushed => noise(fractal, "0.01 0.9", 2, 13, "0 0.15 0.35", "#ffffff"),
            Self::Wisps => noise(fractal, "0.03 0.09", 4, 17, "0 0 0.3 0.6", "#9a9a9a"),
            Self::Cells => noise("turbulence", "0.07", 2, 23, "0.55 0.2 0 0 0", "#a83a00"),
            Self::Facets => noise(fractal, "0.05", 1, 29, "0 0.15 0 0.25 0 0.35", "#ffffff"),
            _ => return None,
        })
    }

    /// The element, on one line.
    fn element(self, height: f64) -> String {
        if let Some(noise) = self.noise() {
            return format!(
                r#"<filter id="{id}" filterUnits="userSpaceOnUse" x="0" y="0" width="{WIDTH}" height="{height}"><feTurbulence type="{kind}" baseFrequency="{frequency}" numOctaves="{octaves}" seed="{seed}" result="noise"/><feColorMatrix in="noise" type="luminanceToAlpha" result="luminance"/><feComponentTransfer in="luminance" result="mask"><feFuncA type="table" tableValues="{table}"/></feComponentTransfer><feFlood flood-color="{colour}" result="ink"/><feComposite in="ink" in2="mask" operator="in" result="texture"/><feComposite in="texture" in2="SourceAlpha" operator="in"/></filter>"#,
                id = self.id(),
                height = px(height),
                kind = noise.kind,
                frequency = noise.frequency,
                octaves = noise.octaves,
                seed = noise.seed,
                table = noise.table,
                colour = noise.colour,
            );
        }
        let lattice = r##"fill="none" stroke="#ffffff" stroke-opacity="0.55" stroke-width="0.6""##;
        let centre = format!(r#"cx="{CENTRE_X}" cy="{CY}""#);
        match self {
            Self::Sheen => format!(
                r##"<linearGradient id="sheen" gradientUnits="userSpaceOnUse" x1="{CENTRE_X}" y1="{TOP}" x2="{x2}" y2="{y2}"><stop offset="0" stop-color="#ffffff" stop-opacity="0"/><stop offset="0.35" stop-color="#ffffff" stop-opacity="0.35"/><stop offset="0.5" stop-color="#ffffff" stop-opacity="0"/></linearGradient>"##,
                x2 = CENTRE_X + DISC,
                y2 = TOP + 2.0 * DISC,
            ),
            Self::SheenSwatch => r##"<linearGradient id="sheen-swatch" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ffffff" stop-opacity="0"/><stop offset="0.35" stop-color="#ffffff" stop-opacity="0.35"/><stop offset="0.5" stop-color="#ffffff" stop-opacity="0"/></linearGradient>"##.to_owned(),
            Self::BandsGas | Self::BandsLiquid => {
                let (r, opacity) = if self == Self::BandsGas {
                    (9, "0.22")
                } else {
                    (5, "0.18")
                };
                format!(
                    r##"<radialGradient id="{id}" gradientUnits="userSpaceOnUse" {centre} r="{r}" spreadMethod="repeat"><stop offset="0" stop-color="#5a4020" stop-opacity="0"/><stop offset="0.5" stop-color="#5a4020" stop-opacity="{opacity}"/><stop offset="1" stop-color="#5a4020" stop-opacity="0"/></radialGradient>"##,
                    id = self.id(),
                )
            }
            Self::LatticeIh => format!(
                r#"<pattern id="lat-ih" patternUnits="userSpaceOnUse" width="18" height="10.39"><path d="M 0 5.2 L 3 0 L 9 0 L 12 5.2 L 9 10.39 L 3 10.39 Z M 12 5.2 L 18 5.2" {lattice}/></pattern>"#
            ),
            Self::LatticeIii => cell("lat-iii", 7, 10, "", lattice),
            Self::LatticeV => cell("lat-v", 8, 8, r#" patternTransform="skewX(-25)""#, lattice),
            Self::LatticeVi => cell("lat-vi", 5, 8, "", lattice),
            Self::LatticeVii => cell("lat-vii", 5, 5, "", lattice),
            Self::Volume => format!(
                r##"<radialGradient id="volume" gradientUnits="userSpaceOnUse" {centre} r="{DISC}"><stop offset="0" stop-color="#ffffff" stop-opacity="0.18"/><stop offset="0.7" stop-color="#ffffff" stop-opacity="0"/><stop offset="1" stop-color="#000000" stop-opacity="0.3"/></radialGradient>"##
            ),
            _ => String::new(),
        }
    }
}

/// A lattice of rectangular cells `width` × `height`.
fn cell(id: &str, width: u8, height: u8, transform: &str, stroke: &str) -> String {
    format!(
        r#"<pattern id="{id}" patternUnits="userSpaceOnUse" width="{width}" height="{height}"{transform}><rect width="{width}" height="{height}" {stroke}/></pattern>"#
    )
}

/// The shared `<defs>` block of a drawing of `kinds`, `height` px tall:
/// only the entries those kinds use, plus the sphere shading, in a fixed
/// order.
pub(super) fn defs(kinds: &[Kind], height: f64) -> String {
    let used: BTreeSet<Def> = kinds
        .iter()
        .flat_map(|kind| kind.texture().defs().iter().copied())
        .chain([Def::Volume])
        .collect();
    let mut out = String::from("<defs>\n");
    for def in used {
        out.push_str(&def.element(height));
        out.push('\n');
    }
    out.push_str("</defs>");
    out
}

/// The lines of the ring of layer `index` (centre out), of `kind`,
/// drawn by path `d` between `inner` and `outer` px from the centre:
/// its gradient, the ring itself with its `title`, its texture and its
/// outline.
pub(super) fn layer(
    kind: Kind,
    index: usize,
    d: &str,
    inner: f64,
    outer: f64,
    title: &str,
) -> String {
    let (_, light, dark) = kind.palette();
    let texture = kind.texture();
    let offset = if outer > 0.0 { inner / outer } else { 0.0 };
    let clip = if texture == Texture::Streaks {
        format!(r#"<clipPath id="clip-{index}"><path d="{d}"/></clipPath>"#)
    } else {
        String::new()
    };
    let mut out = format!(
        r#"<defs><radialGradient id="ring-{index}" gradientUnits="userSpaceOnUse" cx="{CENTRE_X}" cy="{CY}" r="{r}"><stop offset="{offset:.3}" stop-color="{light}"/><stop offset="1" stop-color="{dark}"/></radialGradient>{clip}</defs>"#,
        r = px(outer),
    );
    let _ = write!(
        out,
        "\n<path class=\"layer\" d=\"{d}\" fill=\"url(#ring-{index})\"><title>{}</title></path>",
        escape(title)
    );
    let overlay = match texture {
        Texture::Streaks => streaks(index),
        other => overlay(other, d),
    };
    if !overlay.is_empty() {
        out.push('\n');
        out.push_str(&overlay);
    }
    let _ = write!(
        out,
        r##"
<path d="{d}" fill="none" stroke="#222222" stroke-width="0.6"/>"##
    );
    out
}

/// The texture of a shape drawn by path `d`, streaks aside.
fn overlay(texture: Texture, d: &str) -> String {
    match texture {
        Texture::Noise(def) => format!(
            r##"<path d="{d}" fill="#000000" filter="url(#{})"/>"##,
            def.id()
        ),
        Texture::Lattice(def) => format!(
            r##"<path d="{d}" fill="#000000" filter="url(#facets)"/><path d="{d}" fill="url(#{})"/>"##,
            def.id()
        ),
        Texture::Sheen => format!(r#"<path d="{d}" fill="url(#sheen)"/>"#),
        Texture::Bands(def) => format!(r#"<path d="{d}" fill="url(#{})"/>"#, def.id()),
        Texture::Streaks | Texture::None => String::new(),
    }
}

/// Sixty radial lines from the centre, every 3° across the half disc,
/// clipped to the ring `index`.
fn streaks(index: usize) -> String {
    let mut out = format!(r#"<g clip-path="url(#clip-{index})">"#);
    for step in 0..60_u32 {
        let angle = (f64::from(step) * 3.0 - 90.0).to_radians();
        let _ = write!(
            out,
            r##"<line x1="{CENTRE_X}" y1="{CY}" x2="{}" y2="{}" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"/>"##,
            px(CENTRE_X + 260.0 * angle.cos()),
            px(CY + 260.0 * angle.sin()),
        );
    }
    out.push_str("</g>");
    out
}

/// The legend swatch of `kind` whose top left corner is (`x`, `y`): its
/// base tint, its texture, its outline. Textures drawn in the space of
/// the disc (sheen, bands, streaks) get a swatch-sized equivalent, so a
/// swatch looks the same on every legend row.
pub(super) fn swatch(kind: Kind, x: f64, y: f64) -> String {
    let (base, ..) = kind.palette();
    let (left, top) = (px(x), px(y));
    let square = format!(r#"x="{left}" y="{top}" width="{SWATCH}" height="{SWATCH}""#);
    let mut out = format!(r#"<rect {square} fill="{base}"/>"#);
    match kind.texture() {
        Texture::Streaks => {
            for dx in (0..=12).step_by(3) {
                let dx = f64::from(dx);
                let _ = write!(
                    out,
                    r##"<line x1="{}" y1="{top}" x2="{}" y2="{}" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"/>"##,
                    px(x + dx),
                    px(x + dx + 3.0),
                    px(y + SWATCH),
                );
            }
        }
        Texture::Sheen => {
            let _ = write!(out, r#"<rect {square} fill="url(#sheen-swatch)"/>"#);
        }
        Texture::Bands(def) => {
            let step = if def == Def::BandsGas { 9.0 } else { 5.0 };
            let mut offset = 0.0;
            while offset < SWATCH {
                let _ = write!(
                    out,
                    r##"<rect x="{left}" y="{}" width="{SWATCH}" height="{}" fill="#5a4020" fill-opacity="0.15"/>"##,
                    px(y + offset),
                    px(f64::min(step / 2.0, SWATCH - offset)),
                );
                offset += step;
            }
        }
        other => {
            let d = format!("M {left} {top} h {SWATCH} v {SWATCH} h -{SWATCH} Z");
            out.push_str(&overlay(other, &d));
        }
    }
    let _ = write!(
        out,
        r##"<rect {square} fill="none" stroke="#333333" stroke-width="0.5"/>"##
    );
    out
}

/// The sphere shading over the outermost half disc, drawn by `d`.
pub(super) fn volume(d: &str) -> String {
    format!(r#"<path d="{d}" fill="url(#volume)"/>"#)
}

#[cfg(test)]
mod tests {
    use super::{Kind, Texture, defs, layer, swatch};

    #[test]
    fn each_phase_and_zone_has_its_own_texture() {
        assert_ne!(Kind::UpperMantle.texture(), Kind::LowerMantle.texture());
        assert_ne!(Kind::Radiative.texture(), Kind::Convective.texture());
        let mut ices: Vec<_> = [
            Kind::IceIh,
            Kind::IceIii,
            Kind::IceV,
            Kind::IceVi,
            Kind::IceVii,
        ]
        .map(|kind| format!("{:?}", kind.texture()))
        .to_vec();
        ices.sort_unstable();
        ices.dedup();
        assert_eq!(ices.len(), 5, "{ices:?}");
    }

    #[test]
    fn a_kind_the_table_does_not_know_is_a_plain_fill() {
        assert_eq!(Kind::Unknown.texture(), Texture::None);
        assert_eq!(Kind::Unknown.palette().0, "#999999");
        let ring = layer(Kind::Unknown, 0, "M 40 70 Z", 0.0, 240.0, "x");
        assert!(!ring.contains("filter="), "{ring}");
        assert!(!swatch(Kind::Unknown, 320.0, 91.0).contains("filter="));
        assert_eq!(defs(&[Kind::Unknown], 580.0).matches("<filter").count(), 0);
    }

    #[test]
    fn a_sheen_swatch_is_the_same_on_every_legend_row() {
        let strip = |svg: String| svg.replace("139", "Y").replace("259", "Y");
        let high = swatch(Kind::LiquidIron, 320.0, 139.0);
        let low = swatch(Kind::LiquidIron, 320.0, 259.0);
        assert!(high.contains("url(#sheen-swatch)"), "{high}");
        assert_eq!(strip(high), strip(low));
        assert!(defs(&[Kind::Water], 580.0).contains(r#"id="sheen-swatch""#));
    }

    #[test]
    fn titles_are_escaped_in_the_textured_style() {
        let ring = layer(Kind::Rock, 0, "M 40 70 Z", 0.0, 240.0, r#"a & <b> "c""#);
        assert!(
            ring.contains("<title>a &amp; &lt;b&gt; &quot;c&quot;</title>"),
            "{ring}"
        );
    }

    #[test]
    fn a_core_drawn_with_no_radius_has_a_finite_gradient() {
        let ring = layer(Kind::LiquidIron, 0, "M 40 310 Z", 0.0, 0.0, "core");
        assert!(ring.contains(r#"offset="0.000""#), "{ring}");
        assert!(!ring.contains("NaN"));
    }

    #[test]
    fn the_defs_are_in_a_fixed_order_whatever_the_kinds() {
        let a = defs(&[Kind::IceIh, Kind::Rock, Kind::Steam], 580.0);
        let b = defs(&[Kind::Steam, Kind::IceIh, Kind::Rock], 580.0);
        assert_eq!(a, b);
    }
}

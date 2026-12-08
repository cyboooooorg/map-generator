//! Figures of the science book (`docs/science`), drawn as SVG from the laws
//! of the `science` crate. See README.md.

mod giants;
mod stars;

use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};

use std::sync::OnceLock;

use plotters::backend::SVGBackend;
use plotters::coord::Shift;
use plotters::drawing::{DrawingArea, IntoDrawingArea};
use plotters::style::{FontStyle, register_font};

/// Noto Sans Regular 2.015 (SIL OFL 1.1, see fonts/OFL.txt): text is
/// measured with this font on every machine, never with a system one.
const FONT_BYTES: &[u8] = include_bytes!("../fonts/NotoSans-Regular.ttf");

/// One figure: the file stem under `docs/science/figures/` and its drawing
/// in a language.
pub struct Figure {
    pub name: &'static str,
    pub render: fn(Lang) -> Result<String, FigureError>,
}

/// The languages of the book: each figure is written as `<name>.svg` and
/// `<name>.fr.svg`, the French one for the pages of `po/fr.po`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Fr,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Fr];

    /// What goes between the figure's name and `.svg`.
    pub fn suffix(self) -> &'static str {
        match self {
            Lang::En => "",
            Lang::Fr => ".fr",
        }
    }

    /// The label in this language.
    pub(crate) fn pick(self, en: &'static str, fr: &'static str) -> &'static str {
        match self {
            Lang::En => en,
            Lang::Fr => fr,
        }
    }

    /// A tick label without a spurious decimal: `0.1`, `1`, `10000`; in
    /// French `0,1` and `10 000` (U+202F from five digits, as in the text).
    pub(crate) fn tick(self, value: f64) -> String {
        self.number(format!("{value}"))
    }

    /// A number written the English way, in this language.
    pub(crate) fn number(self, english: String) -> String {
        if self == Lang::En {
            return english;
        }
        let (int, frac) = english.split_once('.').unwrap_or((&english, ""));
        let (sign, digits) = int.strip_prefix('-').map_or(("", int), |d| ("-", d));
        let mut grouped = String::new();
        for (i, c) in digits.chars().enumerate() {
            if digits.len() >= 5 && i > 0 && (digits.len() - i) % 3 == 0 {
                grouped.push('\u{202f}');
            }
            grouped.push(c);
        }
        let frac = if frac.is_empty() {
            String::new()
        } else {
            format!(",{frac}")
        };
        format!("{sign}{grouped}{frac}")
    }
}

/// What can go wrong while drawing or comparing a figure. It displays in
/// the workspace's error format, `<code>[: key=value, ...]` (see "Error
/// codes" in `crates/timeline/README.md`), with the codes of README.md.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FigureError {
    /// The drawing backend refused an element: the backend's text.
    Draw(String),
    /// The committed font did not register as a font.
    InvalidFont,
    /// A figure file or its directory could not be read, written or
    /// created: the path and the operating system's text.
    Io { path: PathBuf, error: String },
}

impl FigureError {
    fn io(path: &Path, error: &std::io::Error) -> Self {
        Self::Io {
            path: path.to_path_buf(),
            error: error.to_string(),
        }
    }
}

impl fmt::Display for FigureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Draw(error) => write!(f, "figures.draw: {error}"),
            Self::InvalidFont => f.write_str("figures.invalid-font"),
            Self::Io { path, error } => write!(f, "figures.io: path={path:?}, {error}"),
        }
    }
}

impl Error for FigureError {}

/// Every figure of the book. Each one is added here by its own function.
pub fn figures() -> Vec<Figure> {
    vec![
        Figure {
            name: "main-sequence",
            render: stars::main_sequence_figure,
        },
        Figure {
            name: "giant-radius",
            render: giants::giant_radius_figure,
        },
    ]
}

/// The file name of a figure in a language: `<name>.svg`, `<name>.fr.svg`.
fn file_name(figure: &Figure, lang: Lang) -> String {
    format!("{}{}.svg", figure.name, lang.suffix())
}

/// The figure files under `dir` that are missing or differ from a fresh
/// drawing, in the order of [`figures`] then [`Lang::ALL`]. A missing
/// `dir` makes all stale.
pub fn stale(dir: &Path) -> Result<Vec<String>, FigureError> {
    stale_of(&figures(), dir)
}

fn stale_of(figures: &[Figure], dir: &Path) -> Result<Vec<String>, FigureError> {
    let mut stale = Vec::new();
    for figure in figures {
        for lang in Lang::ALL {
            let fresh = (figure.render)(lang)?;
            let name = file_name(figure, lang);
            let path = dir.join(&name);
            match std::fs::read_to_string(&path) {
                Ok(on_disk) if on_disk == fresh => {}
                Ok(_) => stale.push(name),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => stale.push(name),
                Err(e) => return Err(FigureError::io(&path, &e)),
            }
        }
    }
    Ok(stale)
}

/// Writes every figure in every language under `dir`, creating it, and
/// returns the file names written.
pub fn write(dir: &Path) -> Result<Vec<String>, FigureError> {
    std::fs::create_dir_all(dir).map_err(|e| FigureError::io(dir, &e))?;
    let mut written = Vec::new();
    for figure in figures() {
        for lang in Lang::ALL {
            let name = file_name(&figure, lang);
            let path = dir.join(&name);
            std::fs::write(&path, (figure.render)(lang)?)
                .map_err(|e| FigureError::io(&path, &e))?;
            written.push(name);
        }
    }
    Ok(written)
}

/// Renders a `width` by `height` SVG through `draw`, after registering the
/// committed font once: every figure draws through it, so none can measure
/// text with a system font.
pub(crate) fn svg(
    width: u32,
    height: u32,
    draw: impl FnOnce(DrawingArea<SVGBackend, Shift>) -> Result<(), FigureError>,
) -> Result<String, FigureError> {
    static FONT: OnceLock<bool> = OnceLock::new();
    if !*FONT.get_or_init(|| register_font("sans-serif", FontStyle::Normal, FONT_BYTES).is_ok()) {
        return Err(FigureError::InvalidFont);
    }
    let mut out = String::new();
    {
        let area = SVGBackend::with_string(&mut out, (width, height)).into_drawing_area();
        draw(area)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use plotters::prelude::*;

    /// A test-only figure: one line and a text label.
    fn sample(_: Lang) -> Result<String, FigureError> {
        svg(200, 100, |area| {
            area.fill(&WHITE)
                .map_err(|e| FigureError::Draw(e.to_string()))?;
            let mut chart = ChartBuilder::on(&area)
                .margin(10)
                .build_cartesian_2d(0.0..1.0, 0.0..1.0)
                .map_err(|e| FigureError::Draw(e.to_string()))?;
            chart
                .draw_series(LineSeries::new([(0.0, 0.0), (1.0, 1.0)], &BLACK))
                .map_err(|e| FigureError::Draw(e.to_string()))?;
            area.draw(&Text::new("label", (20, 20), ("sans-serif", 14)))
                .map_err(|e| FigureError::Draw(e.to_string()))?;
            area.present().map_err(|e| FigureError::Draw(e.to_string()))
        })
    }

    #[test]
    fn the_committed_font_measures_text() {
        use plotters::style::{FontTransform, IntoFont};
        sample(Lang::En).unwrap();
        let (width, height) = ("sans-serif", 14)
            .into_font()
            .transform(FontTransform::None)
            .box_size("label")
            .expect("the registered font measures text");
        // Measured once from the committed Noto Sans 2.015: a different
        // font file, or a system font taking over, changes the box. That
        // the bytes are identical across platforms rests on
        // `figures --check` in CI, not on this test.
        assert_eq!((width, height), (23, 11));
    }

    #[test]
    fn rendering_twice_gives_the_same_bytes() {
        assert_eq!(sample(Lang::En).unwrap(), sample(Lang::En).unwrap());
    }

    #[test]
    fn french_ticks_take_a_decimal_comma_and_group_five_digits() {
        assert_eq!(Lang::Fr.tick(0.1), "0,1");
        assert_eq!(Lang::Fr.tick(1000.0), "1000");
        assert_eq!(Lang::Fr.tick(10000.0), "10\u{202f}000");
        assert_eq!(Lang::Fr.tick(-123456.5), "-123\u{202f}456,5");
        assert_eq!(Lang::En.tick(10000.0), "10000");
        assert_eq!(Lang::En.tick(0.1), "0.1");
    }

    fn only_figure() -> Vec<Figure> {
        vec![Figure {
            name: "sample",
            render: sample,
        }]
    }

    #[test]
    fn a_missing_file_is_stale() {
        let dir = tempfile::tempdir().unwrap();
        let both = ["sample.svg", "sample.fr.svg"];
        assert_eq!(stale_of(&only_figure(), dir.path()).unwrap(), both);
        assert_eq!(
            stale_of(&only_figure(), &dir.path().join("absent")).unwrap(),
            both
        );
    }

    #[test]
    fn a_changed_file_is_stale() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("sample.svg"), "<svg/>").unwrap();
        std::fs::write(dir.path().join("sample.fr.svg"), sample(Lang::Fr).unwrap()).unwrap();
        assert_eq!(
            stale_of(&only_figure(), dir.path()).unwrap(),
            ["sample.svg"]
        );
    }

    #[test]
    fn a_fresh_file_is_not_stale() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("sample.svg"), sample(Lang::En).unwrap()).unwrap();
        std::fs::write(dir.path().join("sample.fr.svg"), sample(Lang::Fr).unwrap()).unwrap();
        assert!(stale_of(&only_figure(), dir.path()).unwrap().is_empty());
    }

    #[test]
    fn figure_names_are_unique() {
        let mut names: Vec<_> = figures().iter().map(|f| f.name).collect();
        names.sort_unstable();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n);
    }

    #[test]
    fn a_file_error_names_its_path() {
        let dir = tempfile::tempdir().unwrap();
        let unreadable = dir.path().join("sample.svg");
        std::fs::create_dir(&unreadable).unwrap();
        let error = stale_of(&only_figure(), dir.path()).unwrap_err();
        assert!(
            matches!(&error, FigureError::Io { path, .. } if *path == unreadable),
            "{error:?}"
        );
        let not_a_dir = dir.path().join("file");
        std::fs::write(&not_a_dir, "").unwrap();
        let error = write(&not_a_dir).unwrap_err();
        assert!(
            matches!(&error, FigureError::Io { path, .. } if *path == not_a_dir),
            "{error:?}"
        );
    }

    #[test]
    fn every_error_displays_its_code() {
        science::assert_error_codes!(FigureError {
            FigureError::Draw(_)
                => FigureError::Draw("no room".into())
                => "figures.draw: no room",
            FigureError::InvalidFont
                => FigureError::InvalidFont
                => "figures.invalid-font",
            FigureError::Io { .. }
                => FigureError::Io { path: PathBuf::from("/x/a.svg"), error: "disk full".into() }
                => r#"figures.io: path="/x/a.svg", disk full"#,
        });
    }
}

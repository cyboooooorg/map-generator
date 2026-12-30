//! Comparison of two reports of the oracle (`the_world_census`, #1478):
//! the lines paired by archetype and label, the shift of each quartile in
//! the unit of the line and in interquartile ranges of the reference.
//!
//! On one platform the engines are deterministic and the seeds the same:
//! every shift is a change of the worlds, none is noise. The tolerance
//! sorts the lines, it hides none but the identical ones.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Definition: the report prints three decimals (`{:.3}`), so a shift of
/// one unit of the last one cannot be told from a rounding. In thousandths.
const ROUNDING: f64 = 1.0;

/// Archetype and label of a line, in the order of the report, with what
/// follows the label.
type Lines = Vec<((String, String), String)>;

/// The lines of a report. An archetype starts at `<name>: refused a/b`;
/// under it, `refused x<n>: <reason>` and `<label> n=<n> <q1>/<q2>/<q3>`.
/// Any other line is kept whole as a label, the legend under `report`: a
/// change of the report's format shows instead of being dropped.
fn lines(report: &str) -> Lines {
    let mut archetype = "report";
    let mut lines = Lines::new();
    for line in report.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let header = if line.starts_with(' ') {
            None
        } else {
            line.split_once(": refused ")
        };
        let (label, value) = if let Some((name, refused)) = header {
            archetype = name;
            ("refused".to_owned(), refused)
        // Before the `n=` lines: a reason may hold ` n=` itself.
        } else if let Some((count, reason)) = line
            .trim()
            .strip_prefix("refused ")
            .and_then(|rest| rest.split_once(": "))
        {
            (format!("refused: {reason}"), count)
        } else if let Some((label, value)) = line.rsplit_once(" n=") {
            (label.trim().to_owned(), value)
        } else {
            (line.trim().to_owned(), "")
        };
        // The report pads `n=`: one space reads better beside an arrow.
        let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
        lines.push(((archetype.to_owned(), label), value));
    }
    lines
}

/// `<n> <q1>/<q2>/<q3>` as the count and the quartiles.
fn quartiles(value: &str) -> Option<(&str, [f64; 3])> {
    let (n, quartiles) = value.split_once(' ')?;
    let q: Vec<f64> = quartiles
        .trim()
        .split('/')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    Some((n, q.try_into().ok()?))
}

/// The lines of `run` that differ from `reference`'s, per archetype, then
/// a summary line. Marks: `!` a structural change (refusals, the count of
/// seeds, a line on one side only), `*` a quartile shifted by more than
/// `tolerance` interquartile ranges of the reference (any shift past the
/// rounding when that range is zero), `~` within the rounding.
pub fn compare(run: &str, reference: &str, tolerance: f64) -> String {
    let (run, reference) = (lines(run), lines(reference));
    let of =
        |lines: &Lines| -> BTreeMap<(String, String), String> { lines.iter().cloned().collect() };
    let (in_run, in_reference) = (of(&run), of(&reference));
    // The reference's order, then the run's own lines, each archetype's
    // lines together.
    let mut archetypes: Vec<&str> = Vec::new();
    let mut keys = Vec::new();
    for (key, _) in reference.iter().chain(&run) {
        if !archetypes.contains(&key.0.as_str()) {
            archetypes.push(&key.0);
        }
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys.sort_by_key(|key| archetypes.iter().position(|a| *a == key.0));

    let mut out = String::new();
    let mut last = "";
    let [mut structural, mut past, mut under, mut rounding] = [0; 4];
    for key in keys {
        let (label, old, new) = (&key.1, in_reference.get(key), in_run.get(key));
        if old == new {
            continue;
        }
        let (mark, text) = match (old, new) {
            (Some(old), None) => ('!', format!("only in the reference: {old}")),
            (None, Some(new)) => ('!', format!("only in this run: {new}")),
            (Some(old), Some(new)) => match (quartiles(old), quartiles(new)) {
                (Some((n_old, old)), Some((n_new, new))) => {
                    let shift: [f64; 3] = std::array::from_fn(|i| new[i] - old[i]);
                    let range = old[2] - old[0];
                    let thousandths = |x: f64| (x * 1000.0).round().abs();
                    let join = |x: [f64; 3], digits| x.map(|x| format!("{x:+.digits$}")).join("/");
                    let show = |x: [f64; 3]| x.map(|x| format!("{x:.3}")).join("/");
                    let mut text = format!("{} -> {}  {}", show(old), show(new), join(shift, 3));
                    let flat = thousandths(range) == 0.0;
                    if !flat {
                        write!(text, "  ({} IQR)", join(shift.map(|s| s / range), 1)).unwrap();
                    }
                    let mark = if n_old != n_new {
                        text = format!("n={n_old} -> n={n_new}  {text}");
                        '!'
                    } else if old.iter().chain(&new).any(|x| !x.is_finite()) {
                        // A NaN compares false with every tolerance.
                        '!'
                    } else if shift.iter().all(|s| thousandths(*s) <= ROUNDING) {
                        '~'
                    } else if flat || shift.iter().any(|s| (s / range).abs() > tolerance) {
                        '*'
                    } else {
                        ' '
                    };
                    (mark, text)
                }
                // A side with no quartiles (`n=0 -`), a count of refusals.
                _ if quartiles(old).or(quartiles(new)).is_some() => {
                    ('!', format!("n={old} -> n={new}"))
                }
                _ => ('!', format!("{old} -> {new}")),
            },
            (None, None) => continue,
        };
        match mark {
            '!' => structural += 1,
            '*' => past += 1,
            '~' => rounding += 1,
            _ => under += 1,
        }
        if last != key.0 {
            last = &key.0;
            writeln!(out, "{last}").unwrap();
        }
        writeln!(out, "{mark} {label:<44} {text}").unwrap();
    }
    if out.is_empty() {
        return "world census: as the reference\n".to_owned();
    }
    writeln!(
        out,
        "world census (reference -> this run): {past} lines past {tolerance} IQR (*), {under} under, {rounding} within rounding (~), {structural} structural (!)"
    )
    .unwrap();
    out
}

#[cfg(test)]
mod tests {
    use super::compare;

    const REFERENCE: &str = "n: seeds with the value; then its quartiles over them

earth-like: refused 0/16
  land share, above the waterline              n=16 0.279/0.281/0.284
  T mean K                                     n=16 286.594/286.705/286.800
  biome ocean                                  n=16 0.494/0.509/0.513
  biome taiga                                  n=16 0.000/0.000/0.000

lava-world: refused 0/16
  relief shape                                 n=16 0.696/0.735/0.754
  land height p50 m                            n=16 582.190/873.662/985.889
  land height p99 m                            n=16 2944.415/3101.850/3155.870
  T mean K                                     n=0  -
";

    #[test]
    fn the_same_report_is_as_the_reference() {
        assert_eq!(
            compare(REFERENCE, REFERENCE, 1.0),
            "world census: as the reference\n"
        );
        // The committed report parses: every line of it is paired.
        let committed = include_str!("../../../crates/regression/data/world-census.txt");
        assert_eq!(
            compare(committed, committed, 1.0),
            "world census: as the reference\n"
        );
        // Its first quartiles, whatever a retake wrote.
        let quartiles = committed
            .lines()
            .find(|line| line.starts_with("  ") && !line.starts_with("  refused "))
            .and_then(|line| line.split_whitespace().last())
            .unwrap();
        let moved = committed.replacen(quartiles, "9.000/9.000/9.000", 1);
        assert!(compare(&moved, committed, 1.0).contains("1 lines past 1 IQR"));
    }

    #[test]
    fn a_nan_and_an_unknown_line_are_structural() {
        let run = REFERENCE
            .replace("0.494/0.509/0.513", "0.494/0.509/NaN")
            .replace("n: seeds with", "n: the seeds with")
            + "a new line\n";
        let out = compare(&run, REFERENCE, 1.0);
        assert!(out.contains("! biome ocean   "), "{out}");
        assert!(out.contains("report\n! n: seeds with"), "{out}");
        assert!(out.contains("! a new line   "), "{out}");
        assert!(
            out.ends_with("0 within rounding (~), 4 structural (!)\n"),
            "{out}"
        );
    }

    /// The lava worlds of #1487 against the reference before it.
    #[test]
    fn shifts_are_given_in_the_lines_unit_and_in_reference_ranges() {
        let run = REFERENCE
            .replace("0.696/0.735/0.754", "0.459/0.494/0.544")
            .replace("582.190/873.662/985.889", "-15.877/-12.222/-7.588")
            .replace("2944.415/3101.850/3155.870", "809.729/993.426/1127.142");
        let out = compare(&run, REFERENCE, 1.0);
        let expected = [
            "lava-world",
            "* relief shape                                 0.696/0.735/0.754 -> 0.459/0.494/0.544  -0.237/-0.241/-0.210  (-4.1/-4.2/-3.6 IQR)",
            "* land height p50 m                            582.190/873.662/985.889 -> -15.877/-12.222/-7.588  -598.067/-885.884/-993.477  (-1.5/-2.2/-2.5 IQR)",
            "* land height p99 m                            2944.415/3101.850/3155.870 -> 809.729/993.426/1127.142  -2134.686/-2108.424/-2028.728  (-10.1/-10.0/-9.6 IQR)",
            "world census (reference -> this run): 3 lines past 1 IQR (*), 0 under, 0 within rounding (~), 0 structural (!)",
            "",
        ];
        assert_eq!(out, expected.join("\n"));
    }

    #[test]
    fn the_tolerance_and_the_rounding_sort_the_lines() {
        let run = REFERENCE
            // One unit of the last decimal: a rounding.
            .replace("0.279/0.281/0.284", "0.279/0.282/0.283")
            // The range is 0.206 K: 0.1 K is under one range.
            .replace("286.594/286.705/286.800", "286.694/286.805/286.900")
            // The range is 0.019: 0.020 is past one range.
            .replace("0.494/0.509/0.513", "0.494/0.509/0.533")
            // A zero range: any shift past the rounding is marked.
            .replace("0.000/0.000/0.000", "0.000/0.000/0.002");
        let out = compare(&run, REFERENCE, 1.0);
        let marks: Vec<&str> = out.lines().map(|l| &l[..l.len().min(14)]).collect();
        assert_eq!(
            marks,
            [
                "earth-like",
                "~ land share, ",
                "  T mean K    ",
                "* biome ocean ",
                "* biome taiga ",
                "world census (",
            ]
        );
        assert!(out.contains("+0.000/+0.000/+0.002\n"), "no range: {out}");
        assert!(out.ends_with(
            "2 lines past 1 IQR (*), 1 under, 1 within rounding (~), 0 structural (!)\n"
        ));
        // 0.4 range of tolerance marks the 0.1 K shift (0.49 range) too.
        assert!(compare(&run, REFERENCE, 0.4).contains("\n* T mean K"));
    }

    #[test]
    fn refusals_counts_and_one_sided_lines_are_structural() {
        let run = REFERENCE
            .replace(
                "earth-like: refused 0/16",
                "earth-like: refused 2/16\n  refused x2: system.draw.no-orbit n=3",
            )
            .replace("n=16 0.494/0.509/0.513", "n=14 0.494/0.509/0.513")
            .replace("n=0  -", "n=16 900.000/950.000/990.000")
            .replace("  biome taiga  ", "  biome tundra ")
            + "\ntitan-like: refused 16/16\n";
        let out = compare(&run, REFERENCE, 1.0);
        for line in [
            "! refused                                      0/16 -> 2/16\n",
            "! refused: system.draw.no-orbit n=3            only in this run: x2\n",
            "! biome ocean                                  n=16 -> n=14  0.494/",
            "! biome taiga                                  only in the reference: 16 0.000/0.000/0.000\n",
            "! biome tundra                                 only in this run: 16 0.000/0.000/0.000\n",
            "! T mean K                                     n=0 - -> n=16 900.000/950.000/990.000\n",
            "titan-like\n! refused                                      only in this run: 16/16\n",
        ] {
            assert!(out.contains(line), "{line:?} not in:\n{out}");
        }
        assert!(out.ends_with(
            "0 lines past 1 IQR (*), 0 under, 0 within rounding (~), 7 structural (!)\n"
        ));
    }
}

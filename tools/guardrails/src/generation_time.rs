//! Generation-time gate (issue #866): the oracle's measured CPU times
//! against a committed reference, per (archetype, seed, step).

use std::collections::BTreeMap;

/// Archetype, seed and step (`system` or `world`) of a case.
pub type Case = (String, u32, String);

/// A measure file: the machine and the (cpu_s, wall_s) of each case.
#[derive(Debug, PartialEq)]
pub struct Measure {
    pub machine: String,
    pub rows: BTreeMap<Case, (f64, f64)>,
}

/// What `check` found.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// The machines differ: nothing compared.
    Skipped { measured: String, reference: String },
    Compared {
        /// Cases past the margin: case, measured and reference CPU seconds.
        slower: Vec<(Case, f64, f64)>,
        /// Cases present on one side only.
        missing: Vec<Case>,
    },
}

/// Parses `# machine: <name>; commit: <sha>`, the header
/// `archetype,seed,step,cpu_s,wall_s`, then one row per case.
pub fn parse(text: &str) -> Result<Measure, String> {
    let mut lines = text.lines();
    let first = lines.next().unwrap_or_default();
    let machine = first
        .strip_prefix("# machine: ")
        .and_then(|rest| rest.split_once("; commit:"))
        .map(|(machine, _)| machine.to_owned())
        .ok_or_else(|| format!("bad first line: {first:?}"))?;
    if lines.next() != Some("archetype,seed,step,cpu_s,wall_s") {
        return Err("bad header line".to_owned());
    }
    let mut rows = BTreeMap::new();
    for line in lines {
        let bad = || format!("malformed row: {line:?}");
        let fields: Vec<&str> = line.split(',').collect();
        let [archetype, seed, step, cpu, wall] = fields[..] else {
            return Err(bad());
        };
        let case = (
            archetype.to_owned(),
            seed.parse().map_err(|_| bad())?,
            step.to_owned(),
        );
        let times = (
            cpu.parse().map_err(|_| bad())?,
            wall.parse().map_err(|_| bad())?,
        );
        rows.insert(case, times);
    }
    Ok(Measure { machine, rows })
}

/// Compares `measured` to `reference`: a case fails past
/// `reference_cpu * (1 + margin)`.
pub fn check(measured: &Measure, reference: &Measure, margin: f64) -> Outcome {
    if measured.machine != reference.machine {
        return Outcome::Skipped {
            measured: measured.machine.clone(),
            reference: reference.machine.clone(),
        };
    }
    let mut slower = Vec::new();
    let mut missing = Vec::new();
    for (case, &(cpu, _)) in &measured.rows {
        match reference.rows.get(case) {
            Some(&(reference_cpu, _)) if cpu > reference_cpu * (1.0 + margin) => {
                slower.push((case.clone(), cpu, reference_cpu));
            }
            Some(_) => {}
            None => missing.push(case.clone()),
        }
    }
    missing.extend(
        reference
            .rows
            .keys()
            .filter(|c| !measured.rows.contains_key(*c))
            .cloned(),
    );
    Outcome::Compared { slower, missing }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(machine: &str, rows: &str) -> String {
        format!("# machine: {machine}; commit: abc1234\narchetype,seed,step,cpu_s,wall_s\n{rows}")
    }

    fn measure(machine: &str, rows: &str) -> Measure {
        parse(&file(machine, rows)).unwrap()
    }

    fn case(step: &str) -> Case {
        ("earth-like".to_owned(), 1, step.to_owned())
    }

    #[test]
    fn parses_machine_and_rows() {
        let m = measure(
            "Apple M1 Pro",
            "earth-like,1,system,1.5,1.6\nearth-like,1,world,3,3.1\n",
        );
        assert_eq!(m.machine, "Apple M1 Pro");
        assert_eq!(m.rows[&case("system")], (1.5, 1.6));
        assert_eq!(m.rows.len(), 2);
    }

    #[test]
    fn within_the_margin_passes() {
        let reference = measure("m", "earth-like,1,system,10,10\n");
        let measured = measure("m", "earth-like,1,system,10.5,11\n");
        assert_eq!(
            check(&measured, &reference, 0.1),
            Outcome::Compared {
                slower: vec![],
                missing: vec![]
            }
        );
    }

    #[test]
    fn past_the_margin_is_listed() {
        let reference = measure("m", "earth-like,1,system,10,10\n");
        let measured = measure("m", "earth-like,1,system,12,12\n");
        assert_eq!(
            check(&measured, &reference, 0.1),
            Outcome::Compared {
                slower: vec![(case("system"), 12.0, 10.0)],
                missing: vec![]
            }
        );
    }

    #[test]
    fn a_case_on_one_side_only_is_missing_not_slower() {
        let reference = measure("m", "earth-like,1,system,10,10\n");
        let measured = measure("m", "earth-like,1,world,99,99\n");
        assert_eq!(
            check(&measured, &reference, 0.1),
            Outcome::Compared {
                slower: vec![],
                missing: vec![case("world"), case("system")]
            }
        );
    }

    #[test]
    fn another_machine_skips() {
        let reference = measure("a", "earth-like,1,system,10,10\n");
        let measured = measure("b", "earth-like,1,system,99,99\n");
        assert!(matches!(
            check(&measured, &reference, 0.1),
            Outcome::Skipped { .. }
        ));
    }

    #[test]
    fn a_malformed_file_is_an_error() {
        assert!(parse(&file("m", "earth-like,1,system,fast,1\n")).is_err());
        assert!(parse(&file("m", "earth-like,1,system,1\n")).is_err());
        assert!(parse("archetype,seed,step,cpu_s,wall_s\n").is_err());
    }
}

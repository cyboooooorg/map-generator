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
    /// The machines differ: nothing compared, the gate only warns.
    Skipped { measured: String, reference: String },
    Compared {
        /// Every archetype: name, measured and reference CPU seconds summed
        /// over the cases on both sides.
        archetypes: Vec<(String, f64, f64)>,
        /// The archetypes past the margin (a subset of `archetypes`).
        slower: Vec<(String, f64, f64)>,
        /// Every case on both sides: case, measured and reference CPU seconds.
        cases: Vec<(Case, f64, f64)>,
        /// Cases present on one side only: in neither sum, the gate warns.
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

/// Compares `measured` to `reference` per archetype: the CPU times of the
/// cases on both sides are summed, and an archetype fails past
/// `reference_sum * (1 + margin)`. A single case is too noisy under load.
pub fn check(measured: &Measure, reference: &Measure, margin: f64) -> Outcome {
    if measured.machine != reference.machine {
        return Outcome::Skipped {
            measured: measured.machine.clone(),
            reference: reference.machine.clone(),
        };
    }
    let mut cases = Vec::new();
    let mut missing = Vec::new();
    let mut sums: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for (case, &(cpu, _)) in &measured.rows {
        match reference.rows.get(case) {
            Some(&(reference_cpu, _)) => {
                cases.push((case.clone(), cpu, reference_cpu));
                let sum = sums.entry(case.0.clone()).or_default();
                sum.0 += cpu;
                sum.1 += reference_cpu;
            }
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
    let archetypes: Vec<_> = sums.into_iter().map(|(a, (m, r))| (a, m, r)).collect();
    let slower = archetypes
        .iter()
        .filter(|(_, m, r)| *m > r * (1.0 + margin))
        .cloned()
        .collect();
    Outcome::Compared {
        archetypes,
        slower,
        cases,
        missing,
    }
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

    fn compared(measured: &str, reference: &str) -> (Vec<(String, f64, f64)>, Vec<Case>) {
        match check(&measure("m", measured), &measure("m", reference), 0.1) {
            Outcome::Compared {
                slower, missing, ..
            } => (slower, missing),
            other => panic!("not compared: {other:?}"),
        }
    }

    #[test]
    fn a_case_past_the_margin_passes_when_the_archetype_sum_is_within() {
        // +40 % on one case, 0 % on the sum.
        let (slower, _) = compared(
            "earth-like,1,system,14,14\nearth-like,1,world,26,26\n",
            "earth-like,1,system,10,10\nearth-like,1,world,30,30\n",
        );
        assert!(slower.is_empty());
    }

    #[test]
    fn an_archetype_sum_past_the_margin_fails() {
        let (slower, _) = compared(
            "earth-like,1,system,12,12\nearth-like,1,world,33,33\nlava-world,1,world,5,5\n",
            "earth-like,1,system,10,10\nearth-like,1,world,30,30\nlava-world,1,world,5,5\n",
        );
        assert_eq!(slower, vec![("earth-like".to_owned(), 45.0, 40.0)]);
        // Exactly at the margin passes: 50 s against 40 s at 0.25.
        let at = check(
            &measure("m", "earth-like,1,world,50,50\n"),
            &measure("m", "earth-like,1,world,40,40\n"),
            0.25,
        );
        assert!(matches!(at, Outcome::Compared { slower, .. } if slower.is_empty()));
    }

    #[test]
    fn a_case_on_one_side_only_is_missing_and_in_neither_sum() {
        let reference = measure("m", "earth-like,1,system,10,10\n");
        let measured = measure("m", "earth-like,1,world,99,99\n");
        assert_eq!(
            check(&measured, &reference, 0.1),
            Outcome::Compared {
                archetypes: vec![],
                slower: vec![],
                cases: vec![],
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

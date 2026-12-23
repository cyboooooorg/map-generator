//! A local log of the test runs (#1461): one line per run of a tier, kept
//! beside the repository so that every worktree writes to the same file.

use quick_xml::Reader;
use quick_xml::events::Event;

/// The log's header; a line of [`line`] has these fields.
pub const HEADER: &str = "timestamp,tier,checkout,commit,wall_s,budget_s,tests,failed,load,slow";

/// What one JUnit report says of its run.
#[derive(Debug, PartialEq)]
pub struct Run {
    pub timestamp: String,
    pub wall_s: f64,
    pub tests: u64,
    pub failed: u64,
    /// The tests past the slow mark, `(suite::name, seconds)`, slowest first.
    pub slow: Vec<(String, f64)>,
}

/// Reads a run from nextest's JUnit report; a test is slow past `slow_over` seconds.
pub fn run(junit_xml: &str, slow_over: f64) -> Result<Run, String> {
    let mut reader = Reader::from_str(junit_xml);
    let mut found: Option<Run> = None;
    loop {
        let element = match reader.read_event() {
            Ok(Event::Start(element) | Event::Empty(element)) => element,
            Ok(Event::Eof) => break,
            Err(error) => return Err(format!("JUnit report does not parse: {error}")),
            Ok(_) => continue,
        };
        let attribute = |key: &str| {
            element
                .attributes()
                .flatten()
                .find(|a| a.key.as_ref() == key)
                .map(|a| a.value.to_string())
        };
        let number = |key: &str| attribute(key).and_then(|text| text.parse::<f64>().ok());
        match (element.name().as_ref(), found.as_mut()) {
            ("testsuites", None) => {
                let count = |key: &str| attribute(key).and_then(|t| t.parse::<u64>().ok());
                found = Some(Run {
                    timestamp: attribute("timestamp").unwrap_or_default(),
                    wall_s: number("time").ok_or("testsuites has no time")?,
                    tests: count("tests").ok_or("testsuites has no tests count")?,
                    failed: count("failures").unwrap_or(0) + count("errors").unwrap_or(0),
                    slow: Vec::new(),
                });
            }
            ("testcase", Some(run)) => {
                if let Some(seconds) = number("time").filter(|s| *s > slow_over) {
                    let name = format!(
                        "{}::{}",
                        attribute("classname").unwrap_or_default(),
                        attribute("name").unwrap_or_default()
                    );
                    run.slow.push((name, seconds));
                }
            }
            _ => {}
        }
    }
    let mut run = found.ok_or("no testsuites element")?;
    run.slow
        .sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    Ok(run)
}

/// The log line of a run. The separators are taken out of the free fields.
pub fn line(
    run: &Run,
    tier: &str,
    checkout: &str,
    commit: &str,
    budget: &str,
    load: &str,
) -> String {
    let clean = |text: &str| text.replace([',', ';', '\n'], "_");
    let slow: Vec<String> = run
        .slow
        .iter()
        .map(|(name, seconds)| format!("{}={seconds:.1}", clean(name)))
        .collect();
    format!(
        "{},{},{},{},{:.1},{},{},{},{},{}",
        clean(&run.timestamp),
        clean(tier),
        clean(checkout),
        clean(commit),
        run.wall_s,
        clean(budget),
        run.tests,
        run.failed,
        clean(load),
        slow.join(";")
    )
}

/// The log as a report: per tier, its last `last` runs, then the tests
/// that passed the slow mark, most often first.
pub fn report(log: &str, last: usize) -> String {
    let rows: Vec<Vec<&str>> = log
        .lines()
        .filter(|l| !l.is_empty() && *l != HEADER)
        .map(|l| l.splitn(10, ',').collect::<Vec<_>>())
        .filter(|fields: &Vec<&str>| fields.len() == 10)
        .collect();
    let mut tiers: Vec<&str> = rows.iter().map(|r| r[1]).collect();
    tiers.sort_unstable();
    tiers.dedup();
    let mut out = String::new();
    for tier in tiers {
        let runs: Vec<&Vec<&str>> = rows.iter().filter(|r| r[1] == tier).collect();
        out += &format!(
            "{tier}: {} runs, the last {}\n",
            runs.len(),
            last.min(runs.len())
        );
        for r in &runs[runs.len().saturating_sub(last)..] {
            let slow = r[9].split(';').filter(|s| !s.is_empty()).count();
            let when = r[0].get(..16).unwrap_or(r[0]).replace('T', " ");
            let budget = if r[5].is_empty() {
                String::new()
            } else {
                format!(" of {}", r[5])
            };
            let checkout = r[2].rsplit('/').next().unwrap_or(r[2]);
            out += &format!(
                "  {when}  {:>7} s{budget}  {} tests, {} failed, {slow} slow  load {}  {} {checkout}\n",
                r[4], r[6], r[7], r[8], r[3]
            );
        }
        // name -> (runs where it was slow, its longest time)
        let mut slow = std::collections::BTreeMap::<&str, (usize, f64)>::new();
        for (name, seconds) in runs
            .iter()
            .flat_map(|r| r[9].split(';'))
            .filter_map(|entry| entry.rsplit_once('='))
        {
            let entry = slow.entry(name).or_insert((0, 0.0));
            entry.0 += 1;
            entry.1 = entry.1.max(seconds.parse().unwrap_or(0.0));
        }
        let mut slow: Vec<_> = slow.into_iter().collect();
        slow.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(b.1.1.total_cmp(&a.1.1)));
        for (name, (count, longest)) in slow.iter().take(last) {
            out += &format!("  slow in {count} runs, up to {longest:.1} s: {name}\n");
        }
    }
    if out.is_empty() {
        out += "no run recorded\n";
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPORT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuites name="nextest-run" tests="3" failures="1" errors="0" timestamp="2026-12-23T18:12:22.000+01:00" time="46.2">
  <testsuite name="system" tests="3" failures="1">
    <testcase name="a::quick" classname="system" time="0.2"/>
    <testcase name="a::slow" classname="system" time="6.5"/>
    <testcase name="a::cut" classname="system" time="10.0"><failure type="test timeout"/></testcase>
  </testsuite>
</testsuites>"#;

    #[test]
    fn a_run_is_read_logged_and_reported() {
        let run = run(REPORT, 5.0).unwrap();
        assert_eq!((run.wall_s, run.tests, run.failed), (46.2, 3, 1));
        let names: Vec<&str> = run.slow.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            ["system::a::cut", "system::a::slow"],
            "slowest first"
        );
        let line = line(&run, "tier1", "/tmp/wt,x", "abc1234", "120", "42.0");
        assert_eq!(
            line,
            "2026-12-23T18:12:22.000+01:00,tier1,/tmp/wt_x,abc1234,46.2,120,3,1,42.0,system::a::cut=10.0;system::a::slow=6.5"
        );
        assert_eq!(line.split(',').count(), HEADER.split(',').count());
        let report = report(&format!("{HEADER}\n{line}\n{line}\n"), 1);
        assert!(report.contains("tier1: 2 runs, the last 1\n"), "{report}");
        assert!(report.contains("2026-12-23 18:12     46.2 s of 120  3 tests, 1 failed, 2 slow  load 42.0  abc1234 wt_x"), "{report}");
        assert!(
            report.contains("slow in 2 runs, up to 10.0 s: system::a::cut"),
            "{report}"
        );
        assert!(
            !report.contains("a::slow"),
            "only the first of the ranking with last = 1"
        );
    }

    #[test]
    fn an_empty_log_and_a_broken_report_say_so() {
        assert_eq!(report("", 10), "no run recorded\n");
        assert!(run("<x/>", 5.0).is_err());
    }
}

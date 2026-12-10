//! The text of a cause tree: one line per node, indented by depth.
//!
//! `map-generator system --explain` prints it. It walks the typed
//! [`CauseGraph`], so the text follows the contract's types, not their
//! JSON encoding.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use timeline::{CauseGraph, NodeValue, Origin, Provenance};

/// The tree of the node at index `root`, one line per node: its code, its
/// value, then its provenance for a leaf (`input`, `observed`, `drawn`,
/// `imposed`) or the nodes it comes from, indented one level deeper. A
/// node already printed in the tree appears as `code (see above)`.
///
/// A number prints plainly from a thousandth up to a million and in
/// scientific notation with 5 significant digits (`1.1447e30`) beyond;
/// only the text is rounded. Returns `None` when `root`, or a node it
/// comes from, is not in the graph.
#[must_use]
pub fn render_tree(graph: &CauseGraph, root: usize) -> Option<String> {
    let mut out = String::new();
    render_node(graph, root, 0, &mut BTreeSet::new(), &mut out)?;
    out.pop();
    Some(out)
}

fn render_node(
    graph: &CauseGraph,
    id: usize,
    depth: usize,
    seen: &mut BTreeSet<usize>,
    out: &mut String,
) -> Option<()> {
    let node = graph.nodes.get(id)?;
    let code = node.code.as_str();
    let indent = "  ".repeat(depth);
    if !seen.insert(id) {
        let _ = writeln!(out, "{indent}{code} (see above)");
        return Some(());
    }
    let value = render_value(&node.value)?;
    match &node.origin {
        Origin::Leaf(provenance) => {
            let provenance = match provenance {
                Provenance::Input => "input",
                Provenance::Observed => "observed",
                Provenance::Drawn => "drawn",
                Provenance::Imposed => "imposed",
                _ => return None,
            };
            let _ = writeln!(out, "{indent}{code} = {value} [{provenance}]");
        }
        Origin::Derived { from } => {
            let _ = writeln!(out, "{indent}{code} = {value}");
            for source in from {
                render_node(graph, source.get() as usize, depth + 1, seen, out)?;
            }
        }
        _ => return None,
    }
    Some(())
}

/// A number for reading: plain up to a million and down to a thousandth,
/// scientific with 5 significant digits beyond, so that a stellar mass in
/// kilograms does not print thirty digits.
fn render_number(n: f64) -> String {
    let magnitude = n.abs();
    if magnitude >= 1e6 || (magnitude > 0.0 && magnitude < 1e-3) {
        format!("{n:.4e}")
    } else {
        format!("{n}")
    }
}

/// A node's value: a number with its unit (none for `1`), a code, a flag.
fn render_value(value: &NodeValue) -> Option<String> {
    Some(match value {
        NodeValue::Number { value, unit } => match unit.as_ref() {
            "1" | "" => render_number(*value),
            unit => format!("{} {unit}", render_number(*value)),
        },
        NodeValue::Code(code) => code.as_str().to_owned(),
        NodeValue::Flag(flag) => flag.to_string(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn leaf(code: &str, value: Value, provenance: &str) -> Value {
        json!({ "code": code, "value": value, "origin": { "Leaf": provenance } })
    }

    fn number(value: f64, unit: &str) -> Value {
        json!({ "Number": { "value": value, "unit": unit } })
    }

    fn derived(code: &str, value: Value, from: &[usize]) -> Value {
        json!({ "code": code, "value": value, "origin": { "Derived": { "from": from } } })
    }

    fn graph(nodes: Vec<Value>) -> CauseGraph {
        serde_json::from_value(json!({ "nodes": nodes })).unwrap()
    }

    /// The text `--explain` printed before the tree was walked typed,
    /// captured from the JSON walk on this graph.
    #[test]
    fn a_tree_prints_as_it_did_from_the_json_walk() {
        let graph = graph(vec![
            leaf("g.mass", number(1.144_684_557_374_294_4e30, "kg"), "Input"),
            leaf("g.small", number(0.0009, "au"), "Observed"),
            leaf("g.zero", number(0.0, "1"), "Imposed"),
            leaf("g.neg", number(-2.5e7, "K"), "Drawn"),
            leaf("g.plain", number(5.350_512_601_505_564, "d"), "Drawn"),
            leaf("g.edge", number(999_999.0, ""), "Input"),
            derived("g.class", json!({ "Code": "plasma" }), &[0, 1, 2]),
            derived("g.flag", json!({ "Flag": false }), &[6, 3, 0, 4, 5]),
        ]);
        assert_eq!(
            render_tree(&graph, 7).unwrap(),
            "g.flag = false\n  g.class = plasma\n    g.mass = 1.1447e30 kg [input]\n    \
             g.small = 9.0000e-4 au [observed]\n    g.zero = 0 [imposed]\n  \
             g.neg = -2.5000e7 K [drawn]\n  g.mass (see above)\n  \
             g.plain = 5.350512601505564 d [drawn]\n  g.edge = 999999 [input]"
        );
    }

    #[test]
    fn numbers_read_plainly_or_in_scientific_notation() {
        let cases = [
            (232_006_601.403_750_3, "2.3201e8"),
            (999_999.0, "999999"),
            (1e6, "1.0000e6"),
            (0.001, "0.001"),
            (0.0009, "9.0000e-4"),
            (0.0, "0"),
            (-2.5e7, "-2.5000e7"),
        ];
        for (n, text) in cases {
            assert_eq!(render_number(n), text, "{n}");
        }
    }

    #[test]
    fn a_node_outside_the_graph_renders_nothing() {
        let graph = graph(vec![derived("a.b", json!({ "Flag": true }), &[3])]);
        assert_eq!(render_tree(&graph, 0), None);
        assert_eq!(render_tree(&graph, 5), None);
    }
}

//! `--explain`: the cause tree of one drawn value, as text (the pointer
//! lookup; `render_tree` prints each graph).
//!
//! It works on the report serialised to JSON: a traced value is an object
//! with exactly `value` and `node`, and its graph is the `causes` of its
//! nearest ancestor that has a `causes` key (a keyframe's own graph, or
//! the report's for the drawn masses of `planets` and for
//! `failed_tries`). Each graph is read as a typed `CauseGraph` and
//! printed by `render_tree`.

use std::collections::BTreeSet;
use std::fmt;

use serde_json::Value;
use timeline::{CauseGraph, Origin};

use crate::render_tree;

/// Why a value could not be explained. `Display` starts with the code.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExplainError {
    /// Nothing at the pointer, or no node with the code.
    NotFound { path: String },
    /// The pointer leads to a value that has no cause tree.
    NotTraced { path: String },
    /// Several traced values share the code: pick one by pointer.
    Ambiguous {
        code: String,
        /// How many distinct cause trees hold the code.
        trees: usize,
        pointers: Vec<String>,
        /// The pointers lead to values that depend on the code: no field
        /// holds it itself.
        indirect: bool,
    },
}

impl fmt::Display for ExplainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { path } => write!(f, "adapters.explain.not-found: path={path:?}"),
            Self::NotTraced { path } => write!(f, "adapters.explain.not-traced: path={path:?}"),
            Self::Ambiguous {
                code,
                trees,
                pointers,
                indirect,
            } => write!(
                f,
                "adapters.explain.ambiguous: code={code:?}, trees={trees}, indirect={indirect}, \
                 pointers={pointers:?}"
            ),
        }
    }
}

impl std::error::Error for ExplainError {}

/// Explains `path` in `report`: a JSON pointer (starts with `/`) to a
/// traced value, or a cause code.
pub fn explain(report: &Value, path: &str) -> Result<String, ExplainError> {
    if path.starts_with('/') {
        explain_pointer(report, path)
    } else {
        explain_code(report, path)
    }
}

fn not_found(path: &str) -> ExplainError {
    ExplainError::NotFound {
        path: path.to_owned(),
    }
}

/// The node id of a traced value: an object with exactly `value` and `node`.
fn traced_node(value: &Value) -> Option<usize> {
    let object = value.as_object()?;
    if object.len() != 2 || !object.contains_key("value") {
        return None;
    }
    usize::try_from(object.get("node")?.as_u64()?).ok()
}

/// The graph a value holds under `causes`: `None` without the key, an
/// error when the key is there but is not a graph.
fn try_graph_of(holder: &Value) -> Result<Option<CauseGraph>, serde_json::Error> {
    holder
        .get("causes")
        .map(|causes| serde_json::from_value(causes.clone()))
        .transpose()
}

/// [`try_graph_of`] where an unreadable graph counts as none.
fn graph_of(holder: &Value) -> Option<CauseGraph> {
    try_graph_of(holder).ok().flatten()
}

fn explain_pointer(report: &Value, path: &str) -> Result<String, ExplainError> {
    let target = report.pointer(path).ok_or_else(|| not_found(path))?;
    let node = traced_node(target).ok_or_else(|| ExplainError::NotTraced {
        path: path.to_owned(),
    })?;
    // The nearest ancestor with a graph: try the longest prefix first.
    let mut end = path.len();
    loop {
        end = path[..end].rfind('/').unwrap_or(0);
        let holder = if end == 0 {
            Some(report)
        } else {
            report.pointer(&path[..end])
        };
        // A `causes` that is not a graph must not give way to another one.
        let graph = holder
            .map(try_graph_of)
            .transpose()
            .map_err(|_| not_found(path))?
            .flatten();
        if let Some(graph) = graph {
            return render_tree(&graph, node).ok_or_else(|| not_found(path));
        }
        if end == 0 {
            return Err(not_found(path));
        }
    }
}

/// Every graph a lookup by code searches: the report's own and the
/// present keyframe's of every timeline. The other keyframes (the star's
/// marked dates) repeat the codes, so a code would match one per date; a
/// pointer still reaches any keyframe.
fn graphs(report: &Value) -> Vec<CauseGraph> {
    let keyframes = report
        .get("timelines")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|timeline| {
            let present = timeline.get("present");
            timeline
                .get("keyframes")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(move |keyframe| keyframe.get("date") == present)
        });
    graph_of(report)
        .into_iter()
        .chain(keyframes.filter_map(graph_of))
        .collect()
}

fn explain_code(report: &Value, code: &str) -> Result<String, ExplainError> {
    let mut trees: Vec<String> = Vec::new();
    for graph in graphs(report) {
        for (id, node) in graph.nodes.iter().enumerate() {
            if node.code.as_str() == code
                && let Some(tree) = render_tree(&graph, id)
                && !trees.contains(&tree)
            {
                trees.push(tree);
            }
        }
    }
    match trees.len() {
        0 => Err(not_found(code)),
        1 => Ok(trees.remove(0)),
        _ => {
            let trees = trees.len();
            let mut pointers = Vec::new();
            collect_pointers(report, code, false, None, "", &mut pointers);
            let indirect = pointers.is_empty();
            if indirect {
                collect_pointers(report, code, true, None, "", &mut pointers);
            }
            Err(ExplainError::Ambiguous {
                code: code.to_owned(),
                trees,
                pointers,
                indirect,
            })
        }
    }
}

/// Whether the tree of node `id` holds a node with `code`.
fn tree_has(graph: &CauseGraph, id: usize, code: &str, seen: &mut BTreeSet<usize>) -> bool {
    if !seen.insert(id) {
        return false;
    }
    let Some(node) = graph.nodes.get(id) else {
        return false;
    };
    if node.code.as_str() == code {
        return true;
    }
    match &node.origin {
        Origin::Derived { from } => from
            .iter()
            .any(|source| tree_has(graph, source.get() as usize, code, seen)),
        _ => false,
    }
}

/// Walks the JSON depth-first and lists the traced values whose own node
/// has `code` or, with `depending`, whose tree holds a node with it.
fn collect_pointers(
    value: &Value,
    code: &str,
    depending: bool,
    graph: Option<&CauseGraph>,
    pointer: &str,
    out: &mut Vec<String>,
) {
    if let (Some(graph), Some(id)) = (graph, traced_node(value)) {
        let found = if depending {
            tree_has(graph, id, code, &mut BTreeSet::new())
        } else {
            graph
                .nodes
                .get(id)
                .is_some_and(|node| node.code.as_str() == code)
        };
        if found {
            out.push(pointer.to_owned());
        }
        return;
    }
    let own = graph_of(value);
    let graph = own.as_ref().or(graph);
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                if key == "causes" {
                    continue;
                }
                let key = key.replace('~', "~0").replace('/', "~1");
                collect_pointers(
                    child,
                    code,
                    depending,
                    graph,
                    &format!("{pointer}/{key}"),
                    out,
                );
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                collect_pointers(
                    child,
                    code,
                    depending,
                    graph,
                    &format!("{pointer}/{index}"),
                    out,
                );
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_shared_source_prints_once() {
        let report = json!({
            "causes": { "nodes": [
                { "code": "a.root", "value": { "Number": { "value": 1.0, "unit": "au" } },
                  "origin": { "Leaf": "Drawn" } },
                { "code": "a.mid", "value": { "Flag": true },
                  "origin": { "Derived": { "from": [0] } } },
                { "code": "a.top", "value": { "Code": "plasma" },
                  "origin": { "Derived": { "from": [0, 1] } } },
            ] },
            "x": { "value": 3, "node": 2 },
        });
        let text = explain(&report, "/x").unwrap();
        assert_eq!(
            text,
            "a.top = plasma\n  a.root = 1 au [drawn]\n  a.mid = true\n    a.root (see above)"
        );
    }

    #[test]
    fn an_unreadable_graph_is_not_found() {
        let report = json!({
            "causes": { "nodes": [
                { "code": "a.root", "value": { "Flag": true }, "origin": { "Leaf": "Drawn" } },
            ] },
            "k": { "causes": { "nodes": "broken" }, "x": { "value": 1, "node": 0 } },
        });
        let error = explain(&report, "/k/x").unwrap_err();
        assert_eq!(
            error,
            ExplainError::NotFound {
                path: "/k/x".into()
            }
        );
    }
}

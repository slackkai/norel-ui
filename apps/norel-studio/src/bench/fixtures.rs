//! Deterministic inputs shared by both GPUI backends.
use norel_ui::{CanvasPoint as P, GraphDocument, GraphEdit, GraphError, GraphLink, GraphNode};
pub(super) const CENTER: u64 = 50;
pub(super) const CENTER_G4: u64 = 238;
pub(super) const ROW: u32 = 4_999;
pub(super) const ROW_S4: u32 = 49_999;
const HUGE_LINE_BYTES: usize = 132 * 1024;

pub(super) fn source() -> String {
    build_source(1_000, None)
}

/// 100,000-line Rust stress fixture with a >128 KiB single minified line right before
/// ROW_S4 so scrolling verifies both large-document behavior and next-line syntax recovery.
pub(super) fn source_100k() -> String {
    build_source(10_000, Some(4_999))
}

fn build_source(blocks: usize, huge_block: Option<usize>) -> String {
    let mut source =
        String::with_capacity(blocks * 330 + huge_block.map_or(0, |_| HUGE_LINE_BYTES));
    let pad = "abcdefgh".repeat(24);
    for index in 0..blocks {
        if index != 0 {
            source.push('\n');
        }
        if huge_block == Some(index) {
            source.push_str(&format!(
                "fn item_{index}(needle: usize) -> usize {{\n    // 校验一行 🦀\n    if needle > 0 {{\n        let name = \"Norel\";\n        let detail = \"{pad}\";\n        return needle + name.len() + detail.len();\n    }}\n    needle\n}} // {}\n// needle 中文 🦀 end",
                "x".repeat(HUGE_LINE_BYTES)
            ));
        } else {
            source.push_str(&format!(
                "fn item_{index}(needle: usize) -> usize {{\n    // 校验一行 🦀\n    if needle > 0 {{\n        let name = \"Norel\";\n        let detail = \"{pad}\";\n        return needle + name.len() + detail.len();\n    }}\n    needle\n}}\n// needle 中文 🦀 end",
            ));
        }
    }
    source
}

// The 11 × 9 grid centers node 50 exactly. The final sink fits in a wider
// gutter so it does not change the fit rectangle. 90 row links + 60 branches.
pub(super) fn graph() -> Result<GraphDocument, GraphError> {
    let mut doc = GraphDocument::new();
    for id in 1..=100 {
        let p = if id == 100 {
            P::new(10. * 280., 7.5 * 240.)
        } else {
            P::new(((id - 1) % 11) as f32 * 280., ((id - 1) / 11) as f32 * 240.)
        };
        doc.apply(GraphEdit::Insert(
            GraphNode::new(id, format!("Stage {id:03}"), p)
                .input("in")
                .input("aux")
                .output("out")
                .output("next"),
        ))?;
    }
    for id in 1..=99 {
        if id % 11 != 0 {
            doc.apply(GraphEdit::Connect(GraphLink::new(id, "out", id + 1, "in")))?;
        }
        if id <= 60 {
            let to = if id == 60 { 100 } else { id + 11 };
            doc.apply(GraphEdit::Connect(GraphLink::new(id, "next", to, "aux")))?;
        }
    }
    Ok(doc)
}

// 25 × 20 grid (500 nodes) with 480 row links + 270 cross-row links = 750 valid DAG edges.
// Center node 250 sits in the middle with degree 4 (249->250, 250->251, 225->250, 250->275).
pub(super) fn graph_500() -> Result<GraphDocument, GraphError> {
    let mut doc = GraphDocument::new();
    for id in 1..=500 {
        let p = P::new(((id - 1) % 25) as f32 * 280., ((id - 1) / 25) as f32 * 240.);
        doc.apply(GraphEdit::Insert(
            GraphNode::new(id, format!("Stage {id:03}"), p)
                .input("in")
                .input("aux")
                .output("out")
                .output("next"),
        ))?;
    }
    for id in 1..=500 {
        if id % 25 != 0 {
            doc.apply(GraphEdit::Connect(GraphLink::new(id, "out", id + 1, "in")))?;
        }
        if id <= 270 {
            doc.apply(GraphEdit::Connect(GraphLink::new(
                id,
                "next",
                id + 25,
                "aux",
            )))?;
        }
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_inputs() -> Result<(), GraphError> {
        let text = source();
        assert_eq!(text.lines().count(), 10_000);
        assert_eq!(
            text.lines().nth(ROW as usize),
            Some("// needle 中文 🦀 end")
        );
        let graph = graph()?;
        assert_eq!(graph.nodes().len(), 100);
        assert_eq!(graph.links().len(), 150);
        assert_eq!(
            graph
                .links()
                .filter(|e| e.from == CENTER || e.to == CENTER)
                .count(),
            4
        );
        assert!(graph.links().all(|e| e.from < e.to));
        Ok(())
    }

    #[test]
    fn stress_s4_and_g4_inputs_are_exact() -> Result<(), GraphError> {
        let huge = source_100k();
        assert_eq!(huge.lines().count(), 100_000);
        assert!(
            huge.lines()
                .nth((ROW_S4 - 1) as usize)
                .is_some_and(|line| line.len() > 128 * 1024)
        );
        assert_eq!(
            huge.lines().nth(ROW_S4 as usize),
            Some("// needle 中文 🦀 end")
        );
        let g4 = graph_500()?;
        assert_eq!(g4.nodes().len(), 500);
        assert_eq!(g4.links().len(), 750);
        assert_eq!(
            g4.links()
                .filter(|e| e.from == CENTER_G4 || e.to == CENTER_G4)
                .count(),
            4
        );
        assert!(g4.links().all(|e| e.from < e.to));
        Ok(())
    }
}

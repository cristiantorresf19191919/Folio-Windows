//! A deliberately small native Mermaid flowchart subset. Unsupported syntax remains source.
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub nodes: Vec<(String, String)>,
    pub edges: Vec<(usize, usize)>,
}
fn node(text: &str) -> Option<(String, String)> {
    let text = text.trim().trim_end_matches(';').trim();
    let end = text
        .find(|c: char| !c.is_alphanumeric() && c != '_')
        .unwrap_or(text.len());
    if end == 0 {
        return None;
    }
    let id = text[..end].to_owned();
    let rest = text[end..].trim();
    if rest.is_empty() {
        return Some((id.clone(), id));
    }
    let label = rest
        .trim_matches(['[', ']', '(', ')', '{', '}', '"', '\''])
        .to_owned();
    Some((id, label))
}
pub fn parse(source: &str) -> Option<Graph> {
    let mut lines = source.lines();
    let header = lines.next()?.trim();
    if !header.starts_with("flowchart ") && !header.starts_with("graph ") {
        return None;
    }
    let mut graph = Graph::default();
    let mut ids = BTreeMap::new();
    for line in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with("%%") {
            continue;
        }
        if graph.nodes.len() > 100 {
            return None;
        }
        let parts: Vec<_> = line.split("-->").collect();
        if parts.len() > 2
            || line.contains(['|', '&'])
            || line.starts_with("subgraph")
            || line == "end"
        {
            return None;
        }
        let mut indices = vec![];
        for part in parts {
            let (id, label) = node(part)?;
            let index = if let Some(i) = ids.get(&id) {
                let i: usize = *i;
                if label != id {
                    graph.nodes[i].1 = label;
                }
                i
            } else {
                let i = graph.nodes.len();
                graph.nodes.push((id.clone(), label));
                ids.insert(id, i);
                i
            };
            indices.push(index);
        }
        if indices.len() == 2 {
            graph.edges.push((indices[0], indices[1]));
        }
    }
    (!graph.nodes.is_empty()).then_some(graph)
}
pub enum Section<'a> {
    Markdown(&'a str),
    Diagram(&'a str),
}
pub fn sections(source: &str) -> Vec<Section<'_>> {
    let mut parts = vec![];
    let mut cursor = 0;
    while let Some(start) = source[cursor..].find("```mermaid\n") {
        let start = cursor + start;
        if start > cursor {
            parts.push(Section::Markdown(&source[cursor..start]));
        }
        let body = start + 11;
        if let Some(end) = source[body..].find("\n```") {
            parts.push(Section::Diagram(&source[body..body + end]));
            cursor = body + end + 4;
        } else {
            parts.push(Section::Markdown(&source[start..]));
            return parts;
        }
    }
    if cursor < source.len() {
        parts.push(Section::Markdown(&source[cursor..]));
    }
    parts
}

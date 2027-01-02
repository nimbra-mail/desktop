//! What emails ask of tables that Blitz does not do yet, asked of it in another way. Blitz's
//! new table layout (DioxusLabs/blitz#1370) does `columns` and most of `RULES` by itself:
//! these can go once it is in.

use blitz_dom::{BaseDocument, Node, NodeId, UserAgentStylesheet, local_name};

/// Weaker than anything the email says, but for the row's.
///
/// - `<table align="center">` is in the middle.
/// - A row shown as an inline block is a row: Blitz leaves it out, words and all. In a browser
///   it is a small table of its own in the first cell's place, which looks the same where such
///   a row is the table's only one, as emails have it.
const RULES: &str = r#"
table[align="center" i] { margin-left: auto; margin-right: auto; }
tr[style*="inline-block" i] { display: table-row !important; }
"#;

/// Readies an email just parsed, before it is laid out the first time.
pub(super) fn apply(doc: &mut BaseDocument) {
    doc.add_user_agent_stylesheet(UserAgentStylesheet::parse(RULES));
    columns(doc);
}

/// Where each column of a table has a width in pixels and the table has one too, the columns
/// share what the table has beyond theirs. Blitz leaves it empty beside them: a picture's cell
/// of 80 pixels at the top made the whole email that narrow. Each but the last is given its
/// part of the table's width instead, and the last what is left.
fn columns(doc: &mut BaseDocument) {
    let mut widths = Vec::new();
    let mut stack = vec![doc.root_node().id];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else {
            continue;
        };
        stack.extend(node.children.iter().copied());
        if node.data.is_element_with_tag_name(&local_name!("table")) && has_width(node) {
            widths.extend(shares(doc, node));
        }
    }
    let mut mutator = doc.mutate();
    for (cell, width) in widths {
        mutator.set_style_property(cell, "width", &width);
    }
}

/// The cells of the table's first row with the widths they are to have, if all have one in
/// pixels now and no other row has more cells.
fn shares(doc: &BaseDocument, table: &Node) -> Vec<(NodeId, String)> {
    let mut rows = Vec::new();
    for child in elements(doc, table) {
        if is(child, "tr") {
            rows.push(child);
        } else if is(child, "tbody") || is(child, "thead") || is(child, "tfoot") {
            rows.extend(elements(doc, child).filter(|row| is(row, "tr")));
        } else if is(child, "colgroup") || is(child, "col") {
            return Vec::new();
        }
    }
    let cells = |row: &Node| -> Vec<(NodeId, usize, Option<f32>)> {
        elements(doc, row)
            .filter(|cell| is(cell, "td") || is(cell, "th"))
            .map(|cell| {
                let span = cell.attr(local_name!("colspan"));
                let span = span.and_then(|span| span.trim().parse().ok()).unwrap_or(1);
                (cell.id, span, pixels(cell))
            })
            .collect()
    };
    let Some((first, others)) = rows.split_first() else {
        return Vec::new();
    };
    let first = cells(first);
    let wanted: Option<Vec<f32>> = first
        .iter()
        .map(|&(_, span, width)| width.filter(|_| span == 1))
        .collect();
    let Some(wanted) = wanted.filter(|wanted| !wanted.is_empty()) else {
        return Vec::new();
    };
    let more = |row: &&Node| cells(row).iter().map(|cell| cell.1).sum::<usize>() > first.len();
    if others.iter().any(more) {
        return Vec::new();
    }
    let all: f32 = wanted.iter().sum();
    let last = first.len() - 1;
    first
        .iter()
        .zip(wanted)
        .enumerate()
        .map(|(n, (&(cell, ..), width))| {
            // A percentage by itself is passed over in tables; one in a `calc` is not.
            let share = format!("calc({}% + 0.01px)", 100. * width / all);
            (cell, if n == last { "auto".into() } else { share })
        })
        .collect()
}

fn elements<'a>(doc: &'a BaseDocument, node: &'a Node) -> impl Iterator<Item = &'a Node> {
    node.children
        .iter()
        .filter_map(|&id| doc.get_node(id))
        .filter(|node| node.is_element())
}

fn is(node: &Node, tag: &str) -> bool {
    node.element_data()
        .is_some_and(|element| &*element.name.local == tag)
}

/// What the element's own `style` says of `name`.
fn styled<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    node.attr(local_name!("style"))?
        .rsplit(';')
        .filter_map(|one| one.split_once(':'))
        .find(|(of, _)| of.trim().eq_ignore_ascii_case(name))
        .map(|(_, value)| value.trim())
}

/// Whether the table is as wide as it says, not as its cells are. One laid out by its columns
/// alone (`table-layout: fixed`) shares its width already.
fn has_width(table: &Node) -> bool {
    let said = |value: &str| value.starts_with(|c: char| c.is_ascii_digit() && c != '0');
    styled(table, "table-layout").is_none()
        && (styled(table, "width").is_some_and(said)
            || styled(table, "min-width").is_some_and(said)
            || table
                .attr(local_name!("width"))
                .is_some_and(|width| said(width.trim())))
}

/// The width a cell has in pixels.
fn pixels(cell: &Node) -> Option<f32> {
    let value = match styled(cell, "width") {
        Some(value) => value.strip_suffix("px")?,
        None => {
            let value = cell.attr(local_name!("width"))?.trim();
            value.strip_suffix("px").unwrap_or(value)
        }
    };
    value.trim().parse().ok().filter(|width| *width > 0.)
}

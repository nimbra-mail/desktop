//! What emails are laid out with and Blitz does not do yet, done to the page itself before
//! it is painted, from the styles Blitz computed.
//!
//! - **Cells made blocks.** Emails stack a row's cells on a narrow screen with
//!   `td { display: block }`, and some do it at any width. Inside a table CSS puts an
//!   anonymous cell (and row) around such blocks, and an anonymous table around cells left
//!   in a block (CSS 2.2, 17.2.1); Blitz leaves them out, text and all. Here they are given
//!   those boxes (DioxusLabs/blitz#781, #783).
//! - **Pictures of no height** (`height: 0 !important` with a `min-width`, to hold Gmail's
//!   page open): Blitz works the height out again from the width.
//! - **Block pictures in a link in `<center>`**, which centres them in a browser.
//! - **Merged borders** (`border-collapse: collapse`): Blitz draws every line of the table as
//!   its first cell's. Where the cells differ, as under the rows of an invoice, each draws
//!   its own.
//! - **Columns wider than their table** (`width` and padding that come to more than it has):
//!   a browser narrows them, Blitz lets them out of it.
//!
//! What only needs a style is given an attribute that `RULES` styles: as the app's own
//! rules, they win over an email's `!important`.

use std::sync::LazyLock;

use blitz_dom::{
    Attribute, BaseDocument, CopyStyleGetters as _, DocumentMutator, NodeId, QualName,
    UserAgentStylesheet, local_name, ns,
};
use style::computed_values::border_collapse::T as BorderCollapse;
use style::selector_parser::RestyleDamage;
use style::values::computed::{Display, Size};
use style::values::specified::box_::{DisplayInside, DisplayOutside};

/// The styles of what was marked (`Mark`).
static RULES: LazyLock<String> = LazyLock::new(|| {
    let mut rules = "[nimbra-hidden]{display:none!important}\
         [nimbra-centred]{margin-left:auto!important;margin-right:auto!important}\
         [nimbra-separate]{border-collapse:separate!important;border-spacing:0!important}\
         [nimbra-shared~=left]{border-left-width:0!important}\
         [nimbra-shared~=top]{border-top-width:0!important}"
        .to_string();
    // Blitz goes by a share of the table alone only in a table of fixed layout, but by any
    // sum with one.
    for share in 1..=100 {
        rules.push_str(&format!(
            "[nimbra-width='{share}']{{width:calc({share}% + .01px)!important}}"
        ));
    }
    rules
});

/// What was done to the page, at the width it was last laid out at.
#[derive(Default)]
pub(super) struct Mended {
    /// The boxes put around what its tables could not hold.
    boxes: Vec<Boxed>,
    marked: Vec<Mark>,
}

/// An attribute put on an element for its style (`RULES`).
struct Mark {
    id: NodeId,
    name: &'static str,
    value: String,
}

impl Mark {
    fn new(id: NodeId, name: &'static str) -> Self {
        Self::with(id, name, String::new())
    }

    fn with(id: NodeId, name: &'static str, value: String) -> Self {
        Self { id, name, value }
    }

    fn attribute(&self) -> QualName {
        QualName::new(None, ns!(), self.name.into())
    }
}

/// A run of a page's nodes and the boxes around it: the outermost, and the one they are in.
struct Boxed {
    outer: NodeId,
    inner: NodeId,
}

/// What a run of neighbours lacks around it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Lacks {
    /// Blocks in a row.
    Cell,
    /// Blocks in a table or a group of rows.
    RowAndCell,
    /// Rows or groups of them in a block.
    Table,
    /// Cells in a block.
    TableAndRow,
}

/// Gives the page `RULES`, and the pictures of its `background` attributes (a stripe or a
/// photo behind a cell), which Blitz does not read. Before it is first laid out: given
/// later, its pictures already here would be lost.
pub(super) fn prepare(doc: &mut BaseDocument) {
    doc.add_user_agent_stylesheet(UserAgentStylesheet::parse(&RULES));
    let mut pictures = Vec::new();
    let mut stack = vec![doc.root_element().id];
    while let Some(node) = stack.pop().and_then(|id| doc.get_node(id)) {
        stack.extend(node.children.iter().copied());
        let Some(url) = node.attr(local_name!("background")) else {
            continue;
        };
        let url = url.trim();
        if url.is_empty() || url.contains(['"', '\\', '\n']) {
            continue;
        }
        // First, so that the element's own style wins over it.
        let own = node.attr(local_name!("style")).unwrap_or_default();
        let style = format!("background-image:url(\"{url}\");{own}");
        pictures.push((node.id, style));
    }
    let mut mutator = doc.mutate();
    for (id, style) in pictures {
        mutator.set_attribute(id, QualName::new(None, ns!(), local_name!("style")), &style);
    }
}

impl Mended {
    /// Puts the page back as it was sent, before it is laid out at another width: which
    /// cells are blocks depends on it.
    pub(super) fn undo(&mut self, doc: &mut BaseDocument) {
        if self.boxes.is_empty() && self.marked.is_empty() {
            return;
        }
        for Boxed { inner, .. } in &self.boxes {
            lay_out_anew(doc, *inner);
        }
        self.marked.iter().for_each(|mark| build_anew(doc, mark));
        let mut mutator = doc.mutate();
        for Boxed { outer, inner } in self.boxes.drain(..).rev() {
            let held: Vec<NodeId> = mutator.child_ids(inner).to_vec();
            mutator.insert_nodes_before(outer, &held);
            mutator.remove_and_drop_node(outer);
        }
        for mark in self.marked.drain(..) {
            mutator.clear_attribute(mark.id, mark.attribute());
        }
    }

    /// Mends the laid-out page. True when it has to be laid out again.
    pub(super) fn mend(&mut self, doc: &mut BaseDocument) -> bool {
        let Found { runs, marks } = find(doc);
        if runs.is_empty() && marks.is_empty() {
            return false;
        }
        let runs: Vec<_> = runs
            .into_iter()
            .map(|(run, lacks)| (stand_ins(doc, run[0]), run, lacks))
            .collect();
        for (_, run, _) in &runs {
            run.iter().for_each(|&id| lay_out_anew(doc, id));
        }
        marks.iter().for_each(|mark| build_anew(doc, mark));
        let mut mutator = doc.mutate();
        for (stand_ins, run, lacks) in runs {
            self.boxes
                .push(put_in_boxes(&mut mutator, stand_ins, &run, lacks));
        }
        for mark in &marks {
            mutator.set_attribute(mark.id, mark.attribute(), &mark.value);
        }
        self.marked = marks;
        true
    }
}

/// Has everything in `id` laid out from scratch: what a table left out was never laid out,
/// and what was as blocks is its table's once it is a part of one.
fn lay_out_anew(doc: &mut BaseDocument, id: NodeId) {
    let Some(node) = doc.get_node_mut(id) else {
        return;
    };
    node.insert_damage(RestyleDamage::from_bits_retain(!0));
    *node.layout_children.borrow_mut() = None;
    for child in node.children.clone() {
        lay_out_anew(doc, child);
    }
}

/// Has the table `mark` is on built again with its new style: Blitz keeps how its borders
/// and columns were when it was first laid out.
fn build_anew(doc: &mut BaseDocument, mark: &Mark) {
    if matches!(
        mark.name,
        "nimbra-separate" | "nimbra-width" | "nimbra-shared"
    ) && let Some(node) = doc.get_node_mut(mark.id)
    {
        node.insert_damage(RestyleDamage::from_bits_retain(!0));
        *node.layout_children.borrow_mut() = None;
    }
}

/// Puts the neighbours of `run` in the boxes they lack. Right above them come `stand_ins`.
fn put_in_boxes(
    mutator: &mut DocumentMutator<'_>,
    stand_ins: Vec<(QualName, Vec<Attribute>)>,
    run: &[NodeId],
    lacks: Lacks,
) -> Boxed {
    let (boxes, held_as, last): (&[&str], _, _) = match lacks {
        Lacks::Cell => (&["table-cell"], "block", "block"),
        Lacks::RowAndCell => (&["table-row", "table-cell"], "block", "block"),
        // Blitz leaves out `contents` in a table.
        Lacks::Table => (&["table"], "table-row-group", "table-row-group"),
        Lacks::TableAndRow => (&["table"], "table-row-group", "table-row"),
    };
    let mut chain: Vec<(QualName, Vec<Attribute>, &str)> = boxes
        .iter()
        .map(|display| (anonymous(), Vec::new(), *display))
        .collect();
    chain.extend(
        stand_ins
            .into_iter()
            .map(|(name, attributes)| (name, attributes, held_as)),
    );
    // A cell that is in no row at all (`display: table-cell` on a `div`).
    if chain.len() == boxes.len() && last != held_as {
        chain.push((anonymous(), Vec::new(), last));
    } else if chain.len() > boxes.len()
        && let Some((_, _, display)) = chain.last_mut()
    {
        *display = last;
    }
    let made: Vec<NodeId> = chain
        .into_iter()
        .map(|(name, mut attributes, display)| {
            attributes.push(Attribute {
                name: QualName::new(None, ns!(), local_name!("style")),
                value: format!("all:unset!important;display:{display}!important"),
            });
            mutator.create_element(name, attributes)
        })
        .collect();
    for pair in made.windows(2) {
        mutator.append_children(pair[0], &[pair[1]]);
    }
    let (outer, inner) = (made[0], made[made.len() - 1]);
    mutator.insert_nodes_before(run[0], &[outer]);
    mutator.append_children(inner, run);
    Boxed { outer, inner }
}

/// The name of the boxes made here: none an email's rules name.
fn anonymous() -> QualName {
    QualName::new(None, ns!(html), "nimbra-box".into())
}

/// The elements `id` is in up to its table, outermost first, as they are to be made again
/// around it in the boxes: an email's rules (`.row > tbody > tr > td`) and the table's
/// `cellpadding` still find it under them.
fn stand_ins(doc: &BaseDocument, id: NodeId) -> Vec<(QualName, Vec<Attribute>)> {
    let mut above = Vec::new();
    let mut parent = doc.get_node(id).and_then(|node| node.parent);
    while let Some(element) = parent.and_then(|id| doc.get_node(id)) {
        let Some(data) = element.element_data() else {
            break;
        };
        let name = &data.name.local;
        let is_table = *name == local_name!("table");
        if !is_table && !["tr", "tbody", "thead", "tfoot"].contains(&&**name) {
            break;
        }
        let attributes = data
            .attrs()
            .iter()
            .filter(|attribute| !["id", "style"].contains(&&*attribute.name.local))
            .cloned()
            .collect();
        above.push((data.name.clone(), attributes));
        if is_table {
            break;
        }
        parent = element.parent;
    }
    above.reverse();
    above
}

/// What of a page has to be mended.
#[derive(Default)]
struct Found {
    /// Neighbours, and what they lack.
    runs: Vec<(Vec<NodeId>, Lacks)>,
    marks: Vec<Mark>,
}

fn find(doc: &BaseDocument) -> Found {
    let mut found = Found::default();
    let mut stack = vec![doc.root_element().id];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else {
            continue;
        };
        let Some(display) = display_of(doc, id) else {
            continue;
        };
        if display.is_none() {
            continue;
        }
        if node.data.is_element_with_tag_name(&local_name!("img")) {
            if has_no_height(doc, id) {
                found.marks.push(Mark::new(id, "nimbra-hidden"));
            } else if display.outside() == DisplayOutside::Block && centred_by_link(doc, id) {
                found.marks.push(Mark::new(id, "nimbra-centred"));
            }
            continue;
        }
        if display.inside() == DisplayInside::Table {
            let rows = rows(doc, id);
            share_borders(doc, id, &rows, &mut found.marks);
            narrow_columns(doc, id, &rows, &mut found.marks);
        }
        runs(doc, id, display, &mut found.runs);
        stack.extend(node.children.iter().copied());
    }
    found
}

fn display_of(doc: &BaseDocument, id: NodeId) -> Option<Display> {
    Some(doc.get_node(id)?.primary_styles()?.clone_display())
}

/// The cells of the table `id`, row by row.
fn rows(doc: &BaseDocument, id: NodeId) -> Vec<Vec<NodeId>> {
    let mut rows = Vec::new();
    let mut stack = vec![id];
    while let Some(node) = stack.pop().and_then(|id| doc.get_node(id)) {
        let shown = |inside: &[DisplayInside]| {
            let children = node.children.iter().copied();
            children
                .filter(|&child| {
                    display_of(doc, child).is_some_and(|display| inside.contains(&display.inside()))
                })
                .collect::<Vec<_>>()
        };
        if display_of(doc, node.id).is_some_and(|d| d.inside() == DisplayInside::TableRow) {
            rows.push(shown(&[DisplayInside::TableCell]));
        } else {
            let parts = [
                DisplayInside::TableRow,
                DisplayInside::TableRowGroup,
                DisplayInside::TableHeaderGroup,
                DisplayInside::TableFooterGroup,
            ];
            stack.extend(shown(&parts).into_iter().rev());
        }
    }
    rows
}

/// A cell's lines: top, right, bottom and left, in points.
fn lines(doc: &BaseDocument, cell: NodeId) -> [f32; 4] {
    let Some(style) = doc.get_node(cell).and_then(|node| node.primary_styles()) else {
        return [0.; 4];
    };
    let border = style.get_border();
    [
        (border.border_top_style, &border.border_top_width),
        (border.border_right_style, &border.border_right_width),
        (border.border_bottom_style, &border.border_bottom_width),
        (border.border_left_style, &border.border_left_width),
    ]
    .map(|(style, width)| {
        if style.none_or_hidden() {
            0.
        } else {
            width.0.to_f32_px()
        }
    })
}

/// Has each cell of the table `id` draw its own lines where its borders are merged and not
/// all the same, the line two cells share drawn by one of them.
fn share_borders(doc: &BaseDocument, id: NodeId, rows: &[Vec<NodeId>], marks: &mut Vec<Mark>) {
    let merged = doc
        .get_node(id)
        .and_then(|node| node.primary_styles())
        .is_some_and(|style| style.clone_border_collapse() == BorderCollapse::Collapse);
    if !merged {
        return;
    }
    let lines: Vec<Vec<(NodeId, [f32; 4])>> = rows
        .iter()
        .map(|row| row.iter().map(|&cell| (cell, lines(doc, cell))).collect())
        .collect();
    let mut all = lines.iter().flatten().flat_map(|(_, lines)| lines);
    let first = all.next().copied().unwrap_or_default();
    if all.all(|&line| line == first) {
        return;
    }
    marks.push(Mark::new(id, "nimbra-separate"));
    let mut above = false;
    for row in &lines {
        let mut before = false;
        for &(cell, [top, right, bottom, left]) in row {
            let mut shared = Vec::new();
            if before && left > 0. {
                shared.push("left");
            }
            if above && top > 0. {
                shared.push("top");
            }
            if [top, right, bottom, left].iter().any(|line| *line > 0.) {
                // A cell told to merge its borders does not draw them itself.
                marks.push(Mark::new(cell, "nimbra-separate"));
            }
            if !shared.is_empty() {
                marks.push(Mark::with(cell, "nimbra-shared", shared.join(" ")));
            }
            before = right > 0.;
        }
        above = row.iter().any(|(_, [_, _, bottom, _])| *bottom > 0.);
    }
}

/// Gives the columns of the table `id` their share of its width where they are laid out wider
/// than it. Its first row's cells are what Blitz goes by.
fn narrow_columns(doc: &BaseDocument, id: NodeId, rows: &[Vec<NodeId>], marks: &mut Vec<Mark>) {
    let width = |id| {
        doc.get_node(id)
            .map_or(0., |node| node.final_layout().size.width)
    };
    let Some(row) = rows.first() else {
        return;
    };
    let wide: f32 = row.iter().map(|&cell| width(cell)).sum();
    if width(id) <= 0. || wide <= width(id) + 1. {
        return;
    }
    for &cell in row {
        let share = (100. * width(cell) / wide).floor() as u32;
        if share > 0 {
            marks.push(Mark::with(cell, "nimbra-width", share.to_string()));
        }
    }
}

/// The neighbours among the children of `id`, shown as `display`, that are not where CSS
/// lays them out. Text between them goes along, and text alone is left where it is.
fn runs(doc: &BaseDocument, id: NodeId, display: Display, runs: &mut Vec<(Vec<NodeId>, Lacks)>) {
    let Some(node) = doc.get_node(id) else {
        return;
    };
    let mut run = Vec::new();
    let mut lacked = None;
    for &child in &node.children {
        let Some(shown) = display_of(doc, child).filter(|shown| !shown.is_none()) else {
            continue;
        };
        let lacks = lacks(doc, child, shown, display);
        if lacks != lacked
            && let Some(lacks) = lacked
        {
            runs.push((std::mem::take(&mut run), lacks));
        }
        lacked = lacks;
        if lacks.is_some() {
            run.push(child);
        }
    }
    if let Some(lacks) = lacked {
        runs.push((run, lacks));
    }
}

/// What `child`, shown as `shown`, lacks around it in a parent shown as `parent`.
fn lacks(doc: &BaseDocument, child: NodeId, shown: Display, parent: Display) -> Option<Lacks> {
    let out_of_flow = doc
        .get_node(child)
        .and_then(|node| node.primary_styles())
        .is_some_and(|style| style.clone_position().is_absolutely_positioned());
    if out_of_flow || shown.is_contents() || parent.is_contents() {
        return None;
    }
    let is_box = matches!(
        shown.outside(),
        DisplayOutside::Block | DisplayOutside::Inline
    );
    match parent.inside() {
        DisplayInside::TableRow => is_box.then_some(Lacks::Cell),
        DisplayInside::Table
        | DisplayInside::TableRowGroup
        | DisplayInside::TableHeaderGroup
        | DisplayInside::TableFooterGroup => is_box.then_some(Lacks::RowAndCell),
        DisplayInside::Flow | DisplayInside::FlowRoot | DisplayInside::TableCell => {
            match shown.inside() {
                DisplayInside::TableCell => Some(Lacks::TableAndRow),
                DisplayInside::TableRow
                | DisplayInside::TableRowGroup
                | DisplayInside::TableHeaderGroup
                | DisplayInside::TableFooterGroup => Some(Lacks::Table),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether the picture `id` is told to have no height, and is to be shown all the same.
fn has_no_height(doc: &BaseDocument, id: NodeId) -> bool {
    doc.get_node(id)
        .and_then(|node| node.primary_styles())
        .is_some_and(|style| {
            matches!(&style.get_position().height, Size::LengthPercentage(height)
                if height.0.to_length().is_some_and(|length| length.px() == 0.))
        })
}

/// Whether the block picture `id` sits in an inline box (a link) that `<center>` centres.
fn centred_by_link(doc: &BaseDocument, id: NodeId) -> bool {
    let mut inline = false;
    let mut above = doc.get_node(id).and_then(|node| node.parent);
    while let Some(id) = above {
        let Some(node) = doc.get_node(id) else {
            return false;
        };
        let Some(style) = node.primary_styles() else {
            return false;
        };
        if style.clone_display() != Display::Inline {
            return inline
                && style.clone_text_align() == style::values::computed::TextAlign::MozCenter;
        }
        inline = true;
        above = node.parent;
    }
    false
}

#[cfg(test)]
mod tests {
    use blitz_dom::BaseDocument;

    /// Where the element `id` is laid out: left, top, width and height.
    fn place(doc: &BaseDocument, id: &str) -> (f32, f32, f32, f32) {
        let node = doc.get_element_by_id(id).unwrap();
        let rect = doc.get_client_bounding_rect(node).unwrap();
        (
            rect.x as f32,
            rect.y as f32,
            rect.width as f32,
            rect.height as f32,
        )
    }

    fn laid_out(html: &str, width: f32) -> super::super::doc::EmailDoc {
        super::super::doc::laid_out_for_tests(html, width)
    }

    const STACKS: &str = "<style>@media (max-width:500px){td.c{display:block;width:100%}}</style>\
         <body style=\"margin:0\"><table width=\"100%\" cellspacing=\"0\" cellpadding=\"0\"><tr>\
         <td class=\"c\" id=\"a\">One</td> <td class=\"c\" id=\"b\">Two</td></tr></table></body>";

    #[test]
    fn cells_made_blocks_stack_and_are_cells_again_when_wide() {
        let mut doc = laid_out(STACKS, 400.);
        let (a, b) = (place(doc.page(), "a"), place(doc.page(), "b"));
        assert!(a.3 > 0. && b.3 > 0., "{a:?} {b:?}");
        assert!(b.1 >= a.1 + a.3, "one under the other: {a:?} {b:?}");
        assert_eq!((a.2, b.2), (400., 400.));
        doc.place(800., None);
        doc.settle();
        let (a, b) = (place(doc.page(), "a"), place(doc.page(), "b"));
        assert_eq!(a.1, b.1, "side by side");
        assert!(b.0 >= a.0 + a.2, "{a:?} {b:?}");
        doc.place(400., None);
        doc.settle();
        let (a, b) = (place(doc.page(), "a"), place(doc.page(), "b"));
        assert!(b.1 >= a.1 + a.3, "{a:?} {b:?}");
    }

    #[test]
    fn a_stacked_cell_keeps_the_rules_that_name_what_it_is_in() {
        let doc = laid_out(
            "<style>td{display:block;width:100%} table.x > tbody > tr > td{padding-left:30px}\
             </style><body style=\"margin:0\"><table class=\"x\" id=\"t\" width=\"100%\" \
             cellspacing=\"0\" cellpadding=\"7\"><tr><td><div id=\"a\">One</div></td></tr></table>\
             </body>",
            400.,
        );
        let a = place(doc.page(), "a");
        assert_eq!((a.0, a.1), (30., 7.));
        assert_eq!(doc.page().query_selector_all("#t").unwrap().len(), 1);
    }

    #[test]
    fn rows_of_a_table_made_a_block_are_in_line() {
        let doc = laid_out(
            "<style>table{display:block}</style><body style=\"margin:0\"><table cellspacing=\"0\">\
             <tr><td width=\"80\" id=\"a\">A</td><td id=\"b\">B</td></tr>\
             <tr><td>C</td><td id=\"c\">D</td></tr></table></body>",
            400.,
        );
        let [a, b, c] = ["a", "b", "c"].map(|id| place(doc.page(), id));
        assert_eq!((a.1, b.0), (b.1, a.0 + a.2));
        assert_eq!((c.0, c.1), (b.0, b.1 + b.3));
    }

    #[test]
    fn a_block_between_two_cells_and_a_row_made_a_block_still_show() {
        let doc = laid_out(
            "<body style=\"margin:0\"><table><tr><td></td>\
             <td id=\"a\" style=\"display:block;max-width:300px\"><div><table><tr><td>Hello</td></tr>\
             </table></div></td><td></td></tr></table>\
             <table><tr style=\"display:block\"><td id=\"b\">There</td></tr></table></body>",
            400.,
        );
        let (a, b) = (place(doc.page(), "a"), place(doc.page(), "b"));
        assert!(a.2 > 0. && a.3 > 0., "{a:?}");
        assert!(b.2 > 0. && b.1 >= a.1 + a.3, "{b:?}");
    }

    #[test]
    fn an_invoice_s_lines_are_each_cell_s_own() {
        let doc = laid_out(
            "<style>table{border-collapse:collapse!important} td{border-bottom:2px solid #000;padding:0}\
             .g td{border:2px solid #000}</style><body style=\"margin:0\"><table><tr>\
             <td style=\"border:0\"><div style=\"height:20px\">A</div></td></tr><tr><td id=\"a\">\
             <div style=\"height:20px\">B</div></td></tr></table><table class=\"g\"><tr>\
             <td id=\"b\">C</td></tr></table></body>",
            400.,
        );
        assert_eq!(place(doc.page(), "a").3, 22.);
        let drawn = |id| {
            let cell = doc.page().get_element_by_id(id).unwrap();
            doc.page().get_node(cell).unwrap().final_layout().border
        };
        assert_eq!((drawn("a").bottom, drawn("a").top), (2., 0.));
        let marked = doc
            .page()
            .query_selector_all("table[nimbra-separate]")
            .unwrap();
        assert_eq!(
            marked.len(),
            1,
            "not the table whose lines are all the same"
        );
    }

    #[test]
    fn a_cell_s_background_attribute_is_its_picture() {
        let doc = laid_out(
            "<body style=\"margin:0\"><table><tr><td id=\"a\" style=\"padding:0\" \
             background=\"https://example.com/a.png\">A</td></tr></table></body>",
            400.,
        );
        let cell = doc.page().get_element_by_id("a").unwrap();
        let style = doc.page().get_node(cell).unwrap().primary_styles().unwrap();
        let pictures = format!("{:?}", style.get_background().background_image);
        assert!(pictures.contains("example.com/a.png"), "{pictures}");
    }

    #[test]
    fn a_column_wider_than_its_table_is_narrowed_to_it() {
        let doc = laid_out(
            "<body style=\"margin:0\"><table id=\"t\" width=\"300\" cellspacing=\"0\" \
             style=\"table-layout:auto\"><tr><td id=\"a\" \
             style=\"width:290px;padding:0 20px\">Hello</td></tr></table></body>",
            400.,
        );
        assert_eq!(place(doc.page(), "t").2, 300.);
        assert!((place(doc.page(), "a").2 - 300.).abs() < 1.);
    }

    #[test]
    fn a_picture_of_no_height_takes_no_room_and_a_linked_one_is_centred() {
        let picture =
            "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";
        let doc = laid_out(
            &format!(
                "<body style=\"margin:0\"><center><img src=\"{picture}\" \
                 style=\"min-width:300px;height:0!important\"></center><p id=\"a\" \
                 style=\"margin:0\">Text</p><center><a href=\"https://example.com\" \
                 style=\"text-align:center\"><img id=\"b\" width=\"100\" height=\"20\" \
                 src=\"{picture}\" style=\"display:block\"></a></center></body>"
            ),
            400.,
        );
        let (a, b) = (place(doc.page(), "a"), place(doc.page(), "b"));
        assert!(a.1 < 30., "{a:?}");
        assert_eq!((b.0, b.2), (150., 100.));
    }
}

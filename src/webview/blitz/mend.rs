//! What emails are laid out with and Blitz does not do yet, done to the page itself before
//! it is painted, from the styles Blitz computed.
//!
//! - **Cells made blocks.** Emails stack a row's cells on a narrow screen with
//!   `td { display: block }`, and some do it at any width. Inside a table CSS puts an
//!   anonymous cell (and row) around such blocks, and an anonymous table around cells left
//!   in a block (CSS 2.2, 17.2.1); Blitz leaves them out, text and all. Here they are given
//!   those boxes (DioxusLabs/blitz#781, #783).
//! - **Titles of tables** (`<caption>`), which Blitz leaves out: given a row of their own.
//! - **Block pictures in a link in `<center>`**, which centres them in a browser.
//! - **Merged borders** (`border-collapse: collapse`): Blitz draws every line of the table as
//!   its first cell's. Where the cells differ, as under the rows of an invoice, each draws
//!   its own.
//! - **Buttons and labels in a line** (a link with padding, a border, rounded corners or a
//!   gradient): Blitz draws their colour behind the text alone.
//! - **Pictures that are not shown**, blocked, gone or without an address: their `alt` text stands
//!   where they would be.
//! - **The picture behind the whole email** (`<body background>`), which Blitz stops at the
//!   body's own edges.
//! - **Tabs** in text that keeps its spaces, which Blitz draws as boxes.
//!
//! What its lines of text need is found in `lines`.
//!
//! What cannot be done from here is in the patched Blitz (`patches/gpui.patch`): how
//! wide a table's columns are, and what some of HTML's old attributes mean.
//!
//! What only needs a style is given an attribute that `RULES` styles: as the app's own
//! rules, they win over an email's `!important`.

use std::collections::HashSet;

use super::lines::{self, Lines};
use blitz_dom::{
    Attribute, BaseDocument, CopyStyleGetters as _, DocumentMutator, NodeData, NodeId, QualName,
    UserAgentStylesheet, local_name, ns,
};
use style::computed_values::border_collapse::T as BorderCollapse;
use style::computed_values::white_space_collapse::T as WhiteSpaceCollapse;
use style::properties::{ComputedValues, LonghandId, PropertyDeclarationId};
use style::selector_parser::RestyleDamage;
use style::values::computed::{Display, Image, MaxSize, NonNegativeLengthPercentage, Size};
use style::values::specified::box_::{DisplayInside, DisplayOutside};

/// The styles of what was marked (`Mark`).
const RULES: &str = "[nimbra-hidden]{display:none!important}\
     [nimbra-clear]{display:block!important;clear:both!important}\
     table:not([bordercolor]),table[border]:not([bordercolor],[border=\"0\"])>*>tr>:is(td,th)\
     {border-color:gray}\
     [nimbra-block]{display:block!important}\
     [nimbra-split]{display:contents!important}\
     [nimbra-centred]{margin-left:auto!important;margin-right:auto!important}\
     [nimbra-separate]{border-collapse:separate!important;border-spacing:0!important}\
     [nimbra-shared~=left]{border-left-width:0!important}\
     [nimbra-shared~=top]{border-top-width:0!important}";

/// The most times a page is mended at one width: the boxes put around cells change how wide
/// what is in them is, which is then seen to.
const TIMES: usize = 3;

/// What was done to the page, at the width it was last laid out at.
#[derive(Default)]
pub(super) struct Mended {
    /// The boxes put around what its tables could not hold.
    boxes: Vec<Boxed>,
    /// The `alt` texts put before their pictures.
    texts: Vec<NodeId>,
    /// The texts given hyphens, as they were.
    hyphened: Vec<(NodeId, String)>,
    marked: Vec<Mark>,
}

/// An attribute put on an element for its style: one `RULES` names, or its own `style` with
/// its width added.
struct Mark {
    id: NodeId,
    name: &'static str,
    value: String,
    /// What the element had there.
    before: Option<String>,
}

impl Mark {
    fn new(id: NodeId, name: &'static str) -> Self {
        Self::with(id, name, String::new())
    }

    fn with(id: NodeId, name: &'static str, value: String) -> Self {
        Self {
            id,
            name,
            value,
            before: None,
        }
    }

    /// The element `id` with `rules` after the ones of its own `style`.
    fn style(doc: &BaseDocument, id: NodeId, rules: &str) -> Self {
        let before = doc
            .get_node(id)
            .and_then(|node| node.attr(local_name!("style")))
            .map(str::to_string);
        let own = before.as_deref().unwrap_or_default();
        Self {
            value: format!("{own};{rules}"),
            name: "style",
            id,
            before,
        }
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
    /// A table's title, over this many columns.
    Title(usize),
}

/// Gives the page `RULES`, and the pictures of its `background` attributes (a stripe or a
/// photo behind a cell), which Blitz does not read. Before it is first laid out: given
/// later, its pictures already here would be lost.
pub(super) fn prepare(doc: &mut BaseDocument) {
    doc.add_user_agent_stylesheet(UserAgentStylesheet::parse(RULES));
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
        let is_as_sent = self.boxes.is_empty()
            && self.texts.is_empty()
            && self.hyphened.is_empty()
            && self.marked.is_empty();
        if is_as_sent {
            return;
        }
        for Boxed { inner, .. } in &self.boxes {
            lay_out_anew(doc, *inner);
        }
        self.marked.iter().for_each(|mark| build_anew(doc, mark));
        let mut mutator = doc.mutate();
        // Before the boxes go: some of them are marked too.
        for mark in self.marked.drain(..).rev() {
            match &mark.before {
                Some(before) => mutator.set_attribute(mark.id, mark.attribute(), before),
                None => mutator.clear_attribute(mark.id, mark.attribute()),
            }
        }
        for Boxed { outer, inner } in self.boxes.drain(..).rev() {
            let held: Vec<NodeId> = mutator.child_ids(inner).to_vec();
            mutator.insert_nodes_before(outer, &held);
            mutator.remove_and_drop_node(outer);
        }
        for (id, text) in self.hyphened.drain(..).rev() {
            mutator.set_node_text(id, &text);
        }
        for text in self.texts.drain(..) {
            mutator.remove_and_drop_node(text);
        }
    }

    /// Mends the laid-out page, having it laid out again by `lay_out`.
    pub(super) fn mend(
        &mut self,
        doc: &mut BaseDocument,
        pictures: &Pictures,
        mut lay_out: impl FnMut(&mut BaseDocument),
    ) {
        for _ in 0..TIMES {
            if !self.mend_once(doc, pictures) {
                return;
            }
            lay_out(doc);
        }
    }

    /// Mends what there is to now. False when there was nothing.
    fn mend_once(&mut self, doc: &mut BaseDocument, pictures: &Pictures) -> bool {
        let Found {
            runs,
            mut marks,
            mut texts,
            tabs,
        } = find(doc, pictures);
        let lines = Lines::find(doc);
        if runs.is_empty()
            && marks.is_empty()
            && texts.is_empty()
            && tabs.is_empty()
            && lines.is_empty()
        {
            return false;
        }
        marks.extend(lines.split.iter().map(|&id| Mark::new(id, lines::SPLIT)));
        let styled = lines.styled.iter();
        marks.extend(styled.map(|(id, rules)| Mark::style(doc, *id, rules)));
        // A marker is in the first line of its item: one of no width.
        texts.extend(lines.after_marker.into_iter().map(|block| Instead {
            image: block,
            text: "\u{200b}".to_string(),
            rules: String::new(),
        }));
        for (run, _) in &lines.held {
            run.iter().for_each(|&id| lay_out_anew(doc, id));
        }
        for (id, _) in &lines.hyphened {
            if let Some(NodeData::Text(text)) = doc.get_node(*id).map(|node| &node.data) {
                self.hyphened.push((*id, text.content.to_string()));
            }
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
        for (run, rules) in lines.held {
            let held = mutator.create_element(anonymous(), vec![style_of(rules)]);
            mutator.insert_nodes_before(run[0], &[held]);
            mutator.append_children(held, &run);
            self.boxes.push(Boxed {
                outer: held,
                inner: held,
            });
        }
        for (id, text) in tabs.into_iter().chain(lines.hyphened) {
            mutator.set_node_text(id, &text);
        }
        for Instead { image, text, rules } in texts {
            let held = mutator.create_element(anonymous(), vec![style_of(rules)]);
            let text = mutator.create_text_node(&text);
            mutator.append_children(held, &[text]);
            mutator.insert_nodes_before(image, &[held]);
            self.texts.push(held);
        }
        for mark in &marks {
            mutator.set_attribute(mark.id, mark.attribute(), &mark.value);
        }
        self.marked.extend(marks);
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
    let id = match mark.name {
        "nimbra-separate" => Some(mark.id),
        // What it holds is its parent's now.
        lines::SPLIT => doc.get_node(mark.id).and_then(|node| node.parent),
        _ => None,
    };
    if let Some(node) = id.and_then(|id| doc.get_node_mut(id)) {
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
    let stand_ins = match lacks {
        Lacks::Title(_) => Vec::new(),
        _ => stand_ins,
    };
    let (boxes, held_as, last): (&[&str], _, _) = match lacks {
        Lacks::Title(_) => (&["table-row", "table-cell"], "block", "block"),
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
            // A title is no wider than its table.
            let narrow = match lacks {
                Lacks::Title(_) if display == "table-cell" => "max-width:1px!important;",
                _ => "",
            };
            attributes.push(Attribute {
                name: QualName::new(None, ns!(), local_name!("style")),
                value: format!("all:unset!important;{narrow}display:{display}!important"),
            });
            if let Lacks::Title(columns) = lacks
                && display == "table-cell"
            {
                attributes.push(Attribute {
                    name: QualName::new(None, ns!(), local_name!("colspan")),
                    value: columns.to_string(),
                });
            }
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

fn style_of(rules: String) -> Attribute {
    Attribute {
        name: QualName::new(None, ns!(), local_name!("style")),
        value: rules,
    }
}

/// The name of the boxes made here: none an email's rules name.
fn anonymous() -> QualName {
    QualName::new(None, ns!(html), lines::BOX.into())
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
    texts: Vec<Instead>,
    /// Texts without their tabs.
    tabs: Vec<(NodeId, String)>,
}

/// The text shown instead of a picture.
struct Instead {
    image: NodeId,
    text: String,
    /// Its box's.
    rules: String,
}

/// What comes of the pictures an email takes from the web: whether they are loaded at all,
/// and the addresses of those that did not come.
pub(super) struct Pictures {
    pub(super) loaded: bool,
    pub(super) missing: HashSet<String>,
}

impl Pictures {
    /// Whether the picture at `address` is there, or may still come.
    fn come(&self, address: &str) -> bool {
        // Not taken apart: it holds the picture.
        if address
            .get(..5)
            .is_some_and(|start| start.eq_ignore_ascii_case("data:"))
        {
            return true;
        }
        let Ok(url) = url::Url::parse(address) else {
            return false;
        };
        match url.scheme() {
            "https" | "http" => self.loaded && !self.missing.contains(url.as_str()),
            _ => false,
        }
    }
}

fn find(doc: &BaseDocument, pictures: &Pictures) -> Found {
    let mut found = Found::default();
    fill_page(doc, &mut found.marks);
    find_tabs(doc, doc.root_element().id, &mut 0, &mut found.tabs);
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
            if let Some(text) = instead(doc, id, display, pictures) {
                found.texts.push(text);
                found.marks.push(Mark::new(id, "nimbra-hidden"));
                continue;
            }
            if let Some(rules) = gives_way(doc, id) {
                found.marks.push(Mark::style(doc, id, &rules));
            }
            if display.outside() == DisplayOutside::Block && centred_by_link(doc, id) {
                found.marks.push(Mark::new(id, "nimbra-centred"));
            }
            continue;
        }
        if display.inside() == DisplayInside::Table {
            share_borders(doc, id, &rows(doc, id), &mut found.marks);
        }
        if node.data.is_element_with_tag_name(&local_name!("br")) {
            if clears(doc, id) {
                found.marks.push(Mark::new(id, "nimbra-clear"));
            }
            continue;
        }
        if display == Display::Inline
            && let Some(rules) = button(doc, id)
        {
            found.marks.push(Mark::style(doc, id, &rules));
        }
        if display.outside() == DisplayOutside::TableCaption {
            found.marks.push(Mark::new(id, "nimbra-block"));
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

/// The lines of a cell, or of another box: top, right, bottom and left, in points.
pub(super) fn lines(doc: &BaseDocument, cell: NodeId) -> [f32; 4] {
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

/// The width in points the email asks for `id`.
fn width_of(doc: &BaseDocument, id: NodeId) -> Option<f32> {
    let style = doc.get_node(id)?.primary_styles()?;
    match &style.get_position().width {
        Size::LengthPercentage(width) => Some(width.0.to_length()?.px()),
        _ => None,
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
        let lacks = match shown.outside() {
            DisplayOutside::TableCaption if display.inside() == DisplayInside::Table => {
                Some(Lacks::Title(columns(doc, id)))
            }
            _ => lacks(doc, child, shown, display),
        };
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

/// How many columns the table `id` has.
fn columns(doc: &BaseDocument, id: NodeId) -> usize {
    let over = |&cell: &NodeId| {
        doc.get_node(cell)
            .and_then(|cell| cell.attr(local_name!("colspan")))
            .and_then(|over| over.parse().ok())
            .unwrap_or(1)
    };
    let rows = rows(doc, id);
    let most = rows.iter().map(|row| row.iter().map(over).sum()).max();
    most.unwrap_or(1).clamp(1, 1000)
}

/// Has the page take the picture behind its body, which covers all of it.
fn fill_page(doc: &BaseDocument, marks: &mut Vec<Mark>) {
    let root = doc.root_element();
    let body = root.children.iter().filter_map(|&id| doc.get_node(id));
    let Some(body) = body
        .into_iter()
        .find(|node| node.data.is_element_with_tag_name(&local_name!("body")))
    else {
        return;
    };
    let (Some(behind), Some(style)) = (root.primary_styles(), body.primary_styles()) else {
        return;
    };
    let has_picture = |style: &ComputedValues| {
        let pictures = &style.get_background().background_image.0;
        pictures.iter().any(|image| !matches!(image, Image::None))
    };
    let colour = &behind.get_background().background_color;
    let is_clear = colour
        .as_absolute()
        .is_some_and(|colour| colour.is_transparent());
    if !has_picture(&style) || has_picture(&behind) || !is_clear {
        return;
    }
    let of_body: String = [
        LonghandId::BackgroundColor,
        LonghandId::BackgroundImage,
        LonghandId::BackgroundRepeat,
        LonghandId::BackgroundPositionX,
        LonghandId::BackgroundPositionY,
        LonghandId::BackgroundSize,
    ]
    .into_iter()
    .map(|property| {
        let value = style.computed_value_to_string(PropertyDeclarationId::Longhand(property));
        format!("{}:{value}!important;", property.name())
    })
    .collect();
    marks.push(Mark::style(doc, root.id, &of_body));
    marks.push(Mark::style(doc, body.id, "background:none!important"));
}

/// Finds the texts in `id` that keep their spaces and have tabs, each to be spaces up to the
/// next eighth letter. `at` is how far in its line the text so far goes.
fn find_tabs(doc: &BaseDocument, id: NodeId, at: &mut usize, tabs: &mut Vec<(NodeId, String)>) {
    const STOP: usize = 8;
    let Some(node) = doc.get_node(id) else {
        return;
    };
    if let NodeData::Text(text) = &node.data {
        let text = &text.content;
        let keeps_spaces = || {
            let above = node.parent.and_then(|id| doc.get_node(id))?;
            let collapse = above.primary_styles()?.clone_white_space_collapse();
            Some(collapse != WhiteSpaceCollapse::Collapse)
        };
        let has_tabs = text.contains('\t') && keeps_spaces() == Some(true);
        let mut spaced = String::new();
        for letter in text.chars() {
            let wide = match letter {
                '\t' => STOP - *at % STOP,
                _ => 1,
            };
            *at = if letter == '\n' { 0 } else { *at + wide };
            match letter {
                '\t' if has_tabs => spaced.extend(std::iter::repeat_n(' ', wide)),
                _ if has_tabs => spaced.push(letter),
                _ => {}
            }
        }
        if has_tabs {
            tabs.push((id, spaced));
        }
        return;
    }
    let Some(display) = display_of(doc, id).filter(|display| !display.is_none()) else {
        return;
    };
    let starts_line =
        display != Display::Inline || node.data.is_element_with_tag_name(&local_name!("br"));
    if starts_line {
        *at = 0;
    }
    for &child in &node.children {
        find_tabs(doc, child, at, tabs);
    }
    if starts_line {
        *at = 0;
    }
}

/// The text to show instead of the picture `id`, when it is not to come.
fn instead(
    doc: &BaseDocument,
    id: NodeId,
    display: Display,
    pictures: &Pictures,
) -> Option<Instead> {
    let node = doc.get_node(id)?;
    let text = node.attr(local_name!("alt"))?.trim();
    let address = node.attr(local_name!("src")).unwrap_or_default().trim();
    if text.is_empty() || pictures.come(address) {
        return None;
    }
    let style = node.primary_styles()?;
    let is_set = |size: &Size| matches!(size, Size::LengthPercentage(_));
    let position = style.get_position();
    let (is_wide, is_tall) = (is_set(&position.width), is_set(&position.height));
    // `width` and `height` give the shape where the style leaves the height to the picture.
    let side = |name| node.attr(name)?.trim().parse::<f32>().ok();
    let shape = side(local_name!("width"))
        .zip(side(local_name!("height")))
        .filter(|(width, height)| !is_tall && is_wide && *width > 0. && *height > 0.);
    let mut rules = "all:unset!important;".to_string();
    rules += match display.outside() {
        DisplayOutside::Block => "display:block!important;",
        _ if is_wide || is_tall => "display:inline-block!important;",
        _ => "display:inline!important;",
    };
    if let Some((width, height)) = shape {
        rules += &format!("aspect-ratio:{width}/{height}!important;");
    }
    if is_wide && (is_tall || shape.is_some()) {
        rules += "overflow:clip!important;outline:1px solid rgba(128,128,128,.35)!important;\
                  outline-offset:-1px!important;";
    }
    // Its place, its colours and the letters an email gives it.
    use LonghandId::*;
    for property in [
        Width,
        Height,
        MaxWidth,
        MaxHeight,
        BoxSizing,
        MarginTop,
        MarginRight,
        MarginBottom,
        MarginLeft,
        PaddingTop,
        PaddingRight,
        PaddingBottom,
        PaddingLeft,
        BackgroundColor,
        Color,
        FontFamily,
        FontSize,
        FontStyle,
        FontWeight,
        LineHeight,
        TextAlign,
        Float,
    ] {
        rules += &lines::rule(&style, property);
    }
    if display.outside() == DisplayOutside::Block {
        if !is_wide {
            rules += "width:fit-content!important;";
        }
        if centred_by_link(doc, id) {
            rules += "margin-left:auto!important;margin-right:auto!important;";
        }
    }
    Some(Instead {
        image: id,
        text: text.to_string(),
        rules,
    })
}

/// The rules that let the block picture `id`, of a set width and no wider than its column
/// (`max-width: 100%`), be narrowed by it: the column is not held open by it then.
fn gives_way(doc: &BaseDocument, id: NodeId) -> Option<String> {
    let node = doc.get_node(id)?;
    let style = node.primary_styles()?;
    if style.clone_display().outside() != DisplayOutside::Block {
        return None;
    }
    let MaxSize::LengthPercentage(most) = &style.get_position().max_width else {
        return None;
    };
    let share = most.0.to_percentage()?.0 * 100.;
    let width = width_of(doc, id)?;
    Some(format!(
        "width:min({width}px,{share}%)!important;max-width:{width}px!important"
    ))
}

/// Whether the line break `id` is to go under a picture or a box at the side of its text
/// (`<br clear="all">`).
fn clears(doc: &BaseDocument, id: NodeId) -> bool {
    let Some(node) = doc.get_node(id) else {
        return false;
    };
    if node.attr(local_name!("clear")).is_none() {
        return false;
    }
    let Some(above) = node.parent.and_then(|id| doc.get_node(id)) else {
        return false;
    };
    let before = above.children.iter().take_while(|&&child| child != id);
    before
        .filter_map(|&child| doc.get_node(child)?.primary_styles())
        .any(|style| style.clone_float().is_floating())
}

/// The rules that have Blitz draw the box of `id`, a few words in a line with padding, a
/// border or a picture behind them: a box of its own in the line, which takes no more of its
/// height than the words do.
fn button(doc: &BaseDocument, id: NodeId) -> Option<String> {
    let node = doc.get_node(id)?;
    let style = node.primary_styles()?;
    let [top, right, bottom, left] = lines(doc, id);
    let padding = style.get_padding();
    let side = |side: &NonNegativeLengthPercentage| side.0.to_length().map_or(0., |l| l.px());
    let (above, below) = (
        top + side(&padding.padding_top),
        bottom + side(&padding.padding_bottom),
    );
    let beside = left + right + side(&padding.padding_left) + side(&padding.padding_right);
    let pictures = &style.get_background().background_image.0;
    let has_box = above + below + beside > 0.;
    let is_drawn = has_box
        || style.clone_opacity() < 1.
        || pictures.iter().any(|image| !matches!(image, Image::None));
    if !is_drawn || !is_words(doc, id) {
        return None;
    }
    // Over several lines it is a part of each, which one box cannot be.
    let rects = doc.inline_fragment_rects(id)?;
    let mut lines = rects.map(|rect| rect.y as i64).collect::<Vec<_>>();
    lines.dedup();
    if lines.len() != 1 {
        return None;
    }
    Some(format!(
        "display:inline-block!important;line-height:normal!important;text-indent:0!important;\
         margin-top:{}px!important;margin-bottom:{}px!important",
        -above, -below
    ))
}

/// Whether there is only text in `id`, and some.
fn is_words(doc: &BaseDocument, id: NodeId) -> bool {
    let (mut stack, mut some) = (vec![id], false);
    while let Some(node) = stack.pop().and_then(|id| doc.get_node(id)) {
        if let NodeData::Text(text) = &node.data {
            some |= !text.content.trim().is_empty();
            continue;
        }
        if display_of(doc, node.id) != Some(Display::Inline)
            || ["img", "br"].iter().any(|name| {
                node.element_data()
                    .is_some_and(|element| &*element.name.local == *name)
            })
        {
            return false;
        }
        stack.extend(node.children.iter().copied());
    }
    some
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
    fn columns_narrow_down_to_what_is_in_them() {
        let page = "<body style=\"margin:0\"><table width=\"100%\" cellspacing=\"0\" cellpadding=\"0\">\
             <tr><td style=\"padding:0 20px\"><table width=\"100%\" cellspacing=\"0\" cellpadding=\"0\">\
             <tr><td id=\"a\" style=\"width:200px\"><a style=\"display:inline-block;width:200px\">Go</a>\
             </td><td id=\"b\" width=\"360\"></td></tr></table></td></tr></table></body>";
        let mut doc = laid_out(page, 400.);
        let (a, b) = (place(doc.page(), "a"), place(doc.page(), "b"));
        assert_eq!((a.0, a.2, b.2), (20., 200., 160.));
        doc.place(800., None);
        doc.settle();
        // In the same shares as they were asked for.
        assert_eq!(
            place(doc.page(), "b").2.round(),
            (760_f32 * 360. / 560.).round()
        );
        doc.place(600., None);
        doc.settle();
        let (a, b) = (place(doc.page(), "a"), place(doc.page(), "b"));
        assert_eq!((a.2, b.2), (200., 360.), "as it was sent");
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

    #[test]
    fn a_button_in_a_line_has_its_box_and_leaves_the_line_its_height() {
        let doc = laid_out(
            "<body style=\"margin:0;font:14px/20px Arial\"><p id=\"p\" style=\"margin:0\">Press \
             <a id=\"a\" style=\"padding:8px 20px;border:2px solid #024\">Open</a> now</p></body>",
            400.,
        );
        let (p, a) = (place(doc.page(), "p"), place(doc.page(), "a"));
        assert_eq!(p.3, 20.);
        assert!(a.2 > 44. && a.3 > 30. && a.1 < p.1, "{p:?} {a:?}");
    }

    #[test]
    fn a_picture_that_is_not_shown_has_its_text_in_its_place() {
        let doc = laid_out(
            "<body style=\"margin:0;font:14px/20px Arial\"><img alt=\"A banner\" width=\"200\" \
             height=\"60\" style=\"display:block\" src=\"https://example.com/b.png\">\
             <p id=\"p\" style=\"margin:0\">After</p></body>",
            400.,
        );
        assert_eq!(place(doc.page(), "p").1, 60.);
        let text = doc.page().root_element().text_content();
        assert!(text.contains("A banner"), "{text}");
    }

    #[test]
    fn tabs_go_to_the_next_eighth_letter_where_spaces_are_kept() {
        let doc = laid_out(
            "<body><pre id=\"a\">Name\tQty\nWatermelon\t1</pre><p id=\"b\">One\ttwo</p></body>",
            400.,
        );
        let text = |id| {
            let node = doc.page().get_element_by_id(id).unwrap();
            doc.page().get_node(node).unwrap().text_content()
        };
        assert_eq!(text("a"), "Name    Qty\nWatermelon      1");
        assert_eq!(text("b"), "One\ttwo");
    }

    #[test]
    fn a_table_s_title_is_over_its_columns_and_no_wider() {
        let doc = laid_out(
            "<body style=\"margin:0;font:14px/20px Arial\"><table id=\"t\" cellspacing=\"0\" \
             cellpadding=\"0\"><caption id=\"c\">Your order in short</caption>\
             <tr><td id=\"a\">Item</td><td>12</td></tr></table></body>",
            400.,
        );
        let [t, c, a] = ["t", "c", "a"].map(|id| place(doc.page(), id));
        assert!(c.3 >= 40. && a.1 >= c.1 + c.3, "{c:?} {a:?}");
        assert!(t.2 < 60., "{t:?}");
    }

    #[test]
    fn a_cell_over_columns_and_a_tall_one_leave_the_others_their_place() {
        let doc = laid_out(
            "<body style=\"margin:0;font:14px/20px Arial\"><table width=\"100%\" cellspacing=\"0\" \
             cellpadding=\"0\"><tr><td colspan=\"3\">Hello</td></tr><tr><td width=\"20\"></td>\
             <td id=\"a\" height=\"10\">One<br>Two</td><td width=\"20\"></td></tr>\
             <tr><td></td><td id=\"b\">Three</td></tr></table></body>",
            400.,
        );
        let (a, b) = (place(doc.page(), "a"), place(doc.page(), "b"));
        assert_eq!((a.0, a.2, a.3), (20., 360., 40.));
        assert_eq!(b.1, a.1 + a.3);
    }
}

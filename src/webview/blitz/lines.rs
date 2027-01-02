//! What an email's lines of text need of its page (see `mend`, which does it): boxes in a
//! line around blocks, underlines over several boxes, hyphens and markers.
//!
//! - **Blocks in a link or a `span`**: a browser splits it in two around them, its padding
//!   and its border with it, and what stands beside it stays in its lines (CSS 2.2, 9.2.1.1).
//!   Blitz makes one wide block of it.
//! - **Underlines and lines through** go to all the blocks in what has them (CSS Text
//!   Decoration 3, 2); Blitz draws those of the lines' own box alone, which leaves a link
//!   around a block without its own.
//! - **Hyphens** where a line ends on a soft one (`&shy;`).
//! - **Markers inside a list's item** that starts with a block: on a line of their own.

use std::rc::Rc;

use super::mend;
use blitz_dom::{BaseDocument, CopyStyleGetters as _, NodeData, NodeId};
use style::computed_values::list_style_position::T as ListStylePosition;
use style::properties::{ComputedValues, LonghandId, PropertyDeclarationId};
use style::values::computed::{Display, Image};
use style::values::specified::TextDecorationLine as Line;
use style::values::specified::box_::{DisplayInside, DisplayOutside};

/// The name of the boxes put in a page.
pub(super) const BOX: &str = "nimbra-box";
/// The attribute of what was split: its box is its parts'.
pub(super) const SPLIT: &str = "nimbra-split";

#[derive(Default)]
pub(super) struct Lines {
    /// Neighbours to be in a box of their line, and its style.
    pub(super) held: Vec<(Vec<NodeId>, String)>,
    /// What needs more of a style.
    pub(super) styled: Vec<(NodeId, String)>,
    /// What is split around its blocks.
    pub(super) split: Vec<NodeId>,
    /// The blocks a list's marker goes above.
    pub(super) after_marker: Vec<NodeId>,
    /// Texts with the hyphens their lines end on.
    pub(super) hyphened: Vec<(NodeId, String)>,
}

impl Lines {
    pub(super) fn is_empty(&self) -> bool {
        self.held.is_empty()
            && self.styled.is_empty()
            && self.split.is_empty()
            && self.after_marker.is_empty()
            && self.hyphened.is_empty()
    }

    pub(super) fn find(doc: &BaseDocument) -> Self {
        let mut found = Self::default();
        // Each with the line that what it is in draws under (or through) its text.
        let mut stack: Vec<(NodeId, Option<Rc<str>>)> = vec![(doc.root_element().id, None)];
        while let Some((id, above)) = stack.pop() {
            let Some(node) = doc.get_node(id) else {
                continue;
            };
            let Some(style) = node.primary_styles() else {
                continue;
            };
            let display = style.clone_display();
            if display.is_none() || is(doc, id, "img") || is(doc, id, "br") {
                continue;
            }
            let was_split = node.attr(SPLIT.into()).is_some();
            let is_inline = display == Display::Inline;
            // Nothing goes into what stands by itself.
            let above = above.filter(|_| {
                is_in_flow(&style)
                    && (display.outside() != DisplayOutside::Inline
                        || display.inside() == DisplayInside::Flow)
            });
            let own = (!display.is_contents() || was_split)
                .then(|| decoration(&style))
                .flatten();
            let drawn = own.clone().map(Rc::from).or_else(|| above.clone());

            if let (Some(line), None) = (&above, &own)
                && !is_inline
                && node.flags.is_inline_root()
            {
                found.styled.push((id, line_for(&style, line)));
            }
            if is(doc, id, "details") {
                let bare = node.children.iter().filter(|&&child| is_text(doc, child));
                found
                    .held
                    .extend(bare.map(|&text| (vec![text], String::new())));
            } else if !display.is_contents() {
                found.around_blocks(doc, id, &style, drawn.as_deref());
            }
            if let Some(first) = below_marker(doc, id, &style) {
                found.after_marker.push(first);
            }
            stack.extend(node.children.iter().map(|&child| (child, drawn.clone())));
        }
        found.hyphened = hyphens(doc);
        found
    }

    /// Sees to what stands beside the blocks in `id`.
    fn around_blocks(
        &mut self,
        doc: &BaseDocument,
        id: NodeId,
        style: &ComputedValues,
        drawn: Option<&str>,
    ) {
        let Some(node) = doc.get_node(id) else {
            return;
        };
        let display = style.clone_display();
        let flows = matches!(
            display.inside(),
            DisplayInside::Flow | DisplayInside::FlowRoot | DisplayInside::TableCell
        );
        if !flows || !node.children.iter().any(|&child| is_block(doc, child)) {
            return;
        }
        let is_inline = display == Display::Inline;
        let parts: Vec<&[NodeId]> = node
            .children
            .split(|&child| is_block(doc, child))
            .collect::<Vec<_>>();
        let last = parts.len() - 1;
        let shown = |part: &[NodeId]| part.iter().any(|&child| is_shown(doc, child));
        let splits = is_inline
            && (has_box(doc, id, style)
                || (shown(parts[0]) && has_beside(doc, id, false))
                || (shown(parts[last]) && has_beside(doc, id, true)));
        if splits {
            self.split.push(id);
        }
        for (at, part) in parts.iter().enumerate() {
            let is_held = |&&child: &&NodeId| !is(doc, child, BOX) && is_shown(doc, child);
            if !part.iter().any(|child| is_held(&child)) {
                continue;
            }
            let mut rules = String::new();
            if splits {
                rules += &edges(style, at == 0, at == last);
            }
            rules += &drawn.map_or_else(String::new, |line| line_for(style, line));
            if !rules.is_empty() {
                let rules = format!("all:unset!important;{rules}");
                self.held.push((part.to_vec(), rules));
            }
        }
    }
}

fn is(doc: &BaseDocument, id: NodeId, name: &str) -> bool {
    doc.get_node(id)
        .and_then(|node| node.element_data())
        .is_some_and(|element| &*element.name.local == name)
}

/// Whether `id` is a text with more than spaces in it.
fn is_text(doc: &BaseDocument, id: NodeId) -> bool {
    doc.get_node(id).is_some_and(
        |node| matches!(&node.data, NodeData::Text(text) if !text.content.trim().is_empty()),
    )
}

fn is_in_flow(style: &ComputedValues) -> bool {
    !style.clone_float().is_floating() && !style.clone_position().is_absolutely_positioned()
}

fn is_block(doc: &BaseDocument, id: NodeId) -> bool {
    doc.get_node(id)
        .and_then(|node| node.primary_styles())
        .is_some_and(|style| {
            style.clone_display().outside() == DisplayOutside::Block && is_in_flow(&style)
        })
}

/// Whether there is something of `id` in a line.
fn is_shown(doc: &BaseDocument, id: NodeId) -> bool {
    is_text(doc, id)
        || doc
            .get_node(id)
            .and_then(|node| node.primary_styles())
            .is_some_and(|style| {
                style.clone_display().outside() == DisplayOutside::Inline && is_in_flow(&style)
            })
}

/// Whether something is in the line of `id` right before or `after` it.
fn has_beside(doc: &BaseDocument, id: NodeId, after: bool) -> bool {
    let Some(above) = doc
        .get_node(id)
        .and_then(|node| node.parent)
        .and_then(|id| doc.get_node(id))
    else {
        return false;
    };
    let Some(at) = above.children.iter().position(|&child| child == id) else {
        return false;
    };
    let counts = |child: &NodeId| is_shown(doc, *child) || is_block(doc, *child);
    let beside = if after {
        above.children[at + 1..].iter().copied().find(counts)
    } else {
        above.children[..at].iter().rev().copied().find(counts)
    };
    beside.is_some_and(|beside| is_shown(doc, beside) && !is(doc, beside, "br"))
}

/// Whether `id`, of `style`, draws a box around its text.
fn has_box(doc: &BaseDocument, id: NodeId, style: &ComputedValues) -> bool {
    let padding = style.get_padding();
    let background = style.get_background();
    [
        &padding.padding_top,
        &padding.padding_right,
        &padding.padding_bottom,
        &padding.padding_left,
    ]
    .iter()
    .any(|side| side.0.to_length().is_some_and(|side| side.px() > 0.))
        || mend::lines(doc, id).iter().any(|line| *line > 0.)
        || background
            .background_image
            .0
            .iter()
            .any(|image| !matches!(image, Image::None))
        || !background
            .background_color
            .as_absolute()
            .is_some_and(|colour| colour.is_transparent())
}

fn value(style: &ComputedValues, property: LonghandId) -> String {
    style.computed_value_to_string(PropertyDeclarationId::Longhand(property))
}

/// What `style` has for `property`, as a rule of its own.
pub(super) fn rule(style: &ComputedValues, property: LonghandId) -> String {
    format!("{}:{}!important;", property.name(), value(style, property))
}

/// The box of `style`, for a part of it: it has its left side when it is the `first`, its
/// right one when it is the `last`.
fn edges(style: &ComputedValues, first: bool, last: bool) -> String {
    use LonghandId::*;
    let mut of_part = vec![
        BackgroundColor,
        BackgroundImage,
        BackgroundRepeat,
        BackgroundSize,
        PaddingTop,
        PaddingBottom,
        BorderTopWidth,
        BorderTopStyle,
        BorderTopColor,
        BorderBottomWidth,
        BorderBottomStyle,
        BorderBottomColor,
    ];
    if first {
        of_part.extend([
            PaddingLeft,
            BorderLeftWidth,
            BorderLeftStyle,
            BorderLeftColor,
            BorderTopLeftRadius,
            BorderBottomLeftRadius,
        ]);
    }
    if last {
        of_part.extend([
            PaddingRight,
            BorderRightWidth,
            BorderRightStyle,
            BorderRightColor,
            BorderTopRightRadius,
            BorderBottomRightRadius,
        ]);
    }
    of_part
        .into_iter()
        .map(|property| rule(style, property))
        .collect()
}

/// The line `style` has under or through its text.
fn decoration(style: &ComputedValues) -> Option<String> {
    use LonghandId::*;
    let line = style.get_text().text_decoration_line;
    let drawn = Line::UNDERLINE | Line::OVERLINE | Line::LINE_THROUGH;
    if !line.intersects(drawn) {
        return None;
    }
    let colour = match style.get_text().text_decoration_color.as_absolute() {
        Some(_) => value(style, TextDecorationColor),
        None => value(style, Color),
    };
    Some(format!(
        "{}{}{}text-decoration-color:{colour}!important;",
        rule(style, TextDecorationLine),
        rule(style, TextDecorationStyle),
        rule(style, TextDecorationThickness),
    ))
}

/// `line` for a text of `style`: as its own colour where it is, which the app may darken.
fn line_for(style: &ComputedValues, line: &str) -> String {
    let own = format!(
        "text-decoration-color:{}!important;",
        value(style, LonghandId::Color)
    );
    line.replace(&own, "text-decoration-color:currentcolor!important;")
}

/// The block that the list item `id` starts with, when its marker is in its lines.
fn below_marker(doc: &BaseDocument, id: NodeId, style: &ComputedValues) -> Option<NodeId> {
    if !style.clone_display().is_list_item()
        || style.clone_list_style_position() != ListStylePosition::Inside
        || value(style, LonghandId::ListStyleType) == "none"
    {
        return None;
    }
    let node = doc.get_node(id)?;
    let mut children = node.children.iter().copied();
    let first = children.find(|&child| is_shown(doc, child) || is_block(doc, child))?;
    is_block(doc, first).then_some(first)
}

/// The texts whose lines end on a soft hyphen, with the hyphen it then is.
fn hyphens(doc: &BaseDocument) -> Vec<(NodeId, String)> {
    const SOFT: char = '\u{ad}';
    // The texts that have some, by the lines they are in.
    let mut by_root: Vec<(NodeId, Vec<NodeId>)> = Vec::new();
    let mut stack = vec![doc.root_element().id];
    while let Some(node) = stack.pop().and_then(|id| doc.get_node(id)) {
        if let NodeData::Text(text) = &node.data {
            if text.content.contains(SOFT)
                && let Some(root) = node.inline_root_ancestor()
            {
                match by_root.iter_mut().find(|(id, _)| *id == root.id) {
                    Some((_, texts)) => texts.push(node.id),
                    None => by_root.push((root.id, vec![node.id])),
                }
            }
            continue;
        }
        let shown = node
            .primary_styles()
            .is_none_or(|style| !style.clone_display().is_none());
        if shown {
            stack.extend(node.children.iter().rev().copied());
        }
    }

    let scale = doc.viewport().scale();
    let mut hyphened = Vec::new();
    for (root, texts) in by_root {
        let Some(root) = doc.get_node(root) else {
            continue;
        };
        let Some(lines) = root
            .element_data()
            .and_then(|element| element.inline_layout_data.as_ref())
        else {
            continue;
        };
        let of = |text: NodeId| match doc.get_node(text).map(|node| &node.data) {
            Some(NodeData::Text(text)) => text.content.as_str(),
            _ => "",
        };
        let count = |text: &str| text.matches(SOFT).count();
        if count(&lines.text) != texts.iter().map(|&text| count(of(text))).sum::<usize>() {
            continue;
        }
        let room = root.final_layout().content_box_width() * scale;
        // Which of them, from the first in these lines, are at an end that has room for it.
        let ends: Vec<usize> = lines
            .layout
            .lines()
            .filter_map(|line| {
                let range = line.text_range();
                let text = lines.text.get(range.clone())?;
                // About as wide as a hyphen: a third of the letters' size.
                let wide = line.metrics().line_height * 0.25;
                let fits = line.metrics().advance + wide <= room;
                (fits && range.end < lines.text.len() && text.ends_with(SOFT))
                    .then(|| count(&lines.text[..range.end]) - 1)
            })
            .collect();
        let mut seen = 0;
        for id in texts {
            let (text, mut changed) = (of(id), false);
            let with: String = text
                .chars()
                .map(|letter| {
                    if letter != SOFT {
                        return letter;
                    }
                    seen += 1;
                    if ends.contains(&(seen - 1)) {
                        changed = true;
                        '-'
                    } else {
                        letter
                    }
                })
                .collect();
            if changed {
                hyphened.push((id, with));
            }
        }
    }
    hyphened
}

#[cfg(test)]
mod tests {
    use blitz_dom::BaseDocument;

    fn laid_out(html: &str, width: f32) -> super::super::doc::EmailDoc {
        let html = format!(
            "<body style=\"margin:0;font:14px/20px Arial\"><style>p{{margin:0}}</style>{html}</body>"
        );
        super::super::doc::laid_out_for_tests(&html, width)
    }

    /// Where the element `id` is laid out: left, top, width and height.
    fn place(doc: &BaseDocument, id: &str) -> [f32; 4] {
        let node = doc.get_element_by_id(id).unwrap();
        let rect = doc.get_client_bounding_rect(node).unwrap();
        [rect.x, rect.y, rect.width, rect.height].map(|side| side as f32)
    }

    fn line(doc: &BaseDocument, id: &str) -> String {
        let node = doc.get_element_by_id(id).unwrap();
        let style = doc.get_node(node).unwrap().primary_styles().unwrap();
        super::value(&style, super::LonghandId::TextDecorationLine)
    }

    #[test]
    fn a_link_around_a_block_is_split_and_what_is_beside_it_stays_in_line() {
        let html = "<div id=\"t\">Before <a href=\"https://example.com\" style=\"padding:4px\">link \
                    <p id=\"b\">a block</p> end</a> after</div><p id=\"c\">After</p>";
        let mut doc = laid_out(html, 400.);
        assert_eq!(place(doc.page(), "b"), [0., 20., 400., 20.]);
        assert_eq!(place(doc.page(), "c")[1], 60.);
        assert_eq!(line(doc.page(), "b"), "underline");
        // And is as it was before it is laid out again.
        doc.place(300., None);
        doc.settle();
        assert_eq!(place(doc.page(), "c")[1], 60.);
        let boxes = doc.page().query_selector_all(super::BOX).unwrap();
        assert_eq!(boxes.len(), 2);
        // Its line has the link's colour, whatever that is changed to for the dark theme.
        let style = doc
            .page()
            .get_node(boxes[0])
            .unwrap()
            .primary_styles()
            .unwrap();
        let colour = &style.get_text().text_decoration_color;
        assert!(colour.as_absolute().is_none(), "{colour:?}");
    }

    #[test]
    fn a_line_goes_to_the_blocks_in_a_link_but_not_to_a_button_in_it() {
        let doc = laid_out(
            "<a href=\"https://example.com\"><table><tr><td><p id=\"a\">One</p>\
             <span id=\"b\" style=\"display:inline-block\"><p id=\"d\">Two</p></span></td></tr></table></a>\
             <a style=\"text-decoration:none\" href=\"https://example.com\"><p id=\"c\">Three</p></a>",
            400.,
        );
        let of = |id| line(doc.page(), id);
        assert_eq!(
            [of("a"), of("b"), of("d"), of("c")],
            ["underline", "none", "none", "none"]
        );
    }

    #[test]
    fn a_line_that_ends_on_a_soft_hyphen_shows_it() {
        let mut doc = laid_out(
            "<div id=\"a\">Extra&shy;ordinary&shy;ly long inter&shy;national words</div>",
            90.,
        );
        let text = |doc: &BaseDocument| {
            let node = doc.get_element_by_id("a").unwrap();
            doc.get_node(node).unwrap().text_content()
        };
        assert_eq!(
            text(doc.page()),
            "Extra\u{ad}ordinary-ly long inter-national words"
        );
        doc.place(600., None);
        doc.settle();
        assert!(!text(doc.page()).contains('-'));
    }

    #[test]
    fn a_marker_in_an_item_s_lines_is_above_the_block_it_starts_with() {
        let doc = laid_out(
            "<ul style=\"list-style-position:inside;padding:0;margin:0\"><li><p id=\"a\">Block</p></li>\
             <li id=\"b\">Plain</li></ul>",
            400.,
        );
        assert_eq!(place(doc.page(), "a")[1], 20.);
        assert_eq!(place(doc.page(), "b")[1], 40.);
    }

    #[test]
    fn closed_details_show_their_summary_alone() {
        let doc = laid_out(
            "<details><summary>More</summary>Hidden <b>too</b></details>\
             <details open><summary>Open</summary>Shown</details><p id=\"a\">After</p>",
            400.,
        );
        assert_eq!(place(doc.page(), "a")[1], 60.);
    }

    #[test]
    fn a_block_in_a_line_stands_on_its_last_line() {
        let doc = laid_out(
            "<div style=\"display:inline-block\"><p>One</p><p>Two</p></div> \
             <span id=\"a\" style=\"display:inline-block\">Side</span>",
            400.,
        );
        assert_eq!(place(doc.page(), "a")[1], 20.);
    }

    #[test]
    fn a_rule_for_a_language_is_for_it_alone() {
        let doc = laid_out(
            "<style>:lang(de){padding-left:9px}</style><div lang=\"de-CH\"><p id=\"a\">Rot</p></div>\
             <p id=\"b\" lang=\"den\">Schwarz</p>",
            400.,
        );
        let left = |id| {
            let node = doc.page().get_element_by_id(id).unwrap();
            doc.page()
                .get_node(node)
                .unwrap()
                .final_layout()
                .padding
                .left
        };
        assert_eq!((left("a"), left("b")), (9., 0.));
    }
}

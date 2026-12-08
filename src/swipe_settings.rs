//! Settings › General › Swipe Actions: what two fingers across a row of the message list
//! do (`swipe.rs`). Built from the window's own rows and choices; there is no Figma frame
//! for it yet.

use super::*;
use crate::swipe::{SwipeAction, Swipes};

impl SettingsWindow {
    pub(super) fn swipe_settings(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let swipes = self.owner.read(cx).swipes;
        let names = SwipeAction::ALL.map(SwipeAction::name);
        let place = |action: SwipeAction| {
            SwipeAction::ALL
                .iter()
                .position(|a| *a == action)
                .unwrap_or(0)
        };
        let pick = |change: fn(&mut Swipes, SwipeAction)| {
            move |this: &mut Self, i: usize, cx: &mut Context<Self>| {
                let mut next = swipes;
                change(&mut next, SwipeAction::ALL[i]);
                this.owner.update(cx, |n, cx| n.set_swipes(next, cx));
            }
        };
        let right = row(
            t,
            "Swipe right",
            "A full swipe runs it.",
            self.choice_with(
                t,
                "swipe-right",
                "Swipe right",
                &names,
                place(swipes.right),
                cx,
                pick(|s, a| s.right = a),
            ),
        );
        let left = row(
            t,
            "Swipe left",
            "The button beside the conversation.",
            self.choice_with(
                t,
                "swipe-left",
                "Swipe left",
                &names,
                place(swipes.left),
                cx,
                pick(|s, a| s.left = a),
            ),
        );
        let left_full = row(
            t,
            "Full swipe left",
            "The button at the edge. A full swipe runs it.",
            self.choice_with(
                t,
                "swipe-left-full",
                "Full swipe left",
                &names,
                place(swipes.left_full),
                cx,
                pick(|s, a| s.left_full = a),
            ),
        );
        group(t, Some("Swipe Actions"), vec![right, left, left_full])
    }
}

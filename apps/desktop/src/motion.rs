//! Shared transitions. Anything that opens, closes or changes layout animates.
//!
//! The owner of a piece of state keeps a [`Transition`] beside it and calls
//! [`Transition::start`] whenever the state flips. While the transition is
//! running, elements animate between the old and new values. Once it has
//! finished they render at rest, so an element that is rebuilt later (after
//! navigating away and back, say) never replays an old animation.

use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, AnyElement, ElementId, Pixels, SharedString, Styled, ease_out_quint,
    prelude::*,
};

/// How long layout transitions take.
pub const DURATION: Duration = Duration::from_millis(200);

/// Tracks when a piece of state last changed.
#[derive(Clone, Copy, Default)]
pub struct Transition {
    /// Gives each run its own animation id, so GPUI starts it afresh.
    generation: usize,
    started_at: Option<Instant>,
}

impl Transition {
    pub fn start(&mut self) {
        self.generation += 1;
        self.started_at = Some(Instant::now());
    }

    pub fn is_running(&self) -> bool {
        // A little slack: GPUI starts its clock at first paint, slightly after `start`.
        self.started_at
            .is_some_and(|started| started.elapsed() < DURATION + Duration::from_millis(50))
    }

    fn id(&self, id: impl Into<ElementId>) -> (SharedString, usize) {
        (SharedString::from(id.into().to_string()), self.generation)
    }
}

fn animation() -> Animation {
    Animation::new(DURATION).with_easing(ease_out_quint())
}

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// Animates an element's width from `from` to `to`.
pub fn width<E>(
    element: E,
    id: impl Into<ElementId>,
    transition: Transition,
    from: Pixels,
    to: Pixels,
) -> AnyElement
where
    E: Styled + IntoElement + 'static,
{
    if !transition.is_running() {
        return element.w(to).into_any_element();
    }
    let (from, to) = (f32::from(from), f32::from(to));
    element
        .with_animation(transition.id(id), animation(), move |el, t| {
            el.w(gpui::px(lerp(from, to, t)))
        })
        .into_any_element()
}

/// Fades an element in or out.
pub fn fade<E>(
    element: E,
    id: impl Into<ElementId>,
    transition: Transition,
    visible: bool,
) -> AnyElement
where
    E: Styled + IntoElement + 'static,
{
    let to = if visible { 1.0 } else { 0.0 };
    if !transition.is_running() {
        return element.opacity(to).into_any_element();
    }
    element
        .with_animation(transition.id(id), animation(), move |el, t| {
            el.opacity(lerp(1.0 - to, to, t))
        })
        .into_any_element()
}

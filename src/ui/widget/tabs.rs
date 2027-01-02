use super::{Focus, Glyph, Renderer, Theme, elevate, focus_ring, quad};
use crate::ui::theme::{MEDIUM, PILL, RADIUS, tokens};
use iced::{
    Animation, Color, Element, Event, Length, Point, Rectangle, Size,
    advanced::{
        Clipboard, Layout, Shell, Widget, layout, renderer,
        widget::{Id, Operation, Tree, tree},
    },
    animation::Easing,
    keyboard::{self, Key, key::Named},
    mouse, touch,
    widget::{row, text},
    window,
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
pub enum TabsKind {
    Navigation,
    Segments,
}

pub struct Tabs<'a, Message> {
    id: Id,
    kind: TabsKind,
    selected: Option<usize>,
    labels: Vec<&'a str>,
    children: Vec<Element<'a, Message>>,
    on_select: Box<dyn Fn(usize) -> Message + 'a>,
}
impl<'a, Message: 'a> Tabs<'a, Message> {
    pub fn new(
        id: Id,
        kind: TabsKind,
        selected: impl Into<Option<usize>>,
        items: impl IntoIterator<Item = (Option<Glyph>, &'a str)>,
        on_select: impl Fn(usize) -> Message + 'a,
    ) -> Self {
        let (labels, children) = items
            .into_iter()
            .map(|(glyph, label)| {
                let content = row![
                    glyph.map(|glyph| super::Icon::new(glyph, 17.0)),
                    text(label).size(14).font(MEDIUM)
                ]
                .spacing(8)
                .align_y(iced::Center);
                (label, content.into())
            })
            .unzip();
        Self {
            id,
            kind,
            selected: selected.into(),
            labels,
            children,
            on_select: Box::new(on_select),
        }
    }
    fn hit(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        layout
            .children()
            .position(|tab| cursor.is_over(tab.bounds()))
    }
}
struct State {
    focus: Focus,
    hovered: Option<usize>,
    pressed: Option<usize>,
    selected: Option<usize>,
    from: Option<Rectangle>,
    slide: Animation<bool>,
    now: Instant,
}
impl<Message> Widget<Message, Theme, Renderer> for Tabs<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            focus: Focus::default(),
            hovered: None,
            pressed: None,
            selected: self.selected,
            from: None,
            slide: Animation::new(true),
            now: Instant::now(),
        })
    }
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        const PAD: Size = Size::new(14.0, 8.0);
        let inset = match self.kind {
            TabsKind::Navigation => 0.0,
            TabsKind::Segments => 3.0,
        };
        let limits = limits.loose();
        let contents: Vec<_> = self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .map(|(child, tree)| child.as_widget_mut().layout(tree, renderer, &limits))
            .collect();
        let height = contents
            .iter()
            .map(|node| node.size().height)
            .fold(0.0, f32::max)
            + PAD.height * 2.0;
        let mut x = inset;
        let tabs = contents
            .into_iter()
            .map(|content| {
                let size = content.size();
                let tab = layout::Node::with_children(
                    Size::new(size.width + PAD.width * 2.0, height),
                    vec![content.move_to(Point::new(PAD.width, (height - size.height) / 2.0))],
                )
                .move_to(Point::new(x, inset));
                x += size.width + PAD.width * 2.0 + 2.0;
                tab
            })
            .collect();
        layout::Node::with_children(Size::new(x - 2.0 + inset, height + inset * 2.0), tabs)
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        operation.focusable(Some(&self.id), layout.bounds(), &mut state.focus);
        operation.container(Some(&self.id), layout.bounds());
        operation.traverse(&mut |operation| {
            for (label, tab) in self.labels.iter().zip(layout.children()) {
                operation.text(None, tab.bounds(), label);
            }
        });
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let hit = self.hit(layout, cursor);
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                state.focus.0 = false;
                state.pressed = hit;
                if hit.is_some() {
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                let pressed = state.pressed.take();
                if let Some(index) = hit.filter(|_| hit == pressed) {
                    shell.publish((self.on_select)(index));
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modifiers,
                ..
            }) if state.focus.0 && modifiers.is_empty() => {
                let last = self.children.len() - 1;
                let current = self.selected.unwrap_or_default();
                let target = match key {
                    _ if self.selected.is_none() && super::activates(&Key::Named(*key)) => Some(0),
                    Named::ArrowLeft | Named::ArrowUp => Some(current.saturating_sub(1)),
                    Named::ArrowRight | Named::ArrowDown => Some((current + 1).min(last)),
                    Named::Home => Some(0),
                    Named::End => Some(last),
                    Named::Enter | Named::Space => Some(current),
                    _ => None,
                };
                if let Some(index) = target {
                    if Some(index) != self.selected {
                        shell.publish((self.on_select)(index));
                    }
                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                if state.selected != self.selected {
                    state.from = state
                        .selected
                        .filter(|_| self.selected.is_some())
                        .and_then(|index| layout.children().nth(index))
                        .map(|tab| tab.bounds() - (layout.position() - Point::ORIGIN));
                    state.selected = self.selected;
                    state.slide = Animation::new(false)
                        .duration(Duration::from_millis(180))
                        .easing(Easing::EaseOutCubic)
                        .go(true, *now);
                }
                state.now = *now;
                if state.slide.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
        if state.hovered != hit {
            state.hovered = hit;
            shell.request_redraw();
        }
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let t = tokens(theme);
        let radius = match self.kind {
            TabsKind::Navigation => PILL,
            TabsKind::Segments => RADIUS,
        };
        if self.kind == TabsKind::Segments {
            quad(
                renderer,
                layout.bounds(),
                t.sunken,
                t.line,
                1.0,
                RADIUS + 3.0,
            );
        }
        if let Some(tab) = state
            .selected
            .and_then(|index| layout.children().nth(index))
        {
            let target = tab.bounds();
            let slide = state.slide.interpolate(0.0, 1.0, state.now);
            let origin = layout.position() - Point::ORIGIN;
            let marker = state.from.map_or(target, |from| {
                let from = from + origin;
                Rectangle {
                    x: from.x + (target.x - from.x) * slide,
                    width: from.width + (target.width - from.width) * slide,
                    ..target
                }
            });
            let radius = radius.min(marker.height / 2.0);
            match self.kind {
                TabsKind::Navigation => {
                    quad(renderer, marker, t.ink, Color::TRANSPARENT, 0.0, radius);
                }
                TabsKind::Segments => {
                    elevate(renderer, marker, radius, 0.4, t);
                    quad(renderer, marker, t.raised, t.line, 1.0, radius);
                }
            }
            if state.focus.0 {
                focus_ring(renderer, marker, radius, t);
            }
        } else if state.focus.0 {
            focus_ring(
                renderer,
                layout.bounds(),
                radius.min(layout.bounds().height / 2.0),
                t,
            );
        }
        for (index, ((child, tree), tab)) in self
            .children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .enumerate()
        {
            let selected = Some(index) == self.selected;
            let hovered = state.hovered == Some(index);
            if hovered && !selected {
                quad(
                    renderer,
                    tab.bounds(),
                    if state.pressed == Some(index) {
                        t.press
                    } else {
                        t.hover
                    },
                    Color::TRANSPARENT,
                    0.0,
                    radius.min(tab.bounds().height / 2.0),
                );
            }
            let text_color = match (selected, self.kind) {
                (true, TabsKind::Navigation) => t.ground,
                (true, TabsKind::Segments) => t.ink,
                _ if hovered => t.ink,
                _ => t.muted,
            };
            child.as_widget().draw(
                tree,
                renderer,
                theme,
                &renderer::Style { text_color },
                tab.child(0),
                cursor,
                viewport,
            );
        }
    }
    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if self.hit(layout, cursor).is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }
}
impl<'a, Message: 'a> From<Tabs<'a, Message>> for Element<'a, Message> {
    fn from(tabs: Tabs<'a, Message>) -> Self {
        Self::new(tabs)
    }
}

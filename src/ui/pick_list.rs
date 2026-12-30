use super::theme::popup_pick_list_menu_style;
use crate::*;

pub(super) struct AccessiblePickList<'a> {
    content: Element<'a, Message>,
    options: &'static [SettingsChoiceOption],
    keyboard_open: bool,
    highlighted: usize,
    menu_class: iced::widget::overlay::menu::StyleFn<'static, iced::Theme>,
}

#[derive(Default)]
struct AccessiblePickListState {
    menu: iced::widget::overlay::menu::State,
    hovered_option: Option<usize>,
}

impl<'a> AccessiblePickList<'a> {
    pub(super) fn new(
        content: impl Into<Element<'a, Message>>,
        options: &'static [SettingsChoiceOption],
        keyboard_open: bool,
        highlighted: usize,
    ) -> Self {
        Self {
            content: content.into(),
            options,
            keyboard_open,
            highlighted,
            menu_class: Box::new(popup_pick_list_menu_style),
        }
    }
}

impl iced::advanced::Widget<Message, iced::Theme, iced::Renderer> for AccessiblePickList<'_> {
    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        iced::advanced::widget::tree::Tag::of::<AccessiblePickListState>()
    }

    fn state(&self) -> iced::advanced::widget::tree::State {
        iced::advanced::widget::tree::State::new(AccessiblePickListState::default())
    }

    fn children(&self) -> Vec<iced::advanced::widget::Tree> {
        vec![iced::advanced::widget::Tree::new(self.content.as_widget())]
    }

    fn diff(&self, tree: &mut iced::advanced::widget::Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> iced::Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        renderer: &iced::Renderer,
        limits: &iced::advanced::layout::Limits,
    ) -> iced::advanced::layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        event: &iced::Event,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        viewport: &iced::Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &iced::advanced::widget::Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &iced::Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &iced::Rectangle,
        renderer: &iced::Renderer,
    ) -> iced::advanced::mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn operate(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &iced::Rectangle,
        translation: iced::Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        if self.keyboard_open {
            let state = tree.state.downcast_mut::<AccessiblePickListState>();
            state.hovered_option = Some(self.highlighted.min(self.options.len().saturating_sub(1)));
            let bounds = layout.bounds();
            let menu = iced::widget::overlay::menu::Menu::new(
                &mut state.menu,
                self.options,
                &mut state.hovered_option,
                |option| Message::ChooseSettingsChoice(option.change),
                None,
                &self.menu_class,
            )
            .width(bounds.width)
            .padding([4, 4])
            .text_size(11);
            Some(menu.overlay(
                layout.position() + translation,
                *viewport,
                bounds.height,
                Length::Shrink,
            ))
        } else {
            self.content.as_widget_mut().overlay(
                &mut tree.children[0],
                layout,
                renderer,
                viewport,
                translation,
            )
        }
    }
}

impl<'a> From<AccessiblePickList<'a>> for Element<'a, Message> {
    fn from(widget: AccessiblePickList<'a>) -> Self {
        Element::new(widget)
    }
}

use vello::{
    Scene,
    kurbo::{Affine, Stroke},
};

use crate::{
    Ui,
    components::{Brush, Component, ComponentData, ComponentId, ComponentTree, StrokeBrush},
    events::{Event, EventHandlerBranch},
    input::Inputs,
    simple_text::SimpleText,
};

pub struct Button {
    component: ComponentData,
    background: Brush,
    text_brush: Brush,
    font_size: f32,
    border: StrokeBrush,
    content: String,
    is_hovered: bool,
    is_clicked: bool,
}

impl Button {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            component: Default::default(),
            background: vello::peniko::color::parse_color("#b7d1e6")
                .unwrap()
                .to_alpha_color(),
            text_brush: vello::peniko::color::palette::css::BLACK,
            font_size: 18.0,
            border: vello::peniko::color::palette::css::BLACK,
            content: text.into(),
            is_hovered: false,
            is_clicked: false,
        }
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.content = text.into();
    }

    pub fn on_click<T, E: FnMut(&mut T, &mut Ui<T>, &Event) -> bool + 'static>(
        id: ComponentId<Self>,
        endpoint: E,
    ) -> EventHandlerBranch<T> {
        EventHandlerBranch::new(move |_, e| e == &Event::Click(id.as_dyn()), endpoint)
    }
}

impl Component for Button {
    fn update(&mut self, inputs: &mut Inputs, result: &mut Vec<Event>) -> bool {
        let prev_is_pressed = self.component.is_pressed;
        self.component.update(inputs, result);
        self.component.is_pressed != prev_is_pressed
    }

    fn component(&self) -> &ComponentData {
        &self.component
    }

    fn component_mut(&mut self) -> &mut ComponentData {
        &mut self.component
    }

    fn get_cursor_at(&self, x: f64, y: f64) -> Option<winit::window::CursorIcon> {
        // dbg!(self.component.bounding_box);
        if self.component.bounding_box.includes(x, y) {
            Some(winit::window::CursorIcon::Pointer)
        } else {
            None
        }
    }

    fn render(&self, scene: &mut Scene, text: &mut SimpleText, _components: &ComponentTree) {
        let fill = if self.component.is_pressed {
            self.background.scale_chroma(0.5)
        } else {
            self.background
        };
        let rect = self.component.bounding_box;
        scene.draw_blurred_rounded_rect(
            Affine::IDENTITY,
            vello::kurbo::Rect {
                x0: rect.x,
                y0: rect.y,
                x1: rect.x_end(),
                y1: rect.y_end(),
            },
            fill,
            0.,
            0.,
        );
        scene.stroke(
            &Stroke::new(1.0),
            Affine::IDENTITY,
            self.border,
            None,
            &vello::kurbo::Rect {
                x0: rect.x,
                y0: rect.y,
                x1: rect.x_end(),
                y1: rect.y_end(),
            },
        );
        text.render(
            &self.content,
            self.text_brush,
            self.font_size,
            (rect.x, rect.y + rect.h * 0.5).into(),
            Some(rect.w as _),
            parley::Alignment::Center,
            scene,
        );
    }
}

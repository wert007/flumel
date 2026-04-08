use crate::{
    Ui,
    components::{Component, ComponentData, ComponentTree, StrokeBrush},
};

pub struct Label {
    data: ComponentData,
    content: String,
    foreground: StrokeBrush,
    font_size: f32,
}

impl Label {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            data: Default::default(),
            content: text.into(),
            foreground: vello::peniko::color::palette::css::BLACK,
            font_size: 20.0,
        }
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.content = text.into();
    }
}

impl Component for Label {
    fn component(&self) -> &ComponentData {
        &self.data
    }

    fn component_mut(&mut self) -> &mut ComponentData {
        &mut self.data
    }

    fn render(
        &self,
        scene: &mut vello::Scene,
        text: &mut crate::simple_text::SimpleText,
        _components: &ComponentTree,
    ) {
        text.render(
            &self.content,
            self.foreground,
            self.font_size,
            self.data.bounding_box.center_left(),
            Some(self.data.bounding_box.w as _),
            parley::Alignment::Center,
            scene,
        );
    }
}

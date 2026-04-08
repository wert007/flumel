use std::collections::VecDeque;

use crate::{
    Ui,
    components::{Component, ComponentData, ComponentTree, DynComponentId, LayoutParams},
};

pub struct Stack {
    component: ComponentData,
    children: Vec<DynComponentId>,
}

impl Stack {
    pub fn new() -> Self {
        Self {
            component: Default::default(),
            children: Default::default(),
        }
    }

    pub fn add(&mut self, child: impl Into<DynComponentId>) {
        self.children.push(child.into());
    }
}

impl Component for Stack {
    fn component(&self) -> &ComponentData {
        &self.component
    }

    fn component_mut(&mut self) -> &mut ComponentData {
        &mut self.component
    }

    fn children(&self) -> Vec<DynComponentId> {
        self.children.clone()
    }

    fn layouting(&mut self, available: super::Rect) -> VecDeque<LayoutParams> {
        self.component_mut().layouting(available);
        let available = super::Rect {
            h: available.h / self.children.len() as f64,
            ..available
        };
        self.children
            .iter()
            .copied()
            .enumerate()
            .map(|(i, id)| LayoutParams {
                id,
                available: super::Rect {
                    y: i as f64 * available.h,
                    ..available
                },
            })
            .collect()
    }

    fn render(
        &self,
        scene: &mut vello::Scene,
        text: &mut crate::simple_text::SimpleText,
        components: &ComponentTree,
    ) {
        for c in &self.children {
            components[*c].render(scene, text, components);
        }
    }
}

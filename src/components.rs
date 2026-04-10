use std::{
    collections::{HashSet, VecDeque},
    marker::PhantomData,
    ops::{Index, IndexMut},
};

use vello::Scene;

use crate::{
    Ui,
    events::{Event, EventHandlerBranch},
    input::Inputs,
    simple_text::SimpleText,
};

pub use button::Button;
mod button;
mod label;
pub use label::Label;
mod container;
pub use container::Stack;

pub struct LayoutParams {
    id: DynComponentId,
    available: Rect,
}

#[derive(Default)]
pub struct ComponentTree {
    buffer: Vec<Box<dyn Component>>,
}

pub trait AsDynComponentId {
    fn as_dyn(&self) -> DynComponentId;
}

impl ComponentTree {
    pub fn add<C: Component + 'static>(&mut self, mut c: C) -> ComponentId<C> {
        let id = unsafe { ComponentId::new(self.buffer.len()) };
        let dyn_id = id.as_dyn();
        c.component_mut().id = dyn_id;
        self.buffer.push(Box::new(c));
        id
    }

    pub fn layouting(&mut self, id: DynComponentId, available: Rect) {
        let mut queue: VecDeque<LayoutParams> = vec![LayoutParams { id, available }].into();
        while let Some(cur) = queue.pop_front() {
            queue.append(&mut self[cur.id].layouting(cur.available));
        }
    }

    pub(crate) fn update(
        &mut self,
        id: DynComponentId,
        inputs: &mut Inputs,
        ui_events: &mut Vec<Event>,
    ) -> bool {
        let mut queue: VecDeque<DynComponentId> = vec![id].into();
        let mut visited = HashSet::new();
        let mut result = false;
        while let Some(cur) = queue.pop_front() {
            if !visited.insert(cur) {
                continue;
            }
            result |= self[cur].update(inputs, ui_events);
            queue.extend(&self[cur].children());
        }
        result
    }
}

impl<C: Component> Index<ComponentId<C>> for ComponentTree {
    type Output = C;

    fn index(&self, index: ComponentId<C>) -> &Self::Output {
        let p: *const () = std::ptr::from_ref(self.buffer[index.0].as_ref()).cast();
        unsafe { std::mem::transmute(p) }
    }
}

impl<C: Component> IndexMut<ComponentId<C>> for ComponentTree {
    fn index_mut(&mut self, index: ComponentId<C>) -> &mut Self::Output {
        let p: *mut () = std::ptr::from_mut(self.buffer[index.0].as_mut()).cast();
        unsafe { std::mem::transmute(p) }
    }
}

impl Index<DynComponentId> for ComponentTree {
    type Output = dyn Component;

    fn index(&self, index: DynComponentId) -> &Self::Output {
        &*self.buffer[index.0]
    }
}

impl IndexMut<DynComponentId> for ComponentTree {
    fn index_mut(&mut self, index: DynComponentId) -> &mut Self::Output {
        &mut *self.buffer[index.0]
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct ComponentId<T>(usize, PhantomData<T>);

// impl<T: > Copy for ComponentId<T> {}
impl<T> Clone for ComponentId<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone(), self.1.clone())
    }
}
impl<T> Copy for ComponentId<T> {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DynComponentId(usize);

impl<T> From<ComponentId<T>> for DynComponentId {
    fn from(value: ComponentId<T>) -> Self {
        Self(value.0)
    }
}

impl ComponentId<()> {
    const ERROR: ComponentId<()> = ComponentId(usize::MAX, PhantomData);
}

impl<T> ComponentId<T> {
    pub unsafe fn new(id: usize) -> Self {
        Self(id, PhantomData::default())
    }

    pub fn as_raw(&self) -> usize {
        self.0
    }
}

impl<T> AsDynComponentId for ComponentId<T> {
    fn as_dyn(&self) -> DynComponentId {
        DynComponentId(self.0)
    }
}

pub trait EventHandlerCreation<T> {
    fn on_click<E: FnMut(&mut T, &mut Ui<T>, &Event) -> bool + 'static>(
        self,
        endpoint: E,
    ) -> EventHandlerBranch<T>;
}

impl<T, C: AsDynComponentId + 'static> EventHandlerCreation<T> for C {
    fn on_click<E: FnMut(&mut T, &mut Ui<T>, &Event) -> bool + 'static>(
        self,
        endpoint: E,
    ) -> EventHandlerBranch<T> {
        EventHandlerBranch::new(move |_, e| e == &Event::Click(self.as_dyn()), endpoint)
    }
}

type Color = vello::peniko::Color;
type Brush = Color;
type StrokeBrush = Brush;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}
impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }
    pub fn min(&self, target: Rect) -> Self {
        let min_x = self.x.max(target.x);
        let max_x = self.x_end().min(target.x_end());
        let min_y = self.y.max(target.y);
        let max_y = self.y_end().min(target.y_end());
        Self::from_bounds(min_x, min_y, max_x, max_y)
    }

    fn x_end(&self) -> f64 {
        self.x + self.w
    }

    fn y_end(&self) -> f64 {
        self.y + self.h
    }

    fn from_bounds(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Rect {
        Self {
            x: min_x,
            y: min_y,
            w: max_x - min_x,
            h: max_y - min_y,
        }
    }

    fn center(&self) -> vello::kurbo::Vec2 {
        vello::kurbo::Vec2::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    fn includes(&self, x: f64, y: f64) -> bool {
        self.x <= x && x <= self.x_end() && self.y <= y && y <= self.y_end()
    }

    fn center_left(&self) -> vello::kurbo::Vec2 {
        vello::kurbo::Vec2::new(self.x, self.y + self.h * 0.5)
    }
}

#[derive(Debug, Clone)]
pub struct ComponentData {
    pub(super) id: DynComponentId,
    pub(super) bounding_box: Rect,
    pub(super) name: Option<&'static str>,
    pub(super) is_hovered: bool,
    pub(super) was_pressed: bool,
    pub(super) is_pressed: bool,
}
impl ComponentData {
    fn update(&mut self, inputs: &mut Inputs, result: &mut Vec<Event>) {
        let Some(pos) = inputs.mouse.last_pos else {
            self.is_hovered = false;
            self.is_pressed = false;
            return;
        };
        if self.bounding_box.includes(pos.x, pos.y) {
            self.is_hovered = true;
            if inputs.mouse.is_left_down {
                self.is_pressed = true;
            } else if self.is_pressed {
                self.is_pressed = false;
                self.was_pressed = true;
                result.push(Event::Click(self.id));
            } else {
                result.push(Event::Hover(self.id));
                self.was_pressed = false;
            }
        }
    }

    fn layouting(&mut self, available: Rect) {
        self.bounding_box = available;
    }
}

impl Default for ComponentData {
    fn default() -> Self {
        Self {
            id: ComponentId::ERROR.as_dyn(),
            bounding_box: Default::default(),
            name: Default::default(),
            is_hovered: false,
            is_pressed: false,
            was_pressed: false,
        }
    }
}

pub trait Component {
    fn component(&self) -> &ComponentData;
    fn component_mut(&mut self) -> &mut ComponentData;
    fn children(&self) -> Vec<DynComponentId> {
        Vec::new()
    }
    fn render(&self, scene: &mut Scene, text: &mut SimpleText, components: &ComponentTree);
    fn update(&mut self, inputs: &mut Inputs, result: &mut Vec<Event>) -> bool {
        self.component_mut().update(inputs, result);
        false
    }

    fn layouting(&mut self, available: Rect) -> VecDeque<LayoutParams> {
        self.component_mut().layouting(available);
        VecDeque::new()
    }

    fn get_cursor_at(&self, x: f64, y: f64) -> Option<winit::window::CursorIcon> {
        None
    }
}

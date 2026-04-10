use std::{borrow::Cow, collections::HashMap};

use winit::{
    application::ApplicationHandler,
    event_loop::{ActiveEventLoop, EventLoop},
};

use crate::{
    components::{AsDynComponentId, Component, ComponentId, DynComponentId},
    input::Inputs,
    vello_interface::SimpleVelloApp,
};

pub mod components;
pub mod events;
mod input;
pub mod simple_text;
mod vello_interface;

#[derive(Debug, Clone)]
pub struct WindowData {
    width: u16,
    height: u16,
    title: Cow<'static, str>,
}
impl WindowData {
    fn available(&self) -> components::Rect {
        components::Rect::new(0.0, 0.0, self.width as _, self.height as _)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NoContext;

pub struct Ui<T = NoContext> {
    components: components::ComponentTree,
    root: Option<DynComponentId>,
    name_to_id: HashMap<&'static str, DynComponentId>,
    window_data: WindowData,
    app: SimpleVelloApp,
    inputs: Inputs,
    ui_events: Vec<events::Event>,
    event_handler: Option<events::EventHandler<T>>,
    context: Option<T>,
}

impl<T: Default> Ui<T> {
    pub fn setup() -> anyhow::Result<Self> {
        let window_data = WindowData {
            width: 640,
            height: 480,
            title: "Hello world!".into(),
        };
        let app = SimpleVelloApp::new(window_data.clone());

        // Create and run a winit event loop

        Ok(Self {
            components: Default::default(),
            root: None,
            name_to_id: HashMap::new(),
            window_data,
            app,
            inputs: Default::default(),
            ui_events: Vec::new(),
            event_handler: None,
            context: Some(Default::default()),
        })
    }
}

impl<T> Ui<T> {
    pub fn setup_with_context(context: T) -> anyhow::Result<Self> {
        let window_data = WindowData {
            width: 640,
            height: 480,
            title: "Hello world!".into(),
        };
        let app = SimpleVelloApp::new(window_data.clone());

        // Create and run a winit event loop

        Ok(Self {
            components: Default::default(),
            root: None,
            name_to_id: HashMap::new(),
            window_data,
            app,
            inputs: Default::default(),
            ui_events: Vec::new(),
            event_handler: None,
            context: Some(context),
        })
    }

    pub fn get_mut<C: Component>(&mut self, id: ComponentId<C>) -> &mut C {
        &mut self.components[id]
    }

    pub fn set_root(&mut self, root: impl AsDynComponentId) {
        self.root = Some(root.as_dyn());
    }

    pub fn add<C: Component + 'static>(&mut self, c: C) -> ComponentId<C> {
        let name = c.component().name;
        let id = self.components.add(c);
        if let Some(name) = name {
            self.name_to_id.insert(name, id.as_dyn());
        }
        id
    }

    pub fn run(&mut self, event_handler: events::EventHandler<T>) -> anyhow::Result<()> {
        assert!(self.root.is_some());
        self.event_handler = Some(event_handler);
        let available = self.window_data.available();
        self.components.layouting(self.root.unwrap(), available);
        let event_loop = EventLoop::new()?;
        event_loop.run_app(self).expect("Couldn't run event loop");
        Ok(())
    }

    fn update(&mut self) {
        let mut needs_redraw =
            self.components
                .update(self.root.unwrap(), &mut self.inputs, &mut self.ui_events);

        let mut event_hander = self.event_handler.take().unwrap();
        while let Some(event) = self.ui_events.pop() {
            needs_redraw |= event_hander.handle(event, self);
        }
        self.event_handler = Some(event_hander);
        if needs_redraw {
            self.app.request_redraw();
        }
    }
}

impl<T> ApplicationHandler for Ui<T> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.app.resumed(event_loop);
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.app.suspended();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        self.app.handle_window_event(
            event_loop,
            window_id,
            event,
            self.root.unwrap(),
            &mut self.inputs,
            &mut self.components,
        );
        self.update();
    }
}

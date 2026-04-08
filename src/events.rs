use crate::{Ui, components::DynComponentId};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Click(DynComponentId),
    Hover(DynComponentId),
}

pub struct EventHandler {
    handlers: Vec<EventHandlerBranch>,
}

impl EventHandler {
    pub fn entry() -> Self {
        Self {
            handlers: Vec::new(),
        }
    }

    pub fn add(mut self, branch: EventHandlerBranch) -> Self {
        self.handlers.push(branch);
        self
    }

    pub fn branch<
        A: FnMut(&Event) -> bool + 'static,
        E: FnMut(&mut Ui, &Event) -> bool + 'static,
    >(
        mut self,
        applies: A,
        endpoint: E,
    ) -> Self {
        self.handlers.push(EventHandlerBranch {
            applies: Box::new(applies),
            endpoint: Box::new(endpoint),
        });
        self
    }

    pub fn handle(&mut self, event: Event, ui: &mut Ui) -> bool {
        for handler in self.handlers.iter_mut() {
            if let Some(handled) = handler.handle(&event, ui) {
                return handled;
            }
        }
        false
    }
}

pub struct EventHandlerBranch {
    applies: Box<dyn FnMut(&Event) -> bool>,
    endpoint: Box<dyn FnMut(&mut Ui, &Event) -> bool>,
}

impl EventHandlerBranch {
    pub fn new<A: FnMut(&Event) -> bool + 'static, E: FnMut(&mut Ui, &Event) -> bool + 'static>(
        applies: A,
        endpoint: E,
    ) -> Self {
        EventHandlerBranch {
            applies: Box::new(applies),
            endpoint: Box::new(endpoint),
        }
    }

    fn handle(&mut self, event: &Event, ui: &mut Ui) -> Option<bool> {
        if (self.applies)(&event) {
            Some((self.endpoint)(ui, event))
        } else {
            None
        }
    }
}

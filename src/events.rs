use crate::{Ui, components::DynComponentId};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Click(DynComponentId),
    Hover(DynComponentId),
}

pub struct EventHandler<T> {
    handlers: Vec<EventHandlerBranch<T>>,
}

impl<T> EventHandler<T> {
    pub fn entry() -> Self {
        Self {
            handlers: Vec::new(),
        }
    }

    pub fn add(mut self, branch: EventHandlerBranch<T>) -> Self {
        self.handlers.push(branch);
        self
    }

    pub fn branch<
        A: FnMut(&T, &Event) -> bool + 'static,
        E: FnMut(&mut T, &mut Ui<T>, &Event) -> bool + 'static,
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

    pub fn handle(&mut self, event: Event, ui: &mut Ui<T>) -> bool {
        let mut context = ui.context.take().unwrap();
        for handler in self.handlers.iter_mut() {
            if let Some(handled) = handler.handle(&mut context, &event, ui) {
                ui.context = Some(context);
                return handled;
            }
        }
        ui.context = Some(context);
        false
    }
}

pub struct EventHandlerBranch<T> {
    applies: Box<dyn FnMut(&T, &Event) -> bool>,
    endpoint: Box<dyn FnMut(&mut T, &mut Ui<T>, &Event) -> bool>,
}

impl<T> EventHandlerBranch<T> {
    pub fn new<
        A: FnMut(&T, &Event) -> bool + 'static,
        E: FnMut(&mut T, &mut Ui<T>, &Event) -> bool + 'static,
    >(
        applies: A,
        endpoint: E,
    ) -> Self {
        EventHandlerBranch {
            applies: Box::new(applies),
            endpoint: Box::new(endpoint),
        }
    }

    fn handle(&mut self, context: &mut T, event: &Event, ui: &mut Ui<T>) -> Option<bool> {
        if (self.applies)(context, &event) {
            Some((self.endpoint)(context, ui, event))
        } else {
            None
        }
    }
}

use vello::kurbo::Vec2;
use winit::dpi::PhysicalPosition;

#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub mouse: Mouse,
}
impl Inputs {
    pub(crate) fn update_mouse_pos(&mut self, pos: impl Into<Option<PhysicalPosition<f64>>>) {
        self.mouse.last_pos = pos.into().map(|p| Vec2::new(p.x, p.y));
    }

    pub(crate) fn update_mouse_input(
        &mut self,
        button: winit::event::MouseButton,
        is_pressed: bool,
    ) {
        match button {
            winit::event::MouseButton::Left => self.mouse.is_left_down = is_pressed,
            winit::event::MouseButton::Right => self.mouse.is_right_down = is_pressed,
            winit::event::MouseButton::Middle => {}
            winit::event::MouseButton::Back => {}
            winit::event::MouseButton::Forward => {}
            winit::event::MouseButton::Other(_) => {}
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Mouse {
    pub last_pos: Option<vello::kurbo::Vec2>,
    pub is_right_down: bool,
    pub is_left_down: bool,
}

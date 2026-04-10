use gui_chain::{
    Ui,
    components::{Button, Label, Stack},
    events::EventHandler,
};

fn main() -> anyhow::Result<()> {
    let mut ui = Ui::setup_with_context(0usize)?;
    let stack = ui.add(Stack::new());
    ui.set_root(stack.as_dyn());
    let btn_up = ui.add(Button::new("Count up"));
    let lbl = ui.add(Label::new("No clicks yet!"));
    let btn_down = ui.add(Button::new("Count down"));
    ui.get_mut(stack).add(btn_up);
    ui.get_mut(stack).add(lbl);
    ui.get_mut(stack).add(btn_down);
    let event_handler = EventHandler::entry()
        .add(Button::on_click(btn_up, {
            move |c, u, _| {
                *c += 1;
                u.get_mut(lbl).set_text(format!("Clicked {c} times!"));
                true
            }
        }))
        .add(Button::on_click(btn_down, {
            move |c, u, _| {
                *c -= 1;
                u.get_mut(lbl).set_text(format!("Clicked {c} times!"));
                true
            }
        }));
    ui.run(event_handler)?;

    Ok(())
}

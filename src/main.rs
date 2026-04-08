use gui_chain::{
    Ui,
    components::Button,
    events::{Event, EventHandler},
};

// mod vello_interface;
fn main() -> anyhow::Result<()> {
    // Setup a bunch of state:
    let mut ui = Ui::setup()?;
    let btn = ui.add(Button::new("Click me!"));
    ui.set_root(btn.as_dyn());
    let mut count = 0;
    let event_handler = EventHandler::entry().branch(
        move |e| e == &Event::Click(btn.as_dyn()),
        move |u, _| {
            u.get_mut(btn).set_text(format!("Clicked {count} times!"));
            count += 1;
            // println!("Clicked the button!");
            true
        },
    );
    ui.run(event_handler)?;

    // dptree::entry().d;

    Ok(())
}

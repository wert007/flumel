use std::sync::{Arc, atomic::AtomicUsize};

use gui_chain::{
    Ui,
    components::{Button, Label, Stack},
    events::EventHandler,
};

// mod vello_interface;
fn main() -> anyhow::Result<()> {
    // Setup a bunch of state:
    let mut ui = Ui::setup()?;
    let stack = ui.add(Stack::new());
    ui.set_root(stack.as_dyn());
    let btn_up = ui.add(Button::new("Count up"));
    let lbl = ui.add(Label::new("No clicks yet!"));
    let btn_down = ui.add(Button::new("Count down"));
    ui.get_mut(stack).add(btn_up);
    ui.get_mut(stack).add(lbl);
    ui.get_mut(stack).add(btn_down);
    let count = Arc::new(AtomicUsize::new(0));
    let event_handler = EventHandler::entry()
        .add(Button::on_click(btn_up, {
            let count = count.clone();
            move |u, _| {
                let c = count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                u.get_mut(lbl).set_text(format!("Clicked {c} times!"));
                true
            }
        }))
        .add(Button::on_click(btn_down, {
            let count = count.clone();
            move |u, _| {
                let c = count.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                u.get_mut(lbl).set_text(format!("Clicked {c} times!"));
                true
            }
        }));
    // .branch(
    //     move |e| e == &Event::Click(btn.as_dyn()),
    //     move |u, _| {
    //         u.get_mut(btn).set_text(format!("Clicked {count} times!"));
    //         count += 1;
    //         // println!("Clicked the button!");
    //         true
    //     },
    // );
    ui.run(event_handler)?;

    // dptree::entry().d;

    Ok(())
}

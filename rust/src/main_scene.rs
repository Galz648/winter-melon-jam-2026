// The root node of main.tscn. Replace it with your game.
use godot::classes::{INode2D, Label, Node2D};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Main {
    /// Set in the Inspector: shows how an exported node link works.
    #[export]
    label: Option<Gd<Label>>,
    /// Set in the Inspector: shows how an exported value works.
    #[export]
    greeting: GString,
    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Main {
    fn ready(&mut self) {
        godot_print!("Main ready");
        if let Some(label) = self.label.as_mut() {
            label.set_text(&self.greeting);
        }
    }
}

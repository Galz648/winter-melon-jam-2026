use crate::{game::Event, hoverable};
use godot::{
    classes::{Area2D, CollisionPolygon2D, IArea2D, Line2D},
    prelude::*,
};

#[derive(GodotClass)]
#[class(init, base=Area2D)]
pub struct Hoverable {
    base: Base<Area2D>,

    #[export]
    outline: OnEditor<Gd<Line2D>>,
    #[export(multiline)]
    pub description: GString,
}

#[godot_api]
impl IArea2D for Hoverable {
    fn ready(&mut self) {
        self.signals()
            .mouse_entered()
            .connect_self(Self::on_mouse_entered);

        self.signals()
            .mouse_exited()
            .connect_self(Self::on_mouse_exited);

        self.outline.hide();
    }
}

#[godot_api]
pub impl Hoverable {
    #[signal]
    pub fn on_event(event: Event, hoverable: Gd<Hoverable>);
    fn on_mouse_entered(&mut self) {
        self.outline.show();

        let this = self.to_gd();
        self.signals().on_event().emit(Event::Entered, &this);
    }

    fn on_mouse_exited(&mut self) {
        self.outline.hide();

        let this = self.to_gd();
        self.signals().on_event().emit(Event::Existed, &this);
    }
}

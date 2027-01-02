use godot::{
    classes::{
        ISprite2D, Input, Sprite2D, Texture2D, class_macros::private::virtuals::Xrvrs::Gd,
        input::MouseMode,
    },
    obj::{Base, OnEditor, Singleton, WithBaseField},
    register::{GodotClass, godot_api},
};

use crate::game::Mode;

#[derive(GodotClass)]
#[class(init, base=Sprite2D)]
pub struct Cursor {
    base: Base<Sprite2D>,

    #[export]
    open: OnEditor<Gd<Texture2D>>,

    #[export]
    closed: OnEditor<Gd<Texture2D>>,

    #[export]
    cursor: OnEditor<Gd<Texture2D>>,

    #[export]
    inspector: OnEditor<Gd<Texture2D>>,
}

#[godot_api]
impl ISprite2D for Cursor {
    fn ready(&mut self) {}

    fn process(&mut self, delta: f64) {
        let input = Input::singleton();
        let position = self.base().get_global_mouse_position();
        self.base_mut().set_global_position(position);
    }
}

#[godot_api]
pub impl Cursor {
    pub fn show_inspector(&mut self) {
        let texture = (*self.inspector).clone();
        self.base_mut().set_texture(&texture);
    }

    pub fn show_open(&mut self) {
        let texture = (*self.open).clone();
        self.base_mut().set_texture(&texture);
    }
    pub fn show_closed(&mut self) {
        let texture = (*self.closed).clone();
        self.base_mut().set_texture(&texture);
    }

    pub fn show_cursor(&mut self) {
        let texture = (*self.cursor).clone();
        self.base_mut().set_texture(&texture);
    }
}

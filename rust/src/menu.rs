use godot::{
    classes::{Button, Control, IControl},
    prelude::*,
};

#[derive(GodotClass)]
#[class(init,base=Control)]
pub struct Menu {
    base: Base<Control>, // exit_button: OnReady<Button>,
    #[export]
    start_button: OnEditor<Gd<Button>>,
    #[export]
    exit_button: OnEditor<Gd<Button>>,
}

#[godot_api]
impl IControl for Menu {
    fn ready(&mut self) {
        let this = self.to_gd();
        self.start_button
            .signals()
            .pressed()
            .connect_other(&this, Self::on_start_button_pressed);

        self.exit_button
            .signals()
            .pressed()
            .connect_other(&this, Self::on_start_button_pressed);
    }
}
#[godot_api]
impl Menu {
    #[signal]
    pub fn start_game();

    #[signal]
    pub fn exit_game();
    #[func]
    pub fn on_start_button_pressed(&mut self) {
        godot_print!("on start pressed");
        self.signals().start_game().emit();
    }

    #[func]
    pub fn on_exit_button_pressed(&mut self) {
        godot_print!("on exit pressed");
        self.signals().exit_game().emit();
    }
}

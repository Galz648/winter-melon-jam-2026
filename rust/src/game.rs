use crate::{
    cursor,
    hoverable::{self, Hoverable},
};
use godot::{
    classes::{Area2D, Input, Label, Sprite2D, input::MouseMode},
    prelude::*,
};

#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Game {
    base: Base<Node2D>,
    #[export]
    grass: OnEditor<Gd<hoverable::Hoverable>>,
    #[export]
    castle: OnEditor<Gd<hoverable::Hoverable>>,
    #[export]
    rocks: OnEditor<Gd<hoverable::Hoverable>>,
    #[export]
    panel: OnEditor<Gd<Label>>,
    cursor: OnEditor<Gd<cursor::Cursor>>,
    mode: Mode,
}

// TODO: move to hoverable.rs file
#[derive(GodotConvert, Var, Export, Clone)]
#[godot(via = GString)]
#[derive(Debug)]
pub enum Event {
    Entered,
    Existed,
    Clicked,
}

#[derive(GodotConvert, Var, Export, Clone)]
#[godot(via = GString)]
#[derive(Default, Debug)]
pub enum Mode {
    #[default]
    Cursor,
    Inspect,
    Open,
    Closed,
}
#[derive(Default, Debug)]
enum Stuff {
    #[default]
    NONE,
    CASTLE,
    GRASS,
    ROCKS,
}
#[godot_api]
impl INode2D for Game {
    fn ready(&mut self) {
        let this = self.to_gd();
        self.grass
            .signals()
            .on_event()
            .connect_other(&this, Self::on_hoverable_interacted);

        self.castle
            .signals()
            .on_event()
            .connect_other(&this, Self::on_hoverable_interacted);
        self.rocks
            .signals()
            .on_event()
            .connect_other(&this, Self::on_hoverable_interacted);

        self.signals()
            .mode_changed()
            .connect_self(Self::on_mode_changed);

        Input::singleton().set_mouse_mode(MouseMode::HIDDEN);
        // set default cursor
        self.cursor.bind_mut().show_cursor();
    }
    fn process(&mut self, delta: f64) {
        // let text = format!("{:?}", self.selected.description);
        // self.panel.set_text(&text);
    }
}

#[godot_api]
impl Game {
    #[signal]
    fn mode_changed(mode: Mode);
    fn on_hoverable_interacted(&mut self, event: Event, hovered: Gd<Hoverable>) {
        match (&self.mode, event) {
            (Mode::Cursor, Event::Entered) => {
                self.panel.set_text(&hovered.bind().description);
                // godot_print!("{text}");
            }
            (Mode::Cursor, Event::Existed) => todo!(),
            (Mode::Cursor, Event::Clicked) => todo!(),
            (Mode::Inspect, Event::Entered) => todo!(),
            (Mode::Inspect, Event::Existed) => todo!(),
            (Mode::Inspect, Event::Clicked) => todo!(),
            (Mode::Open, Event::Entered) => todo!(),
            (Mode::Open, Event::Existed) => todo!(),
            (Mode::Open, Event::Clicked) => todo!(),
            (Mode::Closed, Event::Entered) => todo!(),
            (Mode::Closed, Event::Existed) => todo!(),
            (Mode::Closed, Event::Clicked) => todo!(),
        }
    }

    fn on_mode_changed(&mut self, mode: Mode) {
        let mut cursor = self.cursor.bind_mut();
        // (*cursor)
        match mode {
            Mode::Cursor => cursor.show_cursor(),
            Mode::Inspect => cursor.show_inspector(),
            Mode::Open => cursor.show_open(),
            Mode::Closed => cursor.show_closed(),
        }
    }
}

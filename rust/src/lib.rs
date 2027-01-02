use godot::prelude::*;

mod main_scene;

mod cursor;
mod game;
mod hoverable;
mod menu;
struct GameExtension;

#[gdextension]
unsafe impl ExtensionLibrary for GameExtension {}

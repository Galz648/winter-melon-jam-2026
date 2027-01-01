use godot::prelude::*;

mod main_scene;

struct GameExtension;

#[gdextension]
unsafe impl ExtensionLibrary for GameExtension {}

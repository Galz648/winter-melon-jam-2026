use crate::game::Game;
use crate::menu::Menu;
use godot::prelude::*;
#[derive(GodotClass)]
#[class(init, base=Node)]
struct Main {
    base: Base<Node>,
    #[export]
    menu: OnEditor<Gd<Menu>>,

    #[export]
    game_scene: OnEditor<Gd<PackedScene>>,
}

#[godot_api]
impl INode for Main {
    fn ready(&mut self) {
        godot_print!("main scene");
        self.menu
            .signals()
            .start_game()
            .connect_other(&self.to_gd(), Self::start_game);
    }
}

impl Main {
    fn start_game(&mut self) {
        godot_print!("Game Started");

        self.menu.hide();
        let game = self.game_scene.instantiate_as::<Game>();
        self.base_mut().add_child(&game);
        // self.base()
        //     .get_tree()
        //     .change_scene_to_packed(&*self.game_scene); // something with deref-ing
        // the asEditor<>
        //
        // .change_scene_to_packed(&self.game_scene.clone());
    }
}

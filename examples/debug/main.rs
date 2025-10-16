use bevy::prelude::*;
use bevy_worldspace::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins((DefaultPlugins, WorldspacePlugin));

    app.run();
}

mod atmosphere;
mod camera;
mod cards;
#[cfg(feature = "editor")]
mod editor;
mod exercise;
mod first_catch;
mod grove;
mod kit;
mod map;
mod player;
mod runtime;
mod sound;
mod validation;
mod web_bake;

use anemoia::{author, world::Catalog};
use bevy::prelude::*;
use validation::Run;

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--bake-grove") {
        return grove::bake();
    }
    if std::env::args().nth(1).as_deref() == Some("--bake-web") {
        return web_bake::run().unwrap_or_else(|e| fail(&e.to_string()));
    }
    let run = Run::from_args();
    let source = author::read(&run.world_path()).unwrap_or_else(|e| fail(&e));
    let catalog = Catalog::compile(source).unwrap_or_else(|errors| fail(&errors.join("\n")));
    if run.validate() {
        let errors = cards::validate_assets(catalog.source(), true);
        if !errors.is_empty() {
            fail(&errors.join("\n"))
        }
        println!(
            "{} cards, {} directed exits, {} unreachable cards",
            catalog.cards().len(),
            catalog.edge_count(),
            catalog.disconnected().len()
        );
        return;
    }
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: author::assets_root().to_string_lossy().into_owned(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(run.window()),
                    close_when_requested: !run.editor(),
                    ..default()
                }),
        )
        .insert_resource(runtime::Game::open(catalog, &run).unwrap_or_else(|e| fail(&e)))
        .insert_resource(run)
        .add_plugins((
            bevy_egui::EguiPlugin {
                bindless_mode_array_size: None,
                ..default()
            },
            runtime::plugin,
            map::plugin,
            #[cfg(feature = "editor")]
            editor::plugin,
            grove::plugin,
            camera::plugin,
            atmosphere::plugin,
            player::plugin,
            sound::plugin,
            validation::plugin,
        ))
        .add_plugins(first_catch::plugin)
        .run();
}

fn fail(message: &str) -> ! {
    eprintln!("Anemoia · {message}");
    std::process::exit(2)
}

#![cfg(target_family = "wasm")]

mod area;
mod blocks;
mod chunk;

use std::{fs::File, io::Write as _};

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, permissions, register_plugin,
    scheduler::schedule_delayed_task, world::World,
};

use crate::{area::ChunkArea, blocks::StateNames};

const TICKING_TIME_TICKS: u64 = 600;
const LOADED_FILE: &str = "data/loaded.jsonl";
const TICKED_FILE: &str = "data/ticked.jsonl";
const DONE_FILE: &str = "data/done";

struct DumpPlugin;

impl Plugin for DumpPlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "dump-plugin".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Palkuchen".into()],
            description: "Writes the blocks of an area to a file".into(),
            dependencies: Vec::new(),
            permissions: vec![permissions::FS_WRITE_DATA.into()],
        }
    }

    /// Nothing may happen between reading the chunks and the first dump, so time stands still.
    async fn on_load(&self, context: Context) -> Result<()> {
        let server = context.get_server();
        server.set_tick_frozen(true);
        let result = dump_after_loading(&server, ChunkArea::from_environment()?).await;
        server.set_tick_frozen(false);
        result
    }
}

/// The second dump shows what the running server changes on its own.
async fn dump_after_loading(server: &Server, area: ChunkArea) -> Result<()> {
    let world = first_world(server)?;
    for (x, z) in area.chunks() {
        world.set_chunk_force_loaded(x, z, true);
        world
            .load_chunk(x, z, false)
            .await
            .ok_or_else(|| format!("chunk {x} {z} is not in the saved world"))?;
    }
    write_dump(&world, area, LOADED_FILE)?;
    schedule_delayed_task(TICKING_TIME_TICKS, move |server| async move {
        report(dump_after_ticking(&server, area));
    });
    Ok(())
}

/// Time stays frozen afterwards, so the server saves exactly what was dumped.
fn dump_after_ticking(server: &Server, area: ChunkArea) -> Result<()> {
    server.set_tick_frozen(true);
    write_dump(&first_world(server)?, area, TICKED_FILE)?;
    File::create(DONE_FILE).map_err(|error| error.to_string())?;
    Ok(())
}

fn write_dump(world: &World, area: ChunkArea, path: &str) -> Result<()> {
    let mut file = File::create(path).map_err(|error| format!("{path}: {error}"))?;
    let mut names = StateNames::default();
    for (x, z) in area.chunks() {
        let dump = chunk::dump(world, x, z, &mut names)?;
        let line = serde_json::to_string(&dump).map_err(|error| error.to_string())?;
        writeln!(file, "{line}").map_err(|error| error.to_string())?;
    }
    tracing::info!("wrote {path}");
    Ok(())
}

fn first_world(server: &Server) -> Result<World> {
    let world = server.get_all_worlds().into_iter().next();
    Ok(world.ok_or("the server has no world")?)
}

fn report(result: Result<()>) {
    if let Err(error) = result {
        tracing::error!("dump failed: {error}");
    }
}

register_plugin!(DumpPlugin);

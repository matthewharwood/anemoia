//! Headless interchange for the WebGL build. Use the live grove generators, including
//! the two camera-specific fronds. No renderer, window or campaign is initialized.
use crate::{atmosphere, camera, grove};
use anemoia::{
    author,
    world::{Scene, Source},
};
use bevy::{mesh::VertexAttributeValues, prelude::*};
use serde_json::json;
use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};

pub struct Bake(pub PathBuf);
impl Bake {
    pub fn bytes(&self, name: &str, data: &[u8]) -> io::Result<()> {
        fs::write(self.0.join(name), data)
    }
    pub fn json(&self, name: &str, value: impl serde::Serialize) -> io::Result<()> {
        self.bytes(name, &serde_json::to_vec(&value)?)
    }
    pub fn image(&self, name: &str, image: &Image) -> io::Result<()> {
        let dim = image.texture_descriptor.size;
        self.bytes(
            name,
            &image.data.as_ref().unwrap()[..(dim.width * dim.height * 4) as usize],
        )
    }
    // Lossless staging format. Browser packing and index-width selection happen in web/tools.
    pub fn mesh(&self, name: &str, mesh: &Mesh) -> io::Result<()> {
        let mut data = io::BufWriter::new(fs::File::create(self.0.join(format!("{name}.mesh")))?);
        let indices = mesh.indices().unwrap();
        data.write_all(&(mesh.count_vertices() as u32).to_le_bytes())?;
        data.write_all(&(indices.len() as u32).to_le_bytes())?;
        for channel in [
            Mesh::ATTRIBUTE_POSITION,
            Mesh::ATTRIBUTE_NORMAL,
            Mesh::ATTRIBUTE_UV_0,
            Mesh::ATTRIBUTE_COLOR,
        ] {
            let floats = match mesh.attribute(channel).unwrap() {
                VertexAttributeValues::Float32x3(v) => v.as_flattened(),
                VertexAttributeValues::Float32x2(v) => v.as_flattened(),
                VertexAttributeValues::Float32x4(v) => v.as_flattened(),
                _ => return Err(io::Error::other("Unexpected grove vertex layout")),
            };
            for f in floats {
                data.write_all(&f.to_le_bytes())?;
            }
        }
        for i in indices.iter() {
            data.write_all(&(i as u32).to_le_bytes())?;
        }
        data.flush()
    }
}

pub fn run() -> io::Result<()> {
    let out = Bake(
        std::env::args_os()
            .nth(2)
            .map(PathBuf::from)
            .unwrap_or_else(|| "target/web-bake".into()),
    );
    fs::create_dir_all(&out.0)?;
    let src: Source =
        author::read(&author::assets_root().join("world.ron")).map_err(io::Error::other)?;
    let card = src
        .cards
        .iter()
        .find(|c| c.scene == Scene::Grove)
        .ok_or_else(|| io::Error::other("Missing Grove"))?;
    let (bloom, dof) = camera::optics();
    out.json(
        "card.json",
        json!({
            "id":card.id,"look":card.look,"near":camera::NEAR,"entry":card.entries[0],
            "lens":{
                "bloom": bloom.intensity, "sensor": dof.sensor_height,
                "maxDiameter": dof.max_circle_of_confusion_diameter, "maxDepth": dof.max_depth,
            },
        }),
    )?;
    atmosphere::export(&out)?;
    grove::terrain::export(&out)?;
    grove::fern::export(&out)?;
    println!("Exported {} to {}", card.name, out.0.display());
    Ok(())
}

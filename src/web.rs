//! String-in, string-out worker boundary. Only JS owns local files and UI.
//! No filesystem, operating system entropy, networking or browser APIs here.
use crate::{Study, import};
use serde_json::json;
use wasm_bindgen::prelude::*;

fn error(e: impl std::fmt::Display) -> JsError {
    JsError::new(&format!("{e:#}"))
}

#[wasm_bindgen]
pub struct Simulator(Study);

#[wasm_bindgen]
impl Simulator {
    #[wasm_bindgen(constructor)]
    pub fn new(archive: &str, lists: &str) -> Result<Simulator, JsError> {
        Study::from_archive(archive.as_bytes(), lists.as_bytes())
            .map(Self)
            .map_err(error)
    }
    pub fn info(&self) -> String {
        self.0.info().to_string()
    }
    pub fn cards(&self) -> String {
        let cat = &self.0.cat;
        // The small list used by the UI. No printed rules or private deals.
        let ids = self
            .0
            .cat
            .chef
            .iter()
            .chain(self.0.field.variants.iter().flat_map(|v| &v.cards))
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let cards = ids
            .into_iter()
            .map(|k| {
                let d = &cat[k];
                json!({"id":d.key,"name":d.name,"type":d.kind,"attack":d.attack,"health":d.health,
                "cost":d.cost,"tags":d.tags.iter_names().map(|(name,_)|name).collect::<Vec<_>>()})
            })
            .collect::<Vec<_>>();
        json!(cards).to_string()
    }
    pub fn run(&self, q: &str) -> Result<String, JsError> {
        let input = serde_json::from_str(q).map_err(error)?;
        self.0.run(input).map(|v| v.to_string()).map_err(error)
    }
}

#[wasm_bindgen]
pub fn classic(q: &str) -> Result<String, JsError> {
    let input = serde_json::from_str(q).map_err(error)?;
    crate::classic::run(input)
        .map(|v| v.to_string())
        .map_err(error)
}

#[wasm_bindgen]
pub fn project(build: u32, raw: &str) -> Result<String, JsError> {
    let mut result = vec![];
    import::import(build, raw.as_bytes(), &mut result).map_err(error)?;
    String::from_utf8(result).map_err(error)
}

/// Cards whose rules are written into the engine.
#[wasm_bindgen]
pub fn scripted() -> String {
    json!(Study::scripted()).to_string()
}

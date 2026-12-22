//! The browser boundary. Strings in, strings out, like the other games.
use super::{Action, table};
use wasm_bindgen::prelude::*;

fn error(e: impl std::fmt::Display) -> JsError {
    JsError::new(&format!("{e:#}"))
}

#[wasm_bindgen]
pub fn dive_library() -> String {
    table::library().to_string()
}

/// Your dive.
#[wasm_bindgen]
pub struct Descent(table::Descent);

#[wasm_bindgen]
impl Descent {
    #[wasm_bindgen(constructor)]
    pub fn new(setup: &str) -> Result<Descent, JsError> {
        let setup = serde_json::from_str(setup).map_err(error)?;
        table::Descent::new(setup).map(Self).map_err(error)
    }
    pub fn view(&self) -> String {
        self.0.view().to_string()
    }
    /// A card in your hand and the place of whoever it is aimed at.
    pub fn forecast(&self, card: u8, at: u8) -> String {
        self.0.forecast(card, at).to_string()
    }
    pub fn act(&mut self, action: &str) -> Result<String, JsError> {
        let action: Action = serde_json::from_str(action).map_err(error)?;
        self.0.act(action).map(|v| v.to_string()).map_err(error)
    }
    /// The crab's plans, thought through this many times for each creature.
    pub fn plan(&mut self, iterations: usize) -> String {
        self.0.plan(iterations).to_string()
    }
    /// Without a step, the decision you face now.
    pub fn weigh(&self, step: Option<usize>) -> Result<DiveComparison, JsError> {
        self.0.weigh(step).map(DiveComparison).map_err(error)
    }
    pub fn moves(&self) -> String {
        self.0.moves().to_string()
    }
    pub fn story(&self) -> String {
        self.0.story().to_string()
    }
}

#[wasm_bindgen]
pub struct DiveComparison(table::Comparison);

#[wasm_bindgen]
impl DiveComparison {
    pub fn run(&mut self, deals: usize) {
        self.0.run(deals);
    }
    pub fn view(&self) -> String {
        self.0.view().to_string()
    }
}

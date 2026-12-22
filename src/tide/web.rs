//! The browser boundary. Strings in, strings out, like the other games.
use super::{Action, table};
use wasm_bindgen::prelude::*;

fn error(e: impl std::fmt::Display) -> JsError {
    JsError::new(&format!("{e:#}"))
}

#[wasm_bindgen]
pub fn tide_library() -> String {
    table::library().to_string()
}

/// Your run.
#[wasm_bindgen]
pub struct Voyage(table::Voyage);

#[wasm_bindgen]
impl Voyage {
    #[wasm_bindgen(constructor)]
    pub fn new(setup: &str) -> Result<Voyage, JsError> {
        let setup = serde_json::from_str(setup).map_err(error)?;
        table::Voyage::new(setup).map(Self).map_err(error)
    }
    pub fn view(&self) -> String {
        self.0.view().to_string()
    }
    /// `cards` has one bit for each place in the hand.
    pub fn preview(&self, cards: u16) -> String {
        self.0.preview(cards).to_string()
    }
    pub fn act(&mut self, action: &str) -> Result<String, JsError> {
        let action: Action = serde_json::from_str(action).map_err(error)?;
        self.0.act(action).map(|v| v.to_string()).map_err(error)
    }
    /// Without a step, the decision you face now.
    pub fn weigh(&self, step: Option<usize>) -> Result<Comparison, JsError> {
        self.0.weigh(step).map(Comparison).map_err(error)
    }
    pub fn story(&self) -> String {
        self.0.story().to_string()
    }
}

#[wasm_bindgen]
pub struct Comparison(table::Comparison);

#[wasm_bindgen]
impl Comparison {
    pub fn run(&mut self, deals: usize) {
        self.0.run(deals);
    }
    pub fn view(&self) -> String {
        self.0.view().to_string()
    }
}

/// The crab's run on the same seed.
#[wasm_bindgen]
pub struct Rival(table::Rival);

#[wasm_bindgen]
impl Rival {
    #[wasm_bindgen(constructor)]
    pub fn new(setup: &str, thought: usize) -> Result<Rival, JsError> {
        let setup = serde_json::from_str(setup).map_err(error)?;
        table::Rival::new(setup, thought).map(Self).map_err(error)
    }
    pub fn step(&mut self) -> bool {
        self.0.step()
    }
    pub fn tide(&self) -> u8 {
        self.0.tide()
    }
    pub fn view(&self) -> String {
        self.0.view().to_string()
    }
}

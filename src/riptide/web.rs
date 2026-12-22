//! The browser boundary. Strings in, strings out, like the other games.
use super::table;
use wasm_bindgen::prelude::*;

fn error(e: impl std::fmt::Display) -> JsError {
    JsError::new(&format!("{e:#}"))
}

#[wasm_bindgen]
pub fn riptide_library() -> String {
    table::library().to_string()
}

#[wasm_bindgen]
pub struct RiptideMatch(table::Match);

#[wasm_bindgen]
impl RiptideMatch {
    #[wasm_bindgen(constructor)]
    pub fn new(setup: &str) -> Result<RiptideMatch, JsError> {
        let setup = serde_json::from_str(setup).map_err(error)?;
        table::Match::new(setup).map(Self).map_err(error)
    }
    pub fn view(&self) -> String {
        self.0.view().to_string()
    }
    pub fn act(&mut self, index: usize) -> Result<String, JsError> {
        let step = self.0.act(&[index]);
        step.map(|v| v.to_string()).map_err(error)
    }
    /// `pairs` is a list of [creature, attacker it blocks or null].
    pub fn declare(&mut self, pairs: &str) -> Result<String, JsError> {
        let pairs: Vec<_> = serde_json::from_str(pairs).map_err(error)?;
        let step = self.0.declare(&pairs);
        step.map(|v| v.to_string()).map_err(error)
    }
    pub fn think(&mut self, iterations: usize) -> Result<u32, JsError> {
        self.0.think(iterations).map_err(error)
    }
    pub fn respond(&mut self) -> Result<String, JsError> {
        self.0.respond().map(|v| v.to_string()).map_err(error)
    }
    /// The steps as JSON, to resume from.
    pub fn finish(&mut self, iterations: usize) -> Result<String, JsError> {
        let moves = self.0.finish(iterations).map_err(error)?;
        serde_json::to_string(&moves).map_err(error)
    }
    /// Your decisions that offered a real choice, by step.
    pub fn decisions(&self) -> Vec<usize> {
        self.0.decisions()
    }
    /// Without a step, the decision you face now.
    pub fn rank(&self, step: Option<usize>) -> Result<RiptideRanking, JsError> {
        self.0.rank(step).map(RiptideRanking).map_err(error)
    }
}

#[wasm_bindgen]
pub struct RiptideRanking(table::Ranking);

#[wasm_bindgen]
impl RiptideRanking {
    /// Give every move this many more iterations.
    pub fn run(&mut self, iterations: usize) {
        self.0.run(iterations);
    }
    pub fn view(&self) -> String {
        self.0.view().to_string()
    }
}

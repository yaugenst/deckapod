//! The browser boundary. Strings in, strings out, like the other games.
use super::table;
use wasm_bindgen::prelude::*;

fn error(e: impl std::fmt::Display) -> JsError {
    JsError::new(&format!("{e:#}"))
}

#[wasm_bindgen]
pub fn duel_library() -> String {
    table::library().to_string()
}

#[wasm_bindgen]
pub struct Match(table::Match);

#[wasm_bindgen]
impl Match {
    #[wasm_bindgen(constructor)]
    pub fn new(setup: &str) -> Result<Match, JsError> {
        let setup = serde_json::from_str(setup).map_err(error)?;
        table::Match::new(setup).map(Self).map_err(error)
    }
    pub fn view(&self) -> String {
        self.0.view().to_string()
    }
    pub fn act(&mut self, index: usize) -> Result<String, JsError> {
        self.0.act(index).map(|v| v.to_string()).map_err(error)
    }
    pub fn think(&mut self, iterations: usize) -> Result<u32, JsError> {
        self.0.think(iterations).map_err(error)
    }
    pub fn respond(&mut self) -> Result<String, JsError> {
        self.0.respond().map(|v| v.to_string()).map_err(error)
    }
    pub fn hint(&self) -> Result<String, JsError> {
        self.0.hint().map(|v| v.to_string()).map_err(error)
    }
    pub fn finish(&mut self, iterations: usize) -> Result<Vec<usize>, JsError> {
        self.0.finish(iterations).map_err(error)
    }
    /// Without a step, the decision you face now.
    pub fn rank(&self, step: Option<usize>) -> Result<Ranking, JsError> {
        self.0.rank(step).map(Ranking).map_err(error)
    }
    pub fn decisions(&self) -> Vec<usize> {
        self.0.decisions()
    }
    pub fn review(&self, step: usize, iterations: usize) -> Result<String, JsError> {
        let review = self.0.review(step, iterations);
        review.map(|v| v.to_string()).map_err(error)
    }
}

#[wasm_bindgen]
pub struct Ranking(table::Ranking);

#[wasm_bindgen]
impl Ranking {
    /// Give every move this many more iterations.
    pub fn run(&mut self, iterations: usize) {
        self.0.run(iterations);
    }
    pub fn view(&self) -> String {
        self.0.view().to_string()
    }
}

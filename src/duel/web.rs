//! The browser boundary. Strings in, strings out, like the other games.
use super::{
    import::{Imported, import},
    moments,
    style::Lean,
    table,
};
use serde_json::Value;
use wasm_bindgen::prelude::*;

fn error(e: impl std::fmt::Display) -> JsError {
    JsError::new(&format!("{e:#}"))
}

#[wasm_bindgen]
pub fn duel_library() -> String {
    table::library().to_string()
}

/// The real cards of one card file. They stay in memory until the page closes,
/// because a match can outlive this handle.
#[wasm_bindgen]
pub struct Cards(&'static Imported);

#[wasm_bindgen]
impl Cards {
    #[wasm_bindgen(constructor)]
    pub fn new(json: &str) -> Result<Cards, JsError> {
        let file = import(json).map_err(error)?;
        Ok(Self(Box::leak(Box::new(file))))
    }
    pub fn library(&self) -> String {
        table::real(self.0).to_string()
    }
    pub fn play(&self, setup: &str) -> Result<Match, JsError> {
        let setup = serde_json::from_str(setup).map_err(error)?;
        table::Match::with(self.0, setup).map(Match).map_err(error)
    }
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
    pub fn cheat(&mut self) -> Result<String, JsError> {
        self.0.cheat().map(|v| v.to_string()).map_err(error)
    }
    pub fn caught(&mut self) -> Result<String, JsError> {
        self.0.caught().map(|v| v.to_string()).map_err(error)
    }
    /// `lean` is JSON, or empty to play its best move.
    pub fn respond(&mut self, lean: &str) -> Result<String, JsError> {
        let lean = match lean {
            "" => Lean::default(),
            lean => serde_json::from_str(lean).map_err(error)?,
        };
        let step = self.0.respond(&lean);
        step.map(|v| v.to_string()).map_err(error)
    }
    pub fn recap(&self) -> Result<Recap, JsError> {
        self.0.recap().map(Recap).map_err(error)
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
pub struct Recap(moments::Recap);

#[wasm_bindgen]
impl Recap {
    pub fn run(&mut self, iterations: usize) {
        self.0.run(iterations);
    }
    /// Compare the decisions that stood out so far. Call it once, then run on.
    pub fn focus(&mut self) {
        self.0.focus();
    }
    pub fn moments(&self) -> String {
        Value::from(self.0.moments(&table::describe)).to_string()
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

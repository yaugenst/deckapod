//! Hands arrays from `deckapod::learn` to NumPy. Anything that knows what a
//! card is belongs in there, not here.
use deckapod::learn::{self, Layout, Options, View};
use numpy::{AllowTypeChange, PyArray1, PyArray2, PyArrayLike1, PyArrayMethods};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{IntoPyDict, PyDict, PySlice},
};

fn error(e: anyhow::Error) -> PyErr {
    PyValueError::new_err(format!("{e:#}"))
}

fn table<'py, T: numpy::Element>(
    py: Python<'py>,
    data: Vec<T>,
    rows: usize,
) -> PyResult<Bound<'py, PyArray2<T>>> {
    let width = data.len() / rows.max(1);
    PyArray1::from_vec(py, data).reshape([rows, width])
}

/// Where each named group of columns is.
fn columns<'py>(py: Python<'py>, layout: &Layout) -> PyResult<Bound<'py, PyDict>> {
    let (out, mut at) = (PyDict::new(py), 0);
    for &(name, width) in layout {
        let end = at + width as isize;
        out.set_item(name, PySlice::new(py, at, end, 1))?;
        at = end;
    }
    Ok(out)
}

#[pyclass(module = "deckapod")]
struct Games(Box<dyn learn::Games>);

impl Games {
    fn show<'py>(&self, py: Python<'py>, view: View) -> PyResult<Bound<'py, PyDict>> {
        let n = self.0.count();
        let out = PyDict::new(py);
        out.set_item("numbers", table(py, view.numbers, n)?)?;
        out.set_item("cards", table(py, view.cards, n)?)?;
        out.set_item("mask", table(py, view.mask, n)?)?;
        out.set_item("seat", PyArray1::from_vec(py, view.seat))?;
        Ok(out)
    }
}

#[pymethods]
impl Games {
    #[new]
    #[pyo3(signature = (game, count=1, *, seed=None, opponent=None, endless=true, **settings))]
    fn new(
        py: Python,
        game: &str,
        count: usize,
        seed: Option<u64>,
        opponent: Option<Bound<PyAny>>,
        endless: bool,
        settings: Option<Bound<PyDict>>,
    ) -> PyResult<Self> {
        let rival = opponent.map(|o| o.str()?.to_str()?.parse().map_err(error));
        let secrets = || {
            py.import("secrets")?
                .call_method1("randbits", (64,))?
                .extract()
        };
        let options = Options {
            count,
            seed: seed.map_or_else(secrets, Ok)?,
            rival: rival.transpose()?,
            endless,
        };
        let settings = settings.unwrap_or_else(|| PyDict::new(py));
        // Paths and the like become text.
        let text = [("default", py.get_type::<pyo3::types::PyString>())].into_py_dict(py)?;
        let json = py.import("json")?;
        let json = json.call_method("dumps", (settings,), Some(&text))?;
        let settings = serde_json::from_str(&json.extract::<String>()?);
        let settings = settings.map_err(|e| error(e.into()))?;
        let games = py.detach(|| learn::open(game, settings, &options));
        games.map(Self).map_err(error)
    }

    fn __len__(&self) -> usize {
        self.0.count()
    }
    #[getter]
    fn seats(&self) -> usize {
        self.0.seats()
    }
    #[getter]
    fn actions(&self) -> Vec<String> {
        self.0.guide().actions.clone()
    }
    #[getter]
    fn numbers<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        columns(py, &self.0.guide().numbers)
    }
    #[getter]
    fn cards<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        columns(py, &self.0.guide().cards)
    }
    #[getter]
    fn names(&self) -> Vec<String> {
        self.0.guide().names.clone()
    }
    #[getter]
    fn traits(&self) -> Vec<String> {
        self.0.guide().traits.clone()
    }
    #[getter]
    fn features<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyArray2<f32>>> {
        let guide = self.0.guide();
        table(py, guide.features.clone(), guide.names.len())
    }

    #[pyo3(signature = (seed=None))]
    fn reset<'py>(&mut self, py: Python<'py>, seed: Option<u64>) -> PyResult<Bound<'py, PyDict>> {
        let games = &mut self.0;
        let view = py.detach(|| {
            games.reset(seed);
            games.view(None)
        });
        self.show(py, view)
    }

    fn step<'py>(
        &mut self,
        py: Python<'py>,
        actions: PyArrayLike1<'py, i64, AllowTypeChange>,
    ) -> PyResult<Bound<'py, PyDict>> {
        let actions = actions.as_array().to_vec();
        let games = &mut self.0;
        let result = py.detach(|| Ok((games.step(&actions)?, games.view(None))));
        let (outcome, view) = result.map_err(error)?;
        let out = self.show(py, view)?;
        out.set_item("reward", table(py, outcome.reward, self.0.count())?)?;
        out.set_item("done", PyArray1::from_vec(py, outcome.done))?;
        Ok(out)
    }

    #[pyo3(signature = (seat=None))]
    fn view<'py>(&self, py: Python<'py>, seat: Option<usize>) -> PyResult<Bound<'py, PyDict>> {
        if seat.is_some_and(|s| s >= self.0.seats()) {
            return Err(PyValueError::new_err("there is no such seat"));
        }
        let view = py.detach(|| self.0.view(seat));
        self.show(py, view)
    }

    fn choose<'py>(
        &mut self,
        py: Python<'py>,
        player: Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyArray1<i64>>> {
        let player = player.str()?.to_str()?.parse().map_err(error)?;
        let games = &mut self.0;
        let actions = py.detach(|| games.choose(player));
        Ok(PyArray1::from_vec(py, actions))
    }

    #[allow(clippy::type_complexity)]
    fn search<'py>(
        &mut self,
        py: Python<'py>,
        iterations: usize,
    ) -> PyResult<(Bound<'py, PyArray2<f32>>, Bound<'py, PyArray1<f32>>)> {
        let games = &mut self.0;
        let advice = py.detach(|| games.search(iterations));
        let policy = table(py, advice.policy, self.0.count())?;
        Ok((policy, PyArray1::from_vec(py, advice.value)))
    }
}

#[pymodule]
fn _core(m: &Bound<PyModule>) -> PyResult<()> {
    m.add("GAMES", learn::GAMES)?;
    m.add_class::<Games>()
}

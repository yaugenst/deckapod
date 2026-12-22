//! Keywords in card files are names, read into bit sets.
use bitflags::Flags;
use serde::{Deserialize, Deserializer, de};

/// One name or a list of names.
#[derive(Deserialize)]
#[serde(untagged)]
enum Names {
    One(String),
    Many(Vec<String>),
}
pub fn flags<'de, D: Deserializer<'de>, F: Flags>(d: D) -> Result<F, D::Error> {
    let names = match Names::deserialize(d)? {
        Names::One(name) => vec![name],
        Names::Many(names) => names,
    };
    let mut out = F::empty();
    for name in names {
        out.insert(
            F::from_name(&name.to_ascii_uppercase())
                .ok_or_else(|| de::Error::custom(format!("unknown keyword {name}")))?,
        );
    }
    Ok(out)
}

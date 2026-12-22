//! What the computer wants besides winning: a style, which lasts a match and
//! bends its instincts, and a mood, which only decides between moves that are
//! about as good. Neither makes it blind.
use super::*;
use crate::search::Line;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// Whatever wins.
    #[default]
    Even,
    /// Goes for the other hero.
    Brawler,
    /// Clears the table first.
    Bouncer,
}

/// A style and how much of it. Positions remember it only while the computer
/// searches, so what the page hears about a match stays impartial.
#[derive(Clone, Copy, Debug, Default)]
pub struct Taste(pub Style, pub f32);
impl From<Style> for Taste {
    /// Enough to notice. Much more costs too many games: at 2.5 a brawler wins
    /// a quarter of them against its even self.
    fn from(style: Style) -> Self {
        let much = match style {
            Style::Bouncer => 1.2,
            _ => 1.,
        };
        Self(style, much)
    }
}
impl Taste {
    /// How much more a move tempts this player than its instincts say.
    pub fn urge(self, g: &Duel, action: Action) -> f32 {
        let hero = |to: Who| to == Who::Hero(1 - g.side);
        let toward = |yes: bool| if yes { self.1 } else { -self.1 };
        match (self.0, action) {
            (Style::Brawler, Action::Attack(_, to)) => toward(hero(to)),
            (Style::Brawler, Action::Play(_, Some(to), _) | Action::Power(Some(to)))
                if hero(to) =>
            {
                self.1
            }
            (Style::Bouncer, Action::Attack(_, to)) => toward(!hero(to)),
            _ => 0.,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Lean {
    /// How much of its chance to win it would give up, from 0 to 1.
    slack: f64,
    /// Going for your hero.
    face: f64,
    /// Fighting your units.
    trade: f64,
    /// Expensive cards.
    show: f64,
    /// Protecting itself.
    guard: f64,
    /// A unit it wants to see gone, by the view's id.
    grudge: Option<String>,
}

impl Lean {
    /// The move to make, near enough to the best and most to its taste, and the
    /// others it could have made.
    pub fn pick(
        &self,
        g: &Duel,
        mut lines: Vec<Line<Action>>,
    ) -> (Line<Action>, Vec<Line<Action>>) {
        // A move that was barely tried has no value to go by.
        let enough = lines[0].visits.div_ceil(20);
        lines.retain(|l| l.visits >= enough);
        let top = lines[0].value;
        let suits = |l: &Line<Action>| {
            let loss = (top - l.value).max(0.);
            if loss > self.slack {
                return f64::MIN;
            }
            self.slack * self.appeal(g, l.action) - loss
        };
        // The first of equals is the most trusted.
        let chosen = (0..lines.len())
            .rev()
            .max_by(|&a, &b| suits(&lines[a]).total_cmp(&suits(&lines[b])));
        (lines.remove(chosen.expect("a legal move")), lines)
    }

    /// From 0 to 1.
    fn appeal(&self, g: &Duel, action: Action) -> f64 {
        let foe = Who::Hero(1 - g.side);
        let target = match action {
            Action::Attack(_, to) => Some(to),
            Action::Play(_, to, _) | Action::Power(to) => to,
            _ => None,
        };
        let mut sum = 0.;
        if target == Some(foe) {
            sum += self.face;
        }
        match action {
            Action::Attack(_, Who::Unit(_)) => sum += self.trade,
            Action::Play(i, ..) => {
                let card = &g.lib[g.player(g.side).hand[usize::from(i)].def];
                sum += self.show * f64::from(card.cost) / 10.;
                if card.keys.contains(Keys::GUARD) || target == Some(Who::Hero(g.side)) {
                    sum += self.guard;
                }
            }
            _ => {}
        }
        let grudge = self.grudge.as_deref();
        if grudge.is_some() && target.map(|t| json!(t)).as_ref().and_then(Value::as_str) == grudge {
            sum += 1.;
        }
        sum.clamp(0., 1.)
    }
}

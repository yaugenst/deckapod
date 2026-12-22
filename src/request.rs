//! Parse a recorded position once. Slot references are bound before sampling.
use crate::{
    Study,
    belief::Belief,
    catalog::{CardId, Catalog, Class, Kind, Resource, Tags},
    engine::World,
    policy::Style,
    state::*,
};
use Side::{Them, Us};
use anyhow::{Context, Result, bail, ensure};
use rand::{
    RngCore, SeedableRng,
    rngs::StdRng,
    seq::{IndexedRandom, SliceRandom},
};
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(untagged)]
enum Life {
    Bare(i32),
    Protected([i32; 2]),
}
impl Life {
    fn set(self, p: &mut Public, max: Option<i32>) -> Result<()> {
        let (hp, armor) = match self {
            Self::Bare(h) => (h, 0),
            Self::Protected([h, a]) => (h, a),
        };
        let top = max.unwrap_or(hp.max(30));
        ensure!(
            (1..=1000).contains(&hp) && (hp..=1000).contains(&top) && (0..=1000).contains(&armor),
            "Check health, maximum health and armor"
        );
        p.hp = Health(hp);
        p.maximum = Health(top);
        p.armor = Armor(armor as u16);
        Ok(())
    }
}

fn available() -> bool {
    true
}
fn auto_attack() -> Option<i32> {
    Some(-1)
}
pub(crate) fn default_seed() -> u64 {
    1967
}
pub(crate) fn balanced() -> Style {
    Style::Balanced
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Request {
    pub vs: Class,
    #[serde(default)]
    pub seen: Vec<String>,
    #[serde(default)]
    pub cues: Vec<String>,
    #[serde(default)]
    pub watch: Vec<String>,
    pub size: Option<usize>,
    pub n: Option<usize>,
    #[serde(default)]
    coin: bool,
    pub offer: Option<Vec<String>>,
    pub turn: Option<u16>,
    #[serde(default)]
    second: bool,
    #[serde(rename = "self")]
    me: Option<Life>,
    life: Option<Life>,
    enemy_max: Option<i32>,
    mana: Option<u8>,
    crystals: Option<u8>,
    cap: Option<u8>,
    pub next: Option<u8>,
    #[serde(default)]
    hand: Vec<String>,
    #[serde(default)]
    mine: Vec<String>,
    #[serde(default)]
    theirs: Vec<String>,
    used: Option<Vec<String>>,
    #[serde(default)]
    platy: Vec<[usize; 2]>,
    #[serde(default)]
    charged: usize,
    #[serde(default = "available")]
    power: bool,
    #[serde(default = "auto_attack")]
    hero: Option<i32>,
    #[serde(default)]
    kindred: bool,
    #[serde(default)]
    beast: bool,
    storm: Option<i8>,
    giants: Option<usize>,
    weapon: Option<String>,
    my_weapon: Option<String>,
    corpses: Option<u16>,
    #[serde(default)]
    my_corpses: u16,
    #[serde(default)]
    husk: bool,
    #[serde(default)]
    my_husk: bool,
    #[serde(default)]
    generated_weapons: usize,
    #[serde(default)]
    deaths: u16,
    #[serde(default)]
    tax: u8,
    #[serde(default)]
    aura: u8,
    #[serde(default)]
    foe_chef: bool,
    zee: Option<u16>,
    pub lines: Option<Vec<String>>,
    #[serde(default = "default_seed")]
    pub seed: u64,
    pub trials: Option<usize>,
    pub horizon: Option<usize>,
    #[serde(default)]
    pub trace: bool,
    /// Add the table after every action to the trace.
    #[serde(default)]
    pub frames: bool,
    /// Show the first line's result and the moves that are legal after it.
    #[serde(default)]
    pub explore: bool,
    /// Drop the steps that a particular deal made impossible.
    #[serde(default)]
    pub lenient: bool,
    #[serde(default = "balanced")]
    pub style: Style,
    #[serde(default = "balanced")]
    pub opponent: Style,
}

pub(crate) struct Position<'a> {
    pub base: World<'a>,
    pub belief: Belief,
    pub warnings: Vec<String>,
    seen: Vec<CardId>,
    giants: usize,
    coin: bool,
    n: usize,
    weapons: usize,
}

impl<'a> Position<'a> {
    pub fn deal(&self, seed: u64) -> Result<World<'a>> {
        let mut w = self.base.clone();
        let cat = w.cat;
        let mut rng = StdRng::seed_from_u64(seed);
        w.seed(rng.next_u64());
        let (hand, deck) = self.belief.sample(&mut rng, self.n)?;
        // Condition private deck effects in the resolver. A hypothesis about
        // a deck never changes the opponent flags shown to the root policy.
        w.players[1].hundred = hand
            .iter()
            .chain(&deck)
            .chain(&self.seen)
            .filter(|&&id| cat[id].kind == Kind::Minion)
            .map(|&id| u32::from(cat[id].cost))
            .sum::<u32>()
            == 100;
        w.players[1].deck = deck.iter().map(|&id| Card::printed(cat, id)).collect();
        for id in hand {
            w.receive(Them, Card::printed(cat, id));
        }
        if self.coin {
            w.receive(Them, Card::printed(cat, cat.coin));
        }
        for _ in 0..self.weapons {
            let &id = w
                .pools
                .weapons
                .choose(&mut rng)
                .context("No weapons in this pool")?;
            w.receive(Them, Card::printed(cat, id));
        }
        w.players[0].deck.shuffle(&mut rng);
        if self.giants > 0 {
            w.giants(Us, self.giants, cat.resolve("CATA_136")?);
        }
        Ok(w)
    }
}

impl Request {
    pub fn belief(&self, study: &Study) -> Result<(Belief, Vec<CardId>)> {
        let seen = self
            .seen
            .iter()
            .map(|s| study.cat.resolve(s))
            .collect::<Result<Vec<_>>>()?;
        let belief = study
            .field
            .infer(&study.cat, self.vs, &seen, &self.cues, self.size)?;
        Ok((belief, seen))
    }

    pub fn position<'a>(&self, study: &'a Study) -> Result<Position<'a>> {
        let cat = &study.cat;
        let (belief, seen) = self.belief(study)?;
        let mut warnings = belief.warnings.clone();
        let mut w = World::new(cat, &study.pools, [study.hero, self.vs], self.seed);
        let turn = self.turn.context("A position needs turn")?;
        let next = self
            .next
            .context("Specify next, the opponent's next crystal count")?;
        let mana = self.mana.context("Specify available mana")?;
        let n = self
            .n
            .context("Specify n, the opponent's unknown natural hand size")?;
        ensure!(
            (1..=100).contains(&turn) && (1..=15).contains(&next),
            "Check turn and next"
        );
        ensure!(
            self.hand.len() <= HAND
                && n <= HAND
                && self.generated_weapons <= HAND
                && n + usize::from(self.coin) + self.generated_weapons <= HAND,
            "More than ten cards in hand"
        );
        ensure!(
            self.mine.len() <= BOARD && self.theirs.len() <= BOARD,
            "More than seven minions on board"
        );
        w.starting_deck(Us, &cat.chef);
        let default_crystals = if w[Us].chef && turn >= 6 {
            10
        } else {
            turn.min(10) as u8
        };
        let crystals = self.crystals.unwrap_or(default_crystals);
        let cap = self.cap.unwrap_or(10.max(crystals).max(next));
        ensure!(
            (10..=15).contains(&cap) && mana.max(crystals).max(next) <= cap,
            "Mana or crystals exceed the cap"
        );
        w.cap = Mana(cap);
        w.deaths = self.deaths;
        let us = &mut w[Us];
        self.me.context("Specify self health")?.set(us, None)?;
        us.turn = turn;
        us.crystals = Mana(crystals);
        us.mana = Mana(mana);
        us.powered = !self.power;
        us.beast = self.beast;
        us.kindred = self.kindred;
        us.husk = self.my_husk;
        us.corpses = Corpses(self.my_corpses);
        us.tax = self.tax;
        us.storm = match self.storm {
            None | Some(-1) => None,
            Some(i @ 0..=2) => Some(i as u8),
            _ => bail!("Storm progress must be 0, 1 or 2"),
        };
        let them = &mut w[Them];
        self.life
            .context("Specify life, the opponent's health")?
            .set(them, self.enemy_max)?;
        them.turn = turn - 1 + u16::from(self.second);
        them.crystals = Mana(next - 1);
        them.corpses = Corpses(self.corpses.unwrap_or(0));
        them.blood = seen.iter().map(|&id| u16::from(cat[id].blood)).sum();
        them.husk = self.husk;
        them.chef = self.foe_chef;
        them.aura = self.aura;
        them.zee = self.zee.is_some();
        them.minions = self.zee.unwrap_or(0);
        ensure!(them.minions < 5, "Zee progress must be from 0 to 4");
        if self.vs == Class::DeathKnight && self.corpses.is_none() {
            warnings.push("Opponent corpses default to zero.".into());
        }
        if !self.husk && seen.iter().any(|&id| cat[id].key == "TIME_618") {
            warnings.push(
                "An earlier revival effect was seen. Set husk to true only if it is still armed."
                    .into(),
            );
        }
        if self.generated_weapons != 0 {
            warnings.push(
                "Generated weapons are a scenario, sampled uniformly from the supplied pool."
                    .into(),
            );
        }
        if self.used.is_none() && turn > 1 {
            warnings.push(
                "No used list supplied. Draws exclude only named cards on board and in hand."
                    .into(),
            );
        }
        let mut remaining = crate::opening::composition(cat, &cat.chef)?;
        let mut take = |id: CardId| -> Result<()> {
            if id == cat.coin || id == cat.token {
                return Ok(());
            }
            let index=remaining.iter().position(|&k|k==id).with_context(||format!("No remaining copy of {}. Prefix generated cards with + and omit hand and board cards from used.",cat[id].name))?;
            remaining.remove(index);
            Ok(())
        };
        let mut shuffled = 0;
        for text in self.used.iter().flatten() {
            let id = alias(cat, text)?;
            take(id)?;
            if cat[id].key == "CATA_136" {
                shuffled += 5;
            }
        }
        let giants = self.giants.unwrap_or(shuffled);
        ensure!(giants <= 50, "Too many giants");
        if giants > 0 {
            ensure!(
                !study.pools.giants.is_empty(),
                "No high-cost minions in this pool"
            );
        }
        let mut charged = self.charged;
        for text in &self.hand {
            let mut c = held(cat, text).with_context(|| format!("Invalid hand entry {text:?}"))?;
            if !text.starts_with('+') {
                take(c.def)?;
            }
            if cat[c.def].key == "TIME_702" && charged > 0 {
                c.charged = true;
                charged -= 1;
            }
            w.receive(Us, c);
        }
        ensure!(charged == 0, "More charged copies than matching spells");
        for (s, items) in [(Us, &self.mine), (Them, &self.theirs)] {
            for text in items {
                let (card, spent, fresh) = board_card(cat, text, Kind::Minion)?;
                if s == Us && !text.starts_with('+') {
                    take(card.def)?;
                }
                let id = w.summon(s, card).unwrap();
                let u = w[s].unit_mut(id).unwrap();
                u.fresh = fresh;
                u.swings = if spent { 2 } else { 0 };
            }
        }
        for (s, text) in [(Us, &self.my_weapon), (Them, &self.weapon)] {
            if let Some(text) = text {
                let (card, _, _) = board_card(cat, text, Kind::Weapon)?;
                if s == Us && !text.starts_with('+') {
                    take(card.def)?;
                }
                w[s].weapon = Some(Weapon {
                    def: card.def,
                    attack: card.attack,
                    durability: card.health.0.try_into()?,
                    tags: card.tags,
                });
            }
        }
        match self.hero {
            Some(-1) => (),
            Some(a) if (0..=1000).contains(&a) => w[Us].bonus = a - i32::from(w[Us].attack(cat).0),
            None => w[Us].swung = true,
            _ => bail!("Use a visible hero attack or null for a spent hero"),
        }
        for &[i, j] in &self.platy {
            ensure!(
                (1..=self.mine.len()).contains(&i) && (1..=self.hand.len()).contains(&j),
                "Check linked hand and board slots"
            );
            let id = w.players[0].hand[j - 1].id;
            ensure!(
                !w[Us].board.iter().any(|u| u.linked == Some(id)),
                "A card may only be linked once"
            );
            let u = &mut w[Us].board[i - 1];
            ensure!(
                cat[u.card.def].key == "TLC_603" && u.linked.is_none(),
                "Link each eligible minion once"
            );
            u.linked = Some(id);
        }
        w.players[0].deck = remaining.iter().map(|&id| Card::printed(cat, id)).collect();
        Ok(Position {
            base: w,
            belief,
            warnings,
            seen,
            giants,
            n,
            coin: self.coin,
            weapons: self.generated_weapons,
        })
    }
}

pub(crate) fn alias(cat: &Catalog, text: &str) -> Result<CardId> {
    if let Some(id) = cat.exact(text) {
        return Ok(id);
    }
    let tag = text.trim().to_ascii_lowercase();
    let key = match tag.as_str() {
        "az" | "triumph" => "CATA_136",
        "bear" => "BE_855",
        "cub" => "CATA_130",
        "ebb" => "TIME_702",
        "herald" => "CORE_EDR_004_2026",
        "neth" => "JAIL_860",
        "platy" => "TLC_603",
        "raptor" => "EDR_849",
        "ray" => "BE_193",
        "recipe" => "JAIL_866",
        "spider" => "JAIL_202",
        "spite" => "JAIL_507",
        "storm" => "TLC_EVENT_400",
        "titan" => "BE_208",
        "wat" | "watfin" => "JAIL_EVENT_100",
        "wave" => "TIME_701",
        "coin" | "thecoin" | "game005" => "_coin",
        _ => text,
    };
    cat.resolve(key)
}

fn board_card(cat: &Catalog, text: &str, kind: Kind) -> Result<(Card, bool, bool)> {
    let value = text.strip_prefix('+').unwrap_or(text);
    let (label, stats) = value.split_once('@').unwrap_or_else(|| {
        if value.contains('/') {
            ("", value)
        } else {
            (value, "")
        }
    });
    let mut c = if label.is_empty() {
        Card::token(cat, 0, 1, Tags::empty())
    } else {
        let id = alias(cat, label)?;
        ensure!(cat[id].kind == kind, "Unexpected card type for {label}");
        Card::printed(cat, id)
    };
    let mut spent = false;
    if !stats.is_empty() {
        let (attack, rest) = stats.split_once('/').context("Expected attack/health")?;
        let pos = rest
            .find(|ch: char| !ch.is_ascii_digit())
            .unwrap_or(rest.len());
        let (health, tags) = rest.split_at(pos);
        c.attack = Attack(attack.parse()?);
        c.health = Health(health.parse()?);
        ensure!(
            c.attack.0 <= 1000 && (1..=1000).contains(&c.health.0),
            "Invalid displayed stats"
        );
        c.tags = Tags::empty();
        for ch in tags.to_ascii_lowercase().chars() {
            c.tags.insert(match ch {
                't' => Tags::TAUNT,
                'd' => Tags::DIVINE_SHIELD,
                'l' => Tags::LIFESTEAL,
                'p' => Tags::POISONOUS,
                'w' => Tags::WINDFURY,
                'e' => Tags::ELUSIVE,
                'b' => Tags::REBORN,
                'r' => Tags::RUSH,
                's' => Tags::STEALTH,
                'c' => Tags::CHARGE,
                'n' => Tags::CANT_ATTACK,
                'x' => {
                    spent = true;
                    Tags::empty()
                }
                _ => bail!("Unknown stat flag {ch}"),
            });
        }
    } else {
        ensure!(
            !label.is_empty() && !value.contains('@'),
            "Expected a name or displayed stats"
        );
    }
    Ok((c, spent, !stats.is_empty() && c.tags.contains(Tags::RUSH)))
}

fn held(cat: &Catalog, text: &str) -> Result<Card> {
    let text = text.strip_prefix('+').unwrap_or(text);
    if let Some((spec, rest)) = text.split_once('~') {
        let (mut c, _, _) = board_card(cat, spec, Kind::Minion)?;
        ensure!(
            spec.contains('@') && cat[c.def].resource == Resource::Mana && c.def != cat.token,
            "Use a named minion with visible stats and mana cost"
        );
        let (n, gift) = rest.split_once(' ').unwrap_or((rest, ""));
        c.fixed_cost = true;
        c.cost = Mana(n.parse()?);
        c.gift = match gift {
            "" => Gift::None,
            "double" => Gift::Double,
            "copy" => Gift::Copy,
            "draw" => Gift::Draw,
            "return" => {
                c.tags.insert(Tags::REBORN);
                Gift::Return
            }
            "fused" => {
                c.fused = true;
                Gift::None
            }
            _ => bail!("Unrecognized gift {gift:?}"),
        };
        return Ok(c);
    }
    if let Some(spec) = text.strip_prefix("Charge ") {
        let (n, a) = spec.split_once(' ').context("Use Charge COST ATTACK")?;
        let mut card = Card::token(cat, a.parse()?, 1, Tags::CHARGE);
        card.cost = Mana(n.parse()?);
        return Ok(card);
    }
    if text.contains('@') {
        return Ok(board_card(cat, text, Kind::Minion)?.0);
    }
    if let Some((name, a)) = text.rsplit_once(' ')
        && matches!(
            name.to_ascii_lowercase().as_str(),
            "bear" | "primordial bear"
        )
    {
        let mut c = Card::printed(cat, cat.resolve("BE_855")?);
        let n = a
            .parse::<i16>()?
            .checked_sub(c.attack.0 as i16)
            .context("Invalid bear attack")?;
        c.buff(n, i32::from(n));
        ensure!(c.health.0 > 0, "Invalid bear stats");
        return Ok(c);
    }
    Ok(Card::printed(cat, alias(cat, text)?))
}

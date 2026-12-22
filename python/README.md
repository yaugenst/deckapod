# Deckapod for Python

Card games for reinforcement learning, thousands at a time. The rules, the numbers an agent sees, the legal moves and the opponents all live in [Deckapod](https://github.com/yaugenst/deckapod)'s Rust engine. Python only carries the arrays.

| Game | Actions | Numbers per position | Hidden information |
| --- | --- | --- | --- |
| `maumau` | 46 | 137 | The other hand and the stock |
| `duel` | 1,478 | 559, plus 174 card numbers | The other hand, secrets and the order of both decks |

On four cores of a cloud machine, a batch of 4,096 games makes about 3 million moves a second in Mau-Mau and half a million in the duel, with the opponent's moves on top.

## Install

There is no release on PyPI yet, so this compiles the engine. It takes a minute and needs [rustup](https://rustup.rs/) and Python 3.11 or newer.

```sh
pip install "git+https://github.com/yaugenst/deckapod#subdirectory=python"
```

## Learn against an opponent

```python
import gymnasium
import deckapod.gym  # registers deckapod/MauMau-v0 and deckapod/Duel-v0

envs = gymnasium.make_vec("deckapod/MauMau-v0", num_envs=1024, opponent="instinct")
observation, info = envs.reset(seed=0)
for _ in range(1000):
    actions = envs.action_space.sample(mask=tuple(info["action_mask"]))
    observation, reward, terminated, truncated, info = envs.step(actions)
```

* **Actions.** `info["action_mask"]` has a 1 for each legal action. An illegal one raises an error that names it.
* **Reward.** 1 for a win, -1 for a loss and 0 for everything else, so it only comes at the end.
* **Opponent.** `"random"` plays anything, `"instinct"` follows a sensible fixed strategy, and a number is the crab from the website, thinking for that many iterations a move. Who goes first is random.
* **New games.** A finished game is replaced within the same step. `terminated` marks the row, whose observation already belongs to the next game.

`gymnasium.make` gives you a single game with the same interface, for learners that bring their own batches. It has the `action_masks()` method that [MaskablePPO](https://sb3-contrib.readthedocs.io/en/master/modules/ppo_mask.html) asks for.

[examples/ppo.py](examples/ppo.py) is a complete learner in one file. After 10 million moves of Mau-Mau, or two and a half minutes on four cores, it wins 97% of its games against random play and 55% against `"instinct"`. The crab at full strength wins about 61% of those, so luck leaves little room above that.

The duel is a much harder problem. After 4 million moves, or fifteen minutes, the same learner wins 97% against random play but only 22% against `"instinct"`, and 8% against the crab at 100 iterations. That gap is yours to close.

## Play every seat

Without an opponent you make all the moves, which is what self-play needs. `Games` is the batch itself, with nothing in between.

```python
from deckapod import Games

games = Games("maumau", 1024, seed=0)
view = games.reset()
while True:
    # One row per game, seen by whoever is to move there.
    actions = my_policy(view["numbers"], view["mask"])
    seat = view["seat"]
    view = games.step(actions)
    view["reward"]  # one column per seat
    view["done"]
```

Everything is told from the point of view of the player to move, so one policy can play both sides. `games.view(1)` shows what seat 1 sees at any time.

For [PettingZoo](https://pettingzoo.farama.org/), install the `pettingzoo` extra and use `deckapod.zoo.Table("maumau")`.

## Learn from the crab

`games.choose("instinct")` or `games.choose(400)` returns the action a built-in player would take in each game. `games.search(400)` returns more of what the crab thought: how much of the search went into each action, and the reward it expects. Neither looks at hidden cards. Both are targets to imitate, or a teacher to learn from as in AlphaZero.

To measure an agent, count every game once. In an endless batch, short games finish more often and weigh more.

```python
games = Games("maumau", 4000, opponent=400, endless=False)
```

Finished games then ignore their action and pay nothing more. You are done when `view["mask"]` has no ones left.

## What the numbers mean

The batch describes itself. `games.actions` names every action, and `games.numbers` says which columns hold what.

```python
view["numbers"][:, games.numbers["my_hand"]]
```

The duel also has card numbers in `view["cards"]`, laid out by `games.cards`. They suit an embedding. 0 is an empty place and 1 a card that is face down, and `games.names` knows the rest. `games.features` has a row for each card with its cost, body, keywords and a rough sum of its effects, so an agent can make something of a card it has never seen:

```python
games.features[view["cards"]]
```

Through Gymnasium, the duel's observation is a dictionary with `numbers` and `cards`. Mau-Mau has no card numbers, so its observation is a plain array.

Both players know both deck lists, as in the rest of Deckapod. `my_deck` and `their_unseen` list the cards that are left, sorted, so they give away nothing about where each one is.

## Choose the decks

```python
Games("duel", 1024, decks=["claw", "storm"])
```

Each side gets one of these at random. The original set also has `deep` and `ghost`, and all four are in play unless you say otherwise.

Real Hearthstone cards work if you [bring your own card file](https://github.com/yaugenst/deckapod#bring-your-own-hearthstone-data). None ship with the package. You then get nine classic decks, or name your own by the ids in the file.

```python
Games("duel", 1024, cards="cards.collectible.json")
Games(
    "duel",
    1024,
    cards="cards.collectible.json",
    decks=[{"hero": "HUNTER", "cards": [...]}],
)
```

## Add a game

A game joins by implementing [`Learn`](../src/learn.rs) in Rust: a way to deal, a number for each action and a function that writes what a seat can see. [Mau-Mau's](../src/classic/maumau/learn.rs) takes about a hundred lines. `learn::checks` then plays it at random and fails if an observation changes when the hidden cards are dealt again. Python needs no change beyond a name for Gymnasium.

## Work on it

```sh
cd python
python3 -m venv .venv && . .venv/bin/activate
pip install maturin pytest pettingzoo ruff
maturin develop --release
pytest
```

Run `maturin develop` again after changing any Rust.

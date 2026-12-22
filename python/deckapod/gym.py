"""Gymnasium environments. You have the first seat and `opponent` the other.

Importing this registers `deckapod/MauMau-v0` and `deckapod/Duel-v0`. The legal
actions are in `info["action_mask"]`.
"""

from typing import Any

import gymnasium
import numpy as np
from gymnasium import spaces
from gymnasium.vector import AutoresetMode
from gymnasium.vector.utils import batch_space

from ._core import Games


def observation_space(games: Games) -> spaces.Space:
    def width(columns: dict[str, slice]) -> tuple[int]:
        return (max((c.stop for c in columns.values()), default=0),)

    numbers = spaces.Box(-10, 10, width(games.numbers), np.float32)
    if not games.cards:
        return numbers
    top = len(games.names) - 1
    cards = spaces.Box(0, top, width(games.cards), np.int32)
    return spaces.Dict(numbers=numbers, cards=cards)


def observation(view: dict[str, Any]) -> Any:
    """Plain numbers, with card numbers beside them if the game has any."""
    if view["cards"].size:
        return {"numbers": view["numbers"], "cards": view["cards"]}
    return view["numbers"]


def first(batch: Any) -> Any:
    """The only row of a batch of one."""
    if isinstance(batch, dict):
        return {key: rows[0] for key, rows in batch.items()}
    return batch[0]


class VectorEnv(gymnasium.vector.VectorEnv):
    """Many games in one step. Finished ones are replaced within the same step."""

    metadata = {"autoreset_mode": AutoresetMode.SAME_STEP, "render_modes": []}

    def __init__(
        self, game: str, num_envs: int = 1, opponent: Any = "instinct", **settings
    ):
        self.games = Games(game, num_envs, opponent=opponent, **settings)
        self.num_envs = num_envs
        self.single_observation_space = observation_space(self.games)
        self.single_action_space = spaces.Discrete(len(self.games.actions))
        self.observation_space = batch_space(self.single_observation_space, num_envs)
        self.action_space = batch_space(self.single_action_space, num_envs)

    def reset(self, *, seed=None, options=None):
        super().reset(seed=seed)
        view = self.games.reset(seed)
        return observation(view), {"action_mask": view["mask"]}

    def step(self, actions):
        view = self.games.step(actions)
        done = view["done"]
        info = {"action_mask": view["mask"]}
        return observation(view), view["reward"][:, 0], done, np.zeros_like(done), info


class Env(gymnasium.Env):
    """One game at a time."""

    metadata = {"render_modes": []}

    def __init__(self, game: str, opponent: Any = "instinct", **settings):
        self.games = Games(game, opponent=opponent, endless=False, **settings)
        self.observation_space = observation_space(self.games)
        self.action_space = spaces.Discrete(len(self.games.actions))

    def action_masks(self) -> np.ndarray:
        """For learners that ask, such as MaskablePPO."""
        return self.games.view()["mask"][0].astype(bool)

    def reset(self, *, seed=None, options=None):
        super().reset(seed=seed)
        view = self.games.reset(seed)
        return first(observation(view)), {"action_mask": view["mask"][0]}

    def step(self, action):
        view = self.games.step([action])
        info = {"action_mask": view["mask"][0]}
        reward, done = float(view["reward"][0, 0]), bool(view["done"][0])
        return first(observation(view)), reward, done, False, info


for _name, _game in {"MauMau": "maumau", "Duel": "duel"}.items():
    gymnasium.register(
        f"deckapod/{_name}-v0",
        entry_point="deckapod.gym:Env",
        vector_entry_point="deckapod.gym:VectorEnv",
        kwargs={"game": _game},
    )

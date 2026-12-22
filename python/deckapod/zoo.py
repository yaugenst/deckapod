"""A PettingZoo environment, for learners that play every seat."""

from typing import Any

import numpy as np
from gymnasium import spaces
from pettingzoo import AECEnv

from ._core import Games
from .gym import first, observation, observation_space


class Table(AECEnv):
    """One game in which each player acts in turn."""

    metadata = {"name": "deckapod", "render_modes": [], "is_parallelizable": False}

    def __init__(self, game: str, **settings: Any):
        self.games = Games(game, endless=False, **settings)
        self.possible_agents = [f"player_{i}" for i in range(self.games.seats)]
        self.agents = []
        actions = len(self.games.actions)
        mask = spaces.Box(0, 1, (actions,), np.int8)
        seen = spaces.Dict(observation=observation_space(self.games), action_mask=mask)
        self.observation_spaces = {agent: seen for agent in self.possible_agents}
        self.action_spaces = {
            agent: spaces.Discrete(actions) for agent in self.possible_agents
        }

    def observation_space(self, agent):
        return self.observation_spaces[agent]

    def action_space(self, agent):
        return self.action_spaces[agent]

    def observe(self, agent):
        view = self.games.view(self.possible_agents.index(agent))
        return {"observation": first(observation(view)), "action_mask": view["mask"][0]}

    def reset(self, seed=None, options=None):
        view = self.games.reset(seed)
        self.agents = self.possible_agents[:]
        self.rewards = dict.fromkeys(self.agents, 0.0)
        self._cumulative_rewards = dict.fromkeys(self.agents, 0.0)
        self.terminations = dict.fromkeys(self.agents, False)
        self.truncations = dict.fromkeys(self.agents, False)
        self.infos = {agent: {} for agent in self.agents}
        self.agent_selection = self.agents[view["seat"][0]]

    def step(self, action):
        if self.terminations[self.agent_selection]:
            return self._was_dead_step(action)
        view = self.games.step([action])
        self._cumulative_rewards[self.agent_selection] = 0.0
        self.rewards = dict(zip(self.agents, view["reward"][0].tolist(), strict=True))
        self._accumulate_rewards()
        if view["done"][0]:
            self.terminations = dict.fromkeys(self.agents, True)
        self.agent_selection = self.agents[view["seat"][0]]

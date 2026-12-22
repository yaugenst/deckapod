"""The arrays that arrive in Python, and the interfaces built on them.

The rules, the hidden cards and the batches are tested in Rust.
"""

import gymnasium
import numpy as np
import pytest
from gymnasium.utils.env_checker import check_env
from pettingzoo.test import api_test, seed_test

import deckapod.gym  # noqa: F401
from deckapod import GAMES, Games
from deckapod.zoo import Table

IDS = ["deckapod/MauMau-v0", "deckapod/Duel-v0"]


@pytest.mark.parametrize("game", GAMES)
def test_arrays_match_their_description(game):
    games = Games(game, 6, seed=1)
    view = games.reset()
    assert len(games) == 6
    for name in ["numbers", "cards"]:
        columns = getattr(games, name)
        at = 0
        for part in columns.values():
            assert part.start == at
            at = part.stop
        assert view[name].shape == (6, at)
    assert view["mask"].shape == (6, len(games.actions))
    assert games.features.shape == (len(games.names), len(games.traits))
    step = games.step(games.choose("random"))
    assert step["reward"].shape == (6, games.seats)
    assert step["done"].dtype == bool


def test_actions_can_be_any_integers_but_must_be_legal():
    games = Games("maumau", 3, seed=1)
    actions = games.choose("instinct")
    games.step(actions.astype(np.int32))
    games.step(games.choose("random").tolist())
    before = games.view()["numbers"]
    with pytest.raises(ValueError, match=r"action 45 \(pass\) is not legal in game 0"):
        games.step([45, 45, 45])
    with pytest.raises(ValueError, match="3 games need 3 actions"):
        games.step([0])
    np.testing.assert_array_equal(before, games.view()["numbers"])


def test_seeds():
    def hands(seed):
        return Games("maumau", 8, seed=seed).view()["numbers"]

    np.testing.assert_array_equal(hands(5), hands(5))
    assert (hands(5) != hands(6)).any()
    assert (hands(None) != hands(None)).any()


@pytest.mark.parametrize(
    "arguments",
    [{"game": "chess"}, {"count": 0}, {"opponent": "nobody"}, {"decks": ["claw"]}],
)
def test_bad_arguments(arguments):
    with pytest.raises(ValueError):
        Games(**{"game": "maumau"} | arguments)


def test_the_crab_beats_random_play():
    games = Games("maumau", 200, seed=3, opponent=50, endless=False)
    total = np.zeros(200)
    while games.view()["mask"].any():
        total += games.step(games.choose("random"))["reward"][:, 0]
    assert np.isin(total, [-1, 0, 1]).all()
    assert total.mean() < -0.6


def test_search_advice():
    games = Games("duel", 4, seed=2)
    policy, value = games.search(200)
    np.testing.assert_allclose(policy.sum(1), 1, rtol=1e-5)
    assert not policy[games.view()["mask"] == 0].any()
    assert (abs(value) <= 1).all()


@pytest.mark.parametrize("name", IDS)
def test_gymnasium(name):
    env = gymnasium.make(name).unwrapped
    # It tries actions without asking which are legal, so it only gets legal ones.
    step = env.step
    env.step = lambda _: step(env.games.choose("random")[0])
    check_env(env, skip_render_check=True)


@pytest.mark.parametrize("name", IDS)
def test_gymnasium_vector(name):
    envs = gymnasium.make_vec(name, num_envs=16, opponent="random")
    observation, info = envs.reset(seed=4)
    ended = 0
    for _ in range(300):
        assert envs.observation_space.contains(observation)
        masks = tuple(info["action_mask"])
        actions = envs.action_space.sample(mask=masks)
        observation, reward, terminated, truncated, info = envs.step(actions)
        assert reward.shape == (16,)
        assert not reward[~terminated].any()
        assert not truncated.any()
        ended += terminated.sum()
    assert ended


@pytest.mark.parametrize("game", GAMES)
def test_pettingzoo(game):
    api_test(Table(game), num_cycles=300)
    seed_test(lambda: Table(game), num_cycles=100)

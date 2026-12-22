"""Learn a game from nothing by playing the built-in opponent, with PPO.

    pip install torch
    python examples/ppo.py maumau
    python examples/ppo.py duel --steps 20_000_000

Everything is in this one file, so that it is easy to take apart.
"""

import argparse
import time

import gymnasium
import numpy as np
import torch
from torch import nn

import deckapod.gym  # noqa: F401 (registers the environments)
from deckapod import Games

ENVIRONMENTS = {"maumau": "deckapod/MauMau-v0", "duel": "deckapod/Duel-v0"}


class Agent(nn.Module):
    """Scores every action and guesses the final reward."""

    def __init__(self, games: Games, width: int = 256, card_width: int = 16):
        super().__init__()
        view = games.view()
        inputs = view["numbers"].shape[1]
        if games.names:
            # In a pile nobody knows the order, so adding it up loses nothing.
            self.piles = [games.cards["my_deck"], games.cards["their_unseen"]]
            self.places = self.piles[0].start
            inputs += (self.places + len(self.piles)) * card_width
            # What is printed on a card, plus whatever there is to learn about it.
            self.register_buffer("features", torch.from_numpy(games.features))
            self.printed = nn.Linear(len(games.traits), card_width)
            self.learned = nn.Embedding(len(games.names), card_width)
        self.body = nn.Sequential(
            nn.Linear(inputs, width), nn.ReLU(), nn.Linear(width, width), nn.ReLU()
        )
        self.policy = nn.Linear(width, len(games.actions))
        self.value = nn.Linear(width, 1)
        nn.init.orthogonal_(self.policy.weight, 0.01)

    def forward(self, seen, mask):
        numbers = seen["numbers"]
        if "cards" in seen:
            cards = self.printed(self.features) + self.learned.weight
            cards = nn.functional.embedding(seen["cards"], cards)
            piles = [cards[:, pile].sum(1) for pile in self.piles]
            numbers = torch.cat(
                [numbers, cards[:, : self.places].flatten(1), *piles], 1
            )
        hidden = self.body(numbers)
        logits = self.policy(hidden).masked_fill(~mask, -1e9)
        return torch.distributions.Categorical(logits=logits), self.value(hidden)[:, 0]


def tensors(observation, info):
    if not isinstance(observation, dict):
        observation = {"numbers": observation}
    seen = {key: torch.from_numpy(rows) for key, rows in observation.items()}
    return seen, torch.from_numpy(info["action_mask"]).bool()


@torch.no_grad()
def evaluate(agent: Agent, game: str, opponent, count: int) -> float:
    """The share of games won, with draws as half. Each game counts once."""
    games = Games(game, count, seed=12345, opponent=opponent, endless=False)
    view, total = games.view(), np.zeros(count)
    while view["mask"].any():
        seen = {"numbers": view["numbers"]} | (
            {"cards": view["cards"]} if games.cards else {}
        )
        policy, _ = agent(*tensors(seen, {"action_mask": view["mask"]}))
        view = games.step(policy.sample().numpy())
        total += view["reward"][:, 0]
    return (total.mean() + 1) / 2


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("game", choices=ENVIRONMENTS)
    parser.add_argument("--opponent", default="instinct")
    parser.add_argument("--steps", type=int, default=10_000_000)
    parser.add_argument("--envs", type=int, default=512)
    parser.add_argument("--length", type=int, default=64)
    parser.add_argument("--epochs", type=int, default=3)
    parser.add_argument("--batches", type=int, default=8)
    parser.add_argument("--rate", type=float, default=1e-3)
    parser.add_argument("--entropy", type=float, default=0.01)
    parser.add_argument("--seed", type=int, default=0)
    args = parser.parse_args()

    torch.manual_seed(args.seed)
    envs = gymnasium.make_vec(
        ENVIRONMENTS[args.game], num_envs=args.envs, opponent=args.opponent
    )
    agent = Agent(envs.games)
    optimizer = torch.optim.Adam(agent.parameters(), args.rate, eps=1e-5)
    seen, mask = tensors(*envs.reset(seed=args.seed))
    updates = args.steps // (args.envs * args.length)
    recent, start = [], time.time()
    for update in range(updates):
        for group in optimizer.param_groups:
            group["lr"] = args.rate * (1 - update / updates)

        history = []
        with torch.no_grad():
            for _ in range(args.length):
                policy, value = agent(seen, mask)
                action = policy.sample()
                observation, reward, done, _, info = envs.step(action.numpy())
                recent.extend(reward[done])
                reward, done = torch.from_numpy(reward), torch.from_numpy(done)
                history.append(
                    (seen, mask, action, policy.log_prob(action), value, reward, done)
                )
                seen, mask = tensors(observation, info)
            # A reward only comes at the end of a game, so nothing is discounted.
            following, advantage, advantages = agent(seen, mask)[1], 0.0, []
            for *_, value, reward, done in reversed(history):
                surprise = reward + following * ~done - value
                advantage = surprise + 0.95 * advantage * ~done
                advantages.append(advantage)
                following = value

        observations, masks, actions, before, values, *_ = zip(*history, strict=True)
        observations = {
            k: torch.cat([o[k] for o in observations]) for k in observations[0]
        }
        masks, actions, before, values = map(
            torch.cat, (masks, actions, before, values)
        )
        advantages = torch.cat(advantages[::-1])
        returns = advantages + values
        for _ in range(args.epochs):
            for rows in torch.randperm(len(actions)).chunk(args.batches):
                policy, value = agent(
                    {k: x[rows] for k, x in observations.items()}, masks[rows]
                )
                gain = advantages[rows]
                gain = (gain - gain.mean()) / (gain.std() + 1e-8)
                ratio = (policy.log_prob(actions[rows]) - before[rows]).exp()
                loss = -torch.min(gain * ratio, gain * ratio.clamp(0.8, 1.2)).mean()
                loss += 0.5 * (value - returns[rows]).square().mean()
                loss -= args.entropy * policy.entropy().mean()
                optimizer.zero_grad()
                loss.backward()
                nn.utils.clip_grad_norm_(agent.parameters(), 0.5)
                optimizer.step()

        if update % (updates // 10 or 1) == 0 or update == updates - 1:
            steps, recent = (update + 1) * args.envs * args.length, recent[-5000:]
            won = (np.mean(recent or [0]) + 1) / 2
            seconds = time.time() - start
            print(f"{steps:>12,} steps  {seconds:5.0f} s  {won:6.1%} won", flush=True)

    print("\nAfter training, over 4,000 new games each:")
    for opponent in ["random", "instinct", 100]:
        print(f"  {evaluate(agent, args.game, opponent, 4000):6.1%} against {opponent}")


if __name__ == "__main__":
    main()

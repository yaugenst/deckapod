from os import PathLike
from typing import Literal, TypeAlias, TypedDict

import numpy as np
from numpy.typing import ArrayLike, NDArray

Player: TypeAlias = Literal["random", "instinct"] | int
"""A built-in player. A number is the crab, thinking that many iterations a move."""

GAMES: list[str]

class View(TypedDict):
    """What each game looks like to one of its players, one row per game."""

    numbers: NDArray[np.float32]
    cards: NDArray[np.int32]
    """Card numbers. 0 is an empty place and 1 a card that is face down."""
    mask: NDArray[np.int8]
    """1 for each legal action. All 0 for a player who has to wait."""
    seat: NDArray[np.int64]
    """Whose view it is. Without an opponent this changes from step to step."""

class Step(View):
    reward: NDArray[np.float32]
    """One column per seat: 1 for a win, -1 for a loss, else 0."""
    done: NDArray[np.bool_]
    """The game ended. In an endless batch the row already shows the next one."""

class Deck(TypedDict):
    hero: str
    cards: list[str]

class Games:
    """A batch of games of one kind.

    `opponent` plays every seat but the first. Without one, you play them all.
    In an endless batch, a new game replaces each finished one at once. Otherwise
    finished games ignore their action and wait for `reset`.

    The duel takes `cards`, a file of real cards, and `decks`, the ones to deal
    from. A deck is the name of a built-in one, or a `Deck` of the file's cards.
    """

    def __init__(
        self,
        game: Literal["maumau", "duel"],
        count: int = 1,
        *,
        seed: int | None = None,
        opponent: Player | None = None,
        endless: bool = True,
        cards: str | PathLike[str] = ...,
        decks: list[str | Deck] = ...,
    ) -> None: ...
    def __len__(self) -> int: ...
    @property
    def seats(self) -> int: ...
    @property
    def actions(self) -> list[str]:
        """What each action does."""
    @property
    def numbers(self) -> dict[str, slice]:
        """Which columns of `numbers` hold what."""
    @property
    def cards(self) -> dict[str, slice]:
        """Which columns of `cards` hold what. Empty if a game has none."""
    @property
    def names(self) -> list[str]:
        """The name of each card number."""
    @property
    def traits(self) -> list[str]:
        """The columns of `features`."""
    @property
    def features(self) -> NDArray[np.float32]:
        """What is printed on each card. Look up a view with `features[view["cards"]]`."""
    def reset(self, seed: int | None = None) -> View:
        """Deal every game anew. Without a seed, the shuffles carry on."""
    def step(self, actions: ArrayLike) -> Step:
        """Play one action per game. If any is illegal, none of them happen."""
    def view(self, seat: int | None = None) -> View:
        """What one seat sees now, or in each game the seat to move."""
    def choose(self, player: Player) -> NDArray[np.int64]:
        """The action a built-in player would take in each game."""
    def search(
        self, iterations: int
    ) -> tuple[NDArray[np.float32], NDArray[np.float32]]:
        """Let the crab think about each game.

        Returns the share of its thinking that went into each action, and the
        reward it expects for the seat to move.
        """

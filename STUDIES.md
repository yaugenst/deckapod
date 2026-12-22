# Running a local Hearthstone study

This is a numerical model for comparing decisions. It can start at the opening draw or from the public facts of a position. It cannot attach to a client. Keep the underlying files on your own machine.

## Card data

Use [HearthstoneJSON's card documentation](https://hearthstonejson.com/docs/cards.html) and its [build directory](https://api.hearthstonejson.com/v1/) to obtain a local file. Choose a numeric directory, then a locale. The path pattern is `/v1/<build>/<locale>/cards.collectible.json`. Record the build and keep the original file if you want to reproduce a result.

The browser takes the original JSON directly. The CLI converts it once. These examples assume a build of 260263 and a local `data/` directory. Substitute your own number and paths.

```sh
target/release/deckapod import 260263 data/cards.collectible.json > data/pool.json
target/release/deckapod info --pool data/pool.json --decks data/decks.json
```

The archive has `schema`, `build` and `cards`. The importer accepts collectible minions, weapons, spells, heroes and locations, excluding hero skins. It skips noncollectible entries even in a full `cards.json`. It keeps IDs, numerical fields, classes, races, mechanical tags and resource information. It drops display names, card text and media references. With a raw file the browser also keeps the names and texts for its own screens, and turns [simple texts](docs/cardtext.js) into effect profiles. The CLI never sees card text, so supply profiles there.

A build number is a label supplied by the caller. The source array does not establish that it came from that build. Check the URL yourself. The browser does not ask for one. The unfiltered import spans sets.

## Decks and profiles

In the browser, paste a deck code or a list, or search for cards by name. **Load a deck file** takes exactly the same file as `--decks`. Its profiles win over the ones read from card text. Here is a deliberately small example with placeholder IDs. Replace them with IDs present in your pool. Repeat an ID for each copy.

```json
{
  "build": 260263,
  "us": {
    "hero": "Hunter",
    "cards": ["A", "B", "C", "D", "A", "B", "C", "D"]
  },
  "opponents": [
    {
      "name": "Opponent",
      "hero": "Warrior",
      "cards": ["B", "B", "C", "C", "D", "D", "A", "A"]
    }
  ],
  "profiles": {
    "A": { "grade": "base" },
    "B": { "grade": "direct", "face": 3 },
    "C": { "grade": "estimate", "draw": 1, "chance": 0.5 },
    "D": { "grade": "omitted" }
  }
}
```

Use realistic full lists for comparisons. The browser requires eight or more cards per side to leave room for opening replacements. The decks it offers as a starting point are picked from cards in your file whose text plays. Format legality, copy limits and rotation are up to you.

Only `us` and a nonempty `opponents` list are required. Optional inputs serve different purposes.

| Field | Effect |
| --- | --- |
| `build` | Reject a deck file prepared for another archive build. |
| `include` | Restrict the regular pool to an array of IDs, including generated choices. |
| `companions` | Supply extra numerical card definitions in the [archive record format](src/catalog.rs) for special cards that can appear in explicit lists but should stay out of random generation. |
| `shares` | Map opponent family names to positive weights for position inference. The weight for a family is divided among its variants. Omitted families use the smallest supplied weight, or 1 when no weights are supplied. |
| `profiles` | Map IDs to separately authored effects. Omitted profiles use the printed body and supported keywords, with missing special effects flagged on the modeled paths. |

If a source omits generation flags, a profile can supply `"poolTags":{"DONT_PICK_FROM_SUBSETS":1}` to exclude that card from ordinary generation or `"poolTags":{"OLD_GOD":1}` to place it in the corresponding special pool. When specified, this object replaces both flags for that ID.

The [effect fields](src/catalog.rs) and [resolver](src/engine/profiles.rs) include damage, healing, draw, buffs, summoned bodies and delayed or triggered effects. `base` describes a body and keywords, `direct` a modeled effect, `estimate` an approximation, and `omitted` an unsupported effect. The historical benchmark also uses `chef` for custom logic. A grade is an author's annotation. It is not proof of correctness. `"aim":"any"` or `"aim":"minion"` lets a line name the target of a damage, freeze, silence or removal effect. Without a named target the engine picks one.

## Compare strategies

```sh
echo '{"trials":512,"horizon":20,"opponent":"pressure","seed":1967,"trace":true}' |
  target/release/deckapod selfplay - --pool data/pool.json --decks data/decks.json
```

Self-play samples uniformly among eligible lists, then gives every strategy the same seat and starting randomness in that trial. `vs` filters by class. `family` filters by list name. `first` forces a seat if set, otherwise the starting seat alternates. Some opening effects override it. The default compares `balanced`, `pressure` and `control` with a curve-based keep policy. To compare opening choices, pass a `strategies` array such as `[{"style":"balanced","keep":"all"},{"style":"balanced","keep":"curve"}]`.

## Compare lines

An example with only public board stats and no cards in hand works without knowing specific card IDs. Use the opposing class in your deck file.

```sh
echo '{"vs":"Warrior","turn":4,"mana":4,"next":4,"self":22,"life":18,"n":3,"mine":["3/2"],"theirs":["2/2"],"hand":[],"seen":[],"used":[],"lines":["a1>0 end","a1>1 end","auto"],"trials":128,"horizon":3,"trace":true}' |
  target/release/deckapod run --pool data/pool.json --decks data/decks.json
```

* `self` and `life` give your health and theirs. The CLI also accepts `[health,armor]`. `next` is the opponent's next crystal count. `n` counts unknown natural cards in the opponent's hand.
* `hand`, `mine` and `theirs` give your cards and the two boards in order. Prefer IDs. Use `3/2t` for a 3/2 with Taunt or `2/1x` for a spent 2/1. `ID@3/2t` supplies displayed stats and flags for a named unit.
* `used` removes your previously spent cards. Leave out your current hand and board. Prefix a generated card with `+` to keep it from consuming a starting copy.
* `seen` records enemy cards known to have come from their deck, including identifiable board cards. `cues` describes membership evidence without spending a copy. `watch` asks for probabilities of holding specific cards now and after drawing.
* `lines` is optional. The engine can propose first actions. For an explicit line, slots are one-based in the original position. `1 4 combat` plays the original first and fourth cards and then attacks. `a1>2` attacks the second opposing unit with your first. Target `0` means the enemy hero. `power` uses the hero power and `h>0` attacks with your hero. `p1>0` attacks the enemy hero with the minion that the same line played from the first card. Finish with `end`, `combat` or `auto`. A missing ending uses automatic play. A step that turns out illegal in some deal stops the run, unless `lenient` skips it.
* `horizon` counts reply rounds. Zero stops after the proposed turn. Each round adds an opponent turn and a following friendly turn. `style` and `opponent` control follow-up policies.

Two more requests serve a table that a person plays on. Both take the same `--pool` and `--decks`.

* `{"scenario":true,"seed":7}` plays a game between the lists up to one of your turns and returns it as a `position` for the request above. `turn` picks the turn. Boards where the first move matters are preferred.
* A position with `"explore":true` returns the table after the steps of its first line, with everything that can still act and its legal targets. It follows the first sampled deal and does not compare anything.

With `"frames":true` a trace also holds the full table after every step.

To inspect opponent weights without playing, omit `turn` and send `vs`, any `seen` or `cues` and optionally `watch` and `n`. A three- or four-card `offer` also produces opening keep slots. Inference models observed copies as uniform draws. An opponent choosing when to play those cards can bias that estimate. If no exact list matches, inspect the warnings.

The [request parser](src/request.rs) is the authoritative list of fields. A browser export captures a request and report. It excludes your database and the separate deck file. Keep those with the result.

## Interpreting a report

Rows are ranked by mean score. A row's `vs_best.gap` uses the same units as its score. Multiply by 100 for percentage points when the game scores wins. `margin` is 1.96 times the standard error of paired differences. `changes` counts trials with different scores. Exact cribbage has no sampling error under its discard assumption.

Always inspect `open` and the horizon. For positions, `first` separates immediate wins, deaths on the first reply, full clears of a nonempty board and wins by your next turn. `estimated` and `omitted` count affected trials and can overlap. `gaps` identifies flagged cards. The first-trial event trace omits private draws. Zero flags cannot establish complete rules coverage.

## Replaying a private benchmark

An optional native adapter reads a local study directory with `pool/standard.json`, `pool/fabled.json`, `strategy/profiles/*.json`, `meta/opponents.json` and `meta/variants.json`. It selects the historical Chef Druid list. Replays and regression tests also use `play/games.jsonl`. These files are never distributed with the project.

```sh
export DECKAPOD_DATA=/path/to/local/study
target/release/deckapod bench
target/release/deckapod replay 35 22 --trace
cargo test --locked --release -- --include-ignored
```

The benchmark reports elapsed time and the number of simulated continuations. It does not measure live play. Reproducing saved inputs and opponent weights is a separate check from predicting an actual game.

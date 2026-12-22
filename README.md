<p align="center">
  <img src="docs/deckapod.png" alt="A suspiciously confident crab hiding three cards" width="210">
</p>

<h1 align="center">Deckapod</h1>
<p align="center"><em>Two claws. Five cards. A statistically significant problem.</em></p>
<p align="center"><strong><a href="https://yaugenst.github.io/deckapod/">Play in your browser</a></strong> · <a href="https://yaugenst.github.io/deckapod/Deckapod.zip">Download offline</a> · <a href="LICENSE">MIT license</a></p>

**Deckapod is a card game engine written in Rust.** A game brings its rules. The engine redeals whatever a player can't see, plays the possible moves out thousands of times and shows which one holds up.

**The games on [the site](https://yaugenst.github.io/deckapod/) are examples of what you can do with it.** They range from a single blackjack decision to full duels, and all of them run on this one engine. Play them, study them, lose a few to a crab. To add a game of your own, look [inside the shell](#inside-the-shell).

You can misplay a hand once. The crab can misplay it 8,192 times and put error bars on it.

## Take a seat

Open [the examples](https://yaugenst.github.io/deckapod/) and pick a game. **[Mau-Mau](https://yaugenst.github.io/deckapod/#maumau)** is a full game against the crab, which counts cards but never looks at yours. Sevens draw two and add up, eights skip, and Jacks pick the suit.

**[High Tide](https://yaugenst.github.io/deckapod/#tide)** is a run of your own. Pile up poker hands against 18 rising tides. Between them the crab sells you shells that change what your hands are worth, and what the other shells do. It plays the same cards at the next table, so bad luck is no excuse.

**[Deep Dive](https://yaugenst.github.io/deckapod/#dive)** takes a small deck down a sunken ship, room by room, and the deck grows on the way. The crab commands everything that lives there. You always see what it has ordered next, which helps less than you'd think. At the bottom you meet the crab itself.

Every table has the same analysis beside it. Make your move, and it shows what the others were worth. Tick **Show before I move** if you'd rather know first. Your moves stay listed with what each one cost you.

The smaller tables ask for one decision a hand. Make your move and watch the first deal play out. The ranking shows what the move was worth over every deal. Open a line for the margin and the trace. **Set hand** lets you reconstruct the one you have been arguing about since Tuesday.

| Game | What you can compare | What's assumed |
| --- | --- | --- |
| [Five-card draw](https://yaugenst.github.io/deckapod/#draw) | All 26 ways to discard up to three cards, including standing pat | You draw first. One opponent follows a fixed keep policy. One showdown, no betting. |
| [Blackjack](https://yaugenst.github.io/deckapod/#blackjack) | Stand, hit once, or hit and keep drawing toward 17 or 19 | One deck, no peek. Choose the dealer's soft 17 rule. No splits, doubles, insurance or stakes. |
| [Cribbage](https://yaugenst.github.io/deckapod/#cribbage) | All 15 pairs you could send to either crib | Hand, signed crib and heels. Uniform opponent discards. No opponent hand score or pegging. |
| [Hearthstone](https://yaugenst.github.io/deckapod/#hearthstone) | Every move of a real match against the crab | Bring a local card file. Many card texts play in full, the rest in part or not at all, and each card says which. |

## Duel the crab

[The duel](https://yaugenst.github.io/deckapod/#duel) is a full game against the computer. Build a board, protect your hero and take theirs from 30 health to zero. *Low Tide*, its original set, has four 30-card decks to choose from.

* **Red Claw** floods the shore with crabs.
* **Storm Callers** chain spells and burn.
* **Deep Wardens** hide behind walls until the whales arrive.
* **Ghost Fleet** profits from its own losses.

### Riptide

[Riptide](https://yaugenst.github.io/deckapod/#riptide) is a duel in which nothing is certain until both sides let it happen. Lands pay for everything. A spell waits on the stack, where the other side can answer it, even with another answer. You choose who attacks, but never who blocks. Five 40-card decks come from an original set of 72 cards.

* **Gull Patrol** flies over everything and says no to the rest.
* **Night Watch** leaves nothing alive and wins while nobody is looking.
* **Fire Ship** burns everything aboard, crew included.
* **Reef Breakers** grow large and settle the rest in person.
* **Spring Fleet** is many small sails, all at once.

The crab holds cards back for your turn too. If it leaves lands open and says nothing, that may be a reason. Or it may just like the look of it.

### At both tables

Drag cards or click them. The crab watches what you're holding, names its creatures and takes their deaths personally. When it's losing, it may help itself to one extra card in the first duel. Click that card in time and it has to put it back, or forbid it before the match. There you can also give it a style: a **brawler** goes for you, a **bouncer** clears the table first. The analysis ranks every move you could have made, but those numbers are the crab's own estimates, so don't argue over a point or two. The crab never looks at your hand or at either deck's order. It guesses them, thousands of times, from what it could have seen.

An unfinished match stays in your browser's storage so you can resume it. It never leaves your machine.

## Behind the curtain

The browser runs the engine in a WebAssembly worker. The site has no backend, telemetry, browser extension or live game connection. The app reads your card file on your device and keeps a copy in the browser until you choose **Forget it**. Exported JSON stays wherever you save it.

## Run it offline

[Download the offline edition](https://yaugenst.github.io/deckapod/Deckapod.zip), unzip it and open `Deckapod.html`. The engine, artwork and license notices travel with the file. Any card database you choose remains separate.

To run from source, follow [Build and check](#build-and-check) below. Open `output/Deckapod.html` directly, or serve the built site from the repository root and open [localhost](http://127.0.0.1:8000/).

```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory docs
```

## A deal from the command line

With [rustup](https://rustup.rs/) installed, build the CLI and try the same draw hand as the browser.

```sh
cargo build --release --locked
target/release/deckapod demo --trace
```

Or pipe a request into `run`. Card codes use ranks `A23456789TJQK` and suits `CDHS`. Leave out `hand` to deal from the seed.

```sh
echo '{"game":"blackjack","hand":["9C","7H"],"dealer":"TS","trials":2048,"seed":1967}' |
  target/release/deckapod run --trace

echo '{"game":"cribbage","hand":["5C","5D","6H","7S","8D","JC"],"own":false,"exact":true}' |
  target/release/deckapod run
```

The second hand is worth trying twice. Give the crib to the other player and the leading discard is **8♦ J♣**. Give it to yourself and the answer changes to **5♣ J♣**. Exact mode checks all 45,540 combinations of two unseen cards and a distinct starter for each discard.

Mau-Mau takes the moves so far and answers with the position, plus the crab's `reply` when it is to move. Add `--trace` for its estimates. With `"rank": 2000` in the request, your own turn comes with every legal move compared over 2,000 playouts each.

```sh
echo '{"game":"maumau","seed":1967,"first":"crab","moves":[]}' | target/release/deckapod run --trace
```

`run` accepts one JSON object or a batch of them. A browser export contains the input in `request` and the full result in `report`. Feed just `request` back to the CLI to replay it. Keep the same engine build, data and deck lists for reproducible results.

## Teach a machine to play

[The Python package](python/README.md) runs thousands of games at once for reinforcement learning, with [Gymnasium](https://gymnasium.farama.org/) and [PettingZoo](https://pettingzoo.farama.org/) interfaces. Mau-Mau and the duel are in it, against the crab or against yourself.

```sh
pip install "git+https://github.com/yaugenst/deckapod#subdirectory=python"
```

```python
import gymnasium, deckapod.gym

envs = gymnasium.make_vec("deckapod/MauMau-v0", num_envs=1024, opponent="instinct")
```

A [learner in one file](python/examples/ppo.py) goes from nothing to beating that opponent more often than not in about two minutes. The crab says it was having an off day.

## Bring your own Hearthstone data

1. Save [the latest card list](https://api.hearthstonejson.com/v1/latest/enUS/cards.collectible.json) from [HearthstoneJSON](https://hearthstonejson.com/docs/cards.html), or pick [another build](https://api.hearthstonejson.com/v1/). The duel needs the English one.
2. Open **Hearthstone** and drop the file on the page.
3. Pick one of nine classic decks, or choose **Add your own** and paste a deck code or search for cards. Then deal, and play the crab with weapons, secrets and hero powers.

The engine reads the English card texts and turns them into rules. A dot marks how much of each card plays. The card itself names any sentence that doesn't, and a card that can't be played at all stays out of your deck. Nothing checks deck legality.

**Study a single board or a matchup** opens the older simulator, which has rules of its own and reads fewer card texts. Click cards, minions and targets to build a turn, then choose **See how it does**. **Watch a game** replays a simulated game step by step, **Edit board** sets up a position of your own and **Matchup** runs two decks against each other over whole games.

Keep your own data, deck lists and effect profiles outside version control. See the [study guide](STUDIES.md) for the CLI, profiles, position format and limits.

## How to read an argument with a crab

Each trial starts from one hidden deal. Every candidate gets a separate copy. A win scores 1, a loss 0, and a tie or unfinished game ½. Cribbage uses net points. A short horizon with many unfinished positions can make very different lines look identical.

The gap compares a move with the leader **on the same deals**. The approximate 95% margin describes sampling noise in that difference. Selecting a leader from many lines adds uncertainty. The margin cannot measure missing rules, a weak opponent model or the probability of winning on a live ladder. Try another seed and check how many trials scored differently.

## Inside the shell

The [paired runner](src/paired.rs) knows how to deal, copy a world, score alternatives and accumulate paired differences. Each game owns its rules, state, legal choices and definition of a good outcome. It needn't have two players, a mana pool or even turns.

* [Classic cards](src/classic/) share a deck and parsing. Each game has its own typed decisions and evaluator.
* [The hidden-card search](src/search.rs) picks moves in full games such as [Mau-Mau](src/classic/maumau.rs). It redeals what a player cannot see before every playout. A game only supplies its rules and a rough instinct.
* [The combat model](src/engine/) resolves actions and effects. [Policies](src/policy.rs) choose from a [visible view](src/view.rs) that excludes hidden cards.
* [The duel](src/duel/) is driven by data. [A card](cards/low-tide.json) lists its effects, and the same list runs the rules and writes the text on the card.
* [The card reader](src/duel/reader.rs) turns the printed text of a card file into the same kind of entry, and says which sentence stopped it. [The importer](src/duel/import.rs) builds a playable library from the result. Hero powers, tokens and nine classic decks, as lists of card ids, are in [a small file of our own](cards/classic.json).
* [The search](src/search.rs) plays any game that can name its legal moves, apply one and redeal what a player cannot see. It handles one or more players and doesn't assume that turns alternate.
* [Riptide](src/riptide/) adds what the duel can do without: a stack, a right to answer that goes back and forth, and attacks and blocks that are named together. The search walks into such a set one creature at a time and plays it as a whole. [Its cards](cards/riptide.json) are data as well.
* [High Tide](src/tide/) is driven by data too. [A shell](cards/high-tide.json) lists when it acts and what it does, and shells act on each other from left to right. [The crab](src/tide/weigh.rs) plays its most promising moves out on the same reshuffled decks and keeps the one that beats the most tides.
* [Deep Dive](src/dive/) has two players who make different moves. You play cards, and the crab picks what each creature does next. [Its plans](src/dive/brain.rs) come from the shared search. [Your moves](src/dive/weigh.rs) are played out on the same luck and weighed by the health they leave you with, or by the rooms you get to see. [Cards, finds, creatures and deals](cards/deep-dive.json) are data.
* [The learning layer](src/learn.rs) turns positions into numbers and moves into a fixed list, and runs a batch of games in parallel. It only shows what a player could see, which a test checks by dealing the hidden cards again. [Python](python/src/lib.rs) just passes the arrays on.
* [Native CLI](src/main.rs) and [browser worker](docs/worker.js) use the same Rust scoring code. Native trials run in parallel. The web worker folds them in order.

To add a card to the duel, add an entry to the set. The engine checks it when it loads. New mechanics go in the [card language](src/duel/cards.rs), the [resolver](src/duel/rules.rs) and the [text writer](src/duel/text.rs). Then see what the crab makes of it.

```sh
target/release/deckapod duel arena 1500 instinct 100   # Think for 1,500 iterations a move, or play on instinct
target/release/deckapod duel arena 200~brawler 200     # What does a style cost?
target/release/deckapod duel match 0 2 1967            # Watch deck 0 play deck 2
target/release/deckapod duel tune                      # Refit the crab's judgment on its own games
```

Riptide, High Tide and Deep Dive have benches of their own.

```sh
target/release/deckapod riptide arena 200 instinct 200 # Does looking ahead pay?
target/release/deckapod riptide watch 200 0 2 1967     # Every move of one match, deck 0 against deck 2
target/release/deckapod tide runs weigh/60 100         # How many tides does the sharp crab beat?
target/release/deckapod tide gifts instinct 1000       # What is each shell worth to a new run?
target/release/deckapod tide watch 60 1967             # Every move of one run
target/release/deckapod dive runs 100/60 25 200        # How deep does a careful diver get against the sharp crab?
target/release/deckapod dive watch 100/60 25 1967      # Every move of one dive
```

After each move of a duel the engine also names the [moments](src/duel/moments.rs) worth a remark, such as a lopsided fight, a missed win or a card the crab had been dreading. The page's crab reacts to those. It can also be given a temper, which is a preference among moves of nearly equal worth.

Real cards work in the same commands. The file stays on your disk.

```sh
target/release/deckapod duel read cards.json                   # Compare each printed text with what the duel plays
target/release/deckapod duel --cards cards.json arena 200 instinct 72
```

`arena` reports the score of the first player with a 95% margin, how each deck fared and whether the crab's forecasts came true.

To add a different kind of study, start with `paired::compare` or `paired::visit`. Write the game's own deal and play functions. Reuse the classic deck only if the rules call for it. Register its browser entry in [the game library](docs/catalog.js) and supply its own controls.

A game you play rather than study brings its own screen. Give its library entry a `load` function that imports a module exporting `mount(root, { ask })`. It draws inside `root`, starts with its own `h1` and returns `{ unmount() }`, which the page calls when you leave. `ask` sends a message to the worker. Everything happens on the page, so there are no dialogs. Link its stylesheet from `index.html` and the offline build will pick it up.

## Speak another language

The site is written in English, in place. Scripts wrap what people read in `` t`Take ${n}.` `` from [text.js](docs/text.js), and sentences from the engine go through `translate`. `index.html` needs no markup, since its texts are matched when the page loads. Pass numbers as numbers and they come out the way the language writes them.

Every other language is one file in [docs/lang](docs/lang/) that maps the English to its own words. To add one:

1. List it in `languages` at the top of [text.js](docs/text.js), with `draft: true`.
2. Create its file with the exports of [de.js](docs/lang/de.js). `letters` holds the corners of the court cards, so a German Jack shows a B.
3. Run `npm run words fr` after a build. It prints every text without a translation, ready to paste, every translation the site no longer uses, and every card whose text no longer fits.
4. Give the crab a voice. Its lines are in [docs/voice](docs/voice/), one file per language, listed in [talk.js](docs/talk.js). Write new jokes instead of translating the old ones. There can be more or fewer of them, as long as it has something to say on every occasion.
5. Open the site with `?lang=fr`. When it reads well, remove `draft` to offer it in the header and to browsers set to that language.

A translation is a text with `{0}` for the first value. Where grammar needs more, use one text per plural form, such as `{ one, few, other }`, or a function of the values. Anything missing falls back to English. The text on the duel's cards comes from their effects, so a changed effect asks for a new translation instead of keeping a wrong one. `npm test` fails on a missing or outdated text, unless the language is still a draft.

## Build and check

The crab checks every pull request with [GitHub Actions](https://github.com/yaugenst/deckapod/actions/workflows/ci.yml). To run the same checks locally, install rustup, Node 24, Google Chrome and ShellCheck. [The toolchain file](rust-toolchain.toml) selects the compiler, Rust components and WebAssembly target.

```sh
cargo install wasm-bindgen-cli --version 0.2.128 --locked
npm ci --ignore-scripts
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --lib --target wasm32-unknown-unknown -- -D warnings
cargo test --locked
npm run lint
shellcheck scripts/build-web.sh
./scripts/build-web.sh
cargo build --release --locked
npm test
```

The Python package has [checks of its own](python/README.md#work-on-it).

`npm run format` applies Rust and web formatting and safe lint fixes. Biome checks the JavaScript, HTML and CSS sources. The generated bindings in `docs/engine/` belong to wasm-bindgen.

`npm test` compares full native and WebAssembly reports and a complete duel, builds the single-file app and tests both browser entry points. All public checks run on classic hands and synthetic inputs. Private regression data is optional and stays outside the repository.

Open a pull request against `main`. Resolve review threads, keep the branch up to date and wait for **Rust checks** and **Web checks** before merging. Squash and rebase are both available.

After both checks pass on `main`, GitHub Pages publishes the tested site and offline download. WebAssembly, bindings and license notices are generated by `./scripts/build-web.sh`. Run `npm run offline` after rebuilding to refresh the single-file app.

## House rules

Deckapod’s original code is available under the [MIT license](LICENSE). The browser build includes [third-party notices](https://yaugenst.github.io/deckapod/licenses.txt). Bring your own card data under its own terms.

The classic variants draw on Pagat's [poker](https://www.pagat.com/poker/variants/5draw.html), [blackjack](https://www.pagat.com/banking/blackjack.html) and [cribbage](https://www.pagat.com/adders/crib6.html) references. The Mau-Mau table uses common German house rules. [HearthSim](https://hearthsim.info/simulators/) maintains a useful list of related projects.

Deckapod is independent and unaffiliated with Blizzard Entertainment, HearthSim or HearthstoneJSON. Hearthstone belongs to Blizzard Entertainment. No third-party card database, card text, game art or audio is distributed here. Check the applicable terms and database rights before distributing data or publishing a build.

The crab has declined to comment on the allegations of card counting.

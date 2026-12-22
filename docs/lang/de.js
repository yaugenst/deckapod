// German. The keys are the English texts, letter for letter, and {0} stands for
// the first value. A key that no longer matches falls back to English and fails
// `npm run words`, so nothing here can go stale unnoticed.

// Card corners: Bube, Dame, König, Ass.
export const letters = { J: "B", Q: "D" };

export const words = {
  // Every page
  "Compare card plays on the same hidden deals. Try five-card draw, blackjack or cribbage with a Rust simulator that runs in your browser.":
    "Spiel Karten gegen eine Krabbe oder finde heraus, was dein Zug wirklich wert war. Mit Mau-Mau, Poker, Blackjack, Cribbage und mehr, direkt im Browser.",
  Games: "Spiele",
  Language: "Sprache",
  "How it works": "So geht’s",
  Licenses: "Lizenzen",
  "· Independent project. No affiliation with Blizzard Entertainment.":
    "· Unabhängiges Projekt, ohne Verbindung zu Blizzard Entertainment.",
  "Everything runs on this device": "Alles läuft auf deinem Gerät",
  "{0} could not start. {1}": "{0} konnte nicht starten. {1}",
  "The simulation worker could not start. Serve the site over HTTP and reload.":
    "Der Simulator konnte nicht starten. Ruf die Seite über HTTP auf und lade sie neu.",

  // Cards
  spades: "Pik",
  diamonds: "Karo",
  hearts: "Herz",
  clubs: "Kreuz",
  Ace: "Ass",
  Jack: "Bube",
  Queen: "Dame",
  King: "König",
  "{0} of {1}": "{1} {0}",

  // Front page
  "Pick a game": "Such dir ein Spiel aus",
  "Take on the crab, or study one decision: it deals the same hidden cards to every move you could make, plays them all out and shows how much your choice mattered.":
    "Tritt gegen die Krabbe an oder nimm eine einzelne Entscheidung unter die Lupe. Dabei bekommt jeder mögliche Zug dieselben verdeckten Karten und wird zu Ende gespielt. So siehst du, wie viel deine Wahl ausgemacht hat.",

  // A table and its settings
  "Five-card draw": "Five Card Draw",
  "Set hand": "Hand festlegen",
  "Deal again": "Neu geben",
  "Loading the simulator…": "Der Simulator lädt …",
  "Set your hand": "Leg deine Hand fest",
  Cancel: "Abbrechen",
  Clear: "Leeren",
  "Use this hand": "Diese Hand spielen",
  "Simulation settings": "Einstellungen der Simulation",
  "Deals to simulate": "Durchgänge",
  Crib: "Crib",
  Theirs: "Gehört der Krabbe",
  Yours: "Gehört dir",
  "Soft 17": "Soft 17",
  "Dealer stands": "Dealer bleibt stehen",
  "Dealer hits": "Dealer zieht",
  "Opponent deck": "Gegnerisches Deck",
  "AI for you": "KI für dich",
  "AI against you": "KI gegen dich",
  Balanced: "Ausgewogen",
  Control: "Kontrolle",
  Pressure: "Druck",
  "First player": "Wer beginnt",
  Alternate: "Abwechselnd",
  You: "Du",
  Opponent: "Gegner",
  "Rounds to play on": "Runden danach",
  "Fewer rounds": "Weniger Runden",
  "More rounds": "Mehr Runden",
  Seed: "Startwert",
  "Shuffle the hidden cards again": "Verdeckte Karten neu mischen",
  "Count all 45,540 combinations": "Alle 45.540 Kombinationen durchzählen",

  // Results
  Results: "Ergebnis",
  "Hide until I play": "Erst nach meinem Zug zeigen",
  "Starting…": "Es geht los …",
  "Play your move to turn the results over.": "Mach deinen Zug, dann wird das Ergebnis aufgedeckt.",
  Win: "Sieg",
  Tie: "Unentschieden",
  Loss: "Niederlage",
  "Show all lines": "Alle Züge zeigen",
  "Reading the results": "Was die Zahlen bedeuten",
  "Export JSON": "JSON exportieren",

  // Hearthstone: file and decks
  "Play a turn": "Zug spielen",
  Matchup: "Duell der Decks",
  Decks: "Decks",
  "Bring your own cards": "Bring deine Karten mit",
  "Drop a card file and you land on a board with two sample decks. You can swap in your own decks at any time.":
    "Zieh eine Kartendatei hierher und du sitzt sofort an einem Spielfeld mit zwei Beispieldecks. Deine eigenen Decks kannst du jederzeit einsetzen.",
  "Drop your card file here, or choose it": "Kartendatei hierher ziehen oder auswählen",
  "cards.collectible.json from HearthstoneJSON": "cards.collectible.json von HearthstoneJSON",
  "Card file": "Kartendatei",
  "The file is read on this device and never sent anywhere. This browser keeps a copy so you don’t have to choose it again. You can remove it under Decks.":
    "Die Datei wird nur auf deinem Gerät gelesen und nirgendwohin geschickt. Dieser Browser behält eine Kopie, damit du sie nicht noch einmal auswählen musst. Unter „Decks“ kannst du sie wieder entfernen.",
  "Change file": "Andere Datei",
  "Forget it": "Datei vergessen",
  "Plays as printed": "Spielt sich wie aufgedruckt",
  "Plays roughly": "Spielt sich ungefähr so",
  "Only its stats and keywords count": "Nur Werte und Schlüsselwörter zählen",
  "Load a deck file": "Deckdatei laden",
  "Deck file": "Deckdatei",
  "Play with these decks": "Mit diesen Decks spielen",
  "Where to get the file": "Woher du die Datei bekommst",
  'Open <a href="https://api.hearthstonejson.com/v1/latest/enUS/cards.collectible.json" target="_blank" rel="noopener noreferrer">the latest card list</a> and save it, or pick <a href="https://api.hearthstonejson.com/v1/" target="_blank" rel="noopener noreferrer">another build or language</a>.':
    'Öffne <a href="https://api.hearthstonejson.com/v1/latest/enUS/cards.collectible.json" target="_blank" rel="noopener noreferrer">die neueste Kartenliste</a> und speichere sie. Du kannst auch <a href="https://api.hearthstonejson.com/v1/" target="_blank" rel="noopener noreferrer">eine andere Version</a> nehmen. Nimm die englische Liste (enUS), denn der Simulator versteht nur englische Kartentexte.',
  "Drop the saved file here.": "Zieh die gespeicherte Datei hierher.",
  "The simulator plays stats, keywords and simple card texts. It marks every card whose text it leaves out.":
    "Der Simulator beherrscht Werte, Schlüsselwörter und einfache Kartentexte. Karten, deren Text er auslässt, sind markiert.",

  // Hearthstone: setting up a board
  "Edit the board": "Spielfeld bearbeiten",
  Turn: "Zug",
  "Your mana": "Dein Mana",
  Class: "Klasse",
  Health: "Leben",
  Armor: "Rüstung",
  "Cards in hand": "Handkarten",
  "Mana next turn": "Mana im nächsten Zug",
  More: "Mehr",
  "Turns to compare, in shorthand": "Züge zum Vergleichen, in Kurzform",
  "One turn per line. <code>2</code> plays your second card, <code>2&gt;1</code> aims it at their first minion and <code>a1&gt;0</code> attacks the hero with your first minion. <code>p2&gt;0</code> attacks with the minion you just played, <code>h&gt;0</code> with your hero. Add <code>power</code>, and finish with <code>end</code>, <code>combat</code> or <code>auto</code>.":
    "Ein Zug pro Zeile. <code>2</code> spielt deine zweite Karte, <code>2&gt;1</code> spielt sie auf den ersten gegnerischen Diener, und mit <code>a1&gt;0</code> greift dein erster Diener den Helden an. <code>p2&gt;0</code> greift mit dem gerade gespielten Diener an, <code>h&gt;0</code> mit deinem Helden. <code>power</code> ist die Heldenfähigkeit. Am Ende steht <code>end</code> (Zug beenden), <code>combat</code> (nur noch angreifen) oder <code>auto</code> (die KI spielt weiter).",
  "Other fields, as JSON": "Weitere Felder als JSON",
  "Use this board": "Dieses Spielfeld nehmen",

  // Guide
  "One deal, several decisions": "Einmal austeilen, mehrmals entscheiden",
  "Each trial gives every line the same starting hands, shuffled decks and random seed. Strategies see their own hand and the public board. The order of later random events can change as play diverges.":
    "In jedem Durchgang bekommt jeder Zug dieselben Starthände, dieselben gemischten Decks und denselben Startwert für den Zufall. Jede Strategie kennt nur die eigene Hand und was offen auf dem Tisch liegt. Sobald sich die Partien unterscheiden, kann auch der Zufall anders ausfallen.",
  "Playing against the crab": "Gegen die Krabbe spielen",
  "<b>Mau-Mau</b> is a full round for two on a 32-card deck. The crab sees its own hand and every card played so far, never yours. For each move it deals the missing cards 4,000 different ways and plays the round out. You can always draw instead of playing, and a card you draw may be played at once. Sevens add up, and paying for them does not cost your turn. The first card turned up has no effect. When the stock runs out, the pile is shuffled back in.":
    "<b>Mau-Mau</b> spielt ihr zu zweit mit 32 Karten. Die Krabbe kennt ihre eigene Hand und jede gespielte Karte, aber nie deine Hand. Vor jedem Zug verteilt sie die fehlenden Karten auf 4.000 verschiedene Arten und spielt die Runde zu Ende. Du darfst immer ziehen statt zu legen, und eine gezogene Karte darfst du sofort spielen. Siebenen addieren sich, und nach dem Ziehen bist du trotzdem noch dran. Die erste aufgedeckte Karte hat keine Wirkung. Ist der Stapel leer, wird die Ablage neu gemischt.",
  "What each study measures": "Was hier genau verglichen wird",
  "<b>Five-card draw</b> compares standing pat and every discard of up to three cards. You draw first. Your opponent keeps a straight or better, repeated ranks, four to a flush, four consecutive ranks open at both ends, or the two highest cards, in that order. One showdown, no betting.":
    "<b>Five Card Draw</b> vergleicht jeden Tausch von bis zu drei Karten und den Fall, dass du alles behältst. Du tauschst zuerst. Die Krabbe behält eine Straße oder etwas Besseres, sonst gleiche Werte, vier Karten einer Farbe, vier aufeinanderfolgende Werte mit zwei offenen Enden oder ihre beiden höchsten Karten, in dieser Reihenfolge. Danach wird aufgedeckt, ohne Einsätze.",
  "<b>Blackjack</b> uses one deck and an unknown hole card. You can compare standing with several hit policies. A two-card natural beats an ordinary 21. Ties push. No splits, doubles, insurance or stakes.":
    "<b>Blackjack</b> läuft mit einem Deck und einer verdeckten Karte beim Dealer. Du kannst Stehenbleiben mit mehreren Arten zu ziehen vergleichen. Ein Blackjack aus zwei Karten schlägt eine gewöhnliche 21. Gleichstand ist unentschieden. Teilen, Verdoppeln, Versicherung und Einsätze gibt es nicht.",
  "<b>Cribbage</b> compares the net value of your hand and the crib, including heels. The other player contributes two uniformly random unseen cards. Opponent hand points and pegging are excluded. The exact option enumerates every possible opposing pair and starter.":
    "<b>Cribbage</b> vergleicht, was deine Hand und der Crib unterm Strich bringen, einschließlich Heels. Die Krabbe legt zwei zufällige Karten dazu. Ihre Handpunkte und das Auslegen zählen nicht. Auf Wunsch werden alle möglichen Kartenpaare und Starterkarten durchgezählt.",
  "<b>Hearthstone</b> uses your own card file. It deals a board from a simulated game, tries your turn and the other opening moves against the same hidden cards, and lets the computer play on for both sides. One round is the opponent’s turn and your next one. With zero rounds only this turn counts. A matchup plays whole games between two decks.":
    "<b>Hearthstone</b> nutzt deine eigene Kartendatei. Du bekommst ein Spielfeld aus einer simulierten Partie. Dein Zug und die anderen möglichen ersten Züge treten gegen dieselben verdeckten Karten an, danach spielt der Computer für beide Seiten weiter. Eine Runde besteht aus dem gegnerischen Zug und deinem nächsten. Bei null Runden zählt nur dieser eine Zug. Im Duell der Decks laufen ganze Partien.",
  "Scores and uncertainty": "Punkte und Unsicherheit",
  "Wins earn one point, losses zero, and draws and unfinished trials half a point. The score is the average, expressed as a percentage. Open a row to see counts, the paired difference from the leader and the first trial.":
    "Ein Sieg zählt einen Punkt, eine Niederlage null, Unentschieden und offene Partien einen halben. Angezeigt wird der Durchschnitt in Prozent. Klapp eine Zeile auf, dann siehst du die genauen Zahlen, den Abstand zum besten Zug und den ersten Durchgang.",
  "The approximate 95% margin covers sampling noise for a pair of lines. Picking a winner from many lines adds uncertainty. Repeat a close result with a different seed and test a different opponent policy.":
    "Die 95-%-Spanne ist eine Näherung und beschreibt den Zufall beim Vergleich zweier Züge. Wer aus vielen Zügen den besten herauspickt, hat zusätzliche Unsicherheit. Wiederhol ein knappes Ergebnis mit einem anderen Startwert und probier einen anderen Gegner aus.",
  "Model limits": "Grenzen des Modells",
  "Balanced mixes development and trades. Control prefers removing threats. Pressure favors hero damage. These are heuristics. Neither the score nor its margin predicts a live win rate.":
    "„Ausgewogen“ baut das Spielfeld auf und tauscht ab. „Kontrolle“ räumt lieber Bedrohungen weg. „Druck“ geht auf den Helden. Das sind Faustregeln. Weder die Punkte noch die Spanne sagen voraus, wie oft du in echten Partien gewinnst.",
  "For Hearthstone, stats, keywords and simple card texts play. A full dot means the card plays as printed, half a dot that part of it is simplified, and an empty dot that its text is skipped. The results name the skipped cards that came up. Even without such a note, the rules are not complete.":
    "Bei Hearthstone zählen Werte, Schlüsselwörter und einfache Kartentexte. Ein voller Punkt heißt, dass sich die Karte wie aufgedruckt spielt. Bei einem halben ist ein Teil vereinfacht, bei einem leeren wird der Text ausgelassen. Das Ergebnis nennt die ausgelassenen Karten, die vorkamen. Auch ohne so einen Hinweis sind die Regeln nicht vollständig.",
  "On this device": "Auf deinem Gerät",
  "Rust runs in a WebAssembly worker. Your card file never leaves this device. The browser keeps a copy for your next visit until you choose Forget it under Decks. The crab has no cloud account.":
    "Der Simulator ist in Rust geschrieben und läuft als WebAssembly direkt in deinem Browser. Deine Kartendatei verlässt dieses Gerät nie. Der Browser behält eine Kopie für deinen nächsten Besuch, bis du unter „Decks“ auf „Datei vergessen“ klickst. Die Krabbe hat kein Cloud-Konto.",
};

// What the engine says about the classic games.
export const engine = {
  "High card": "Höchste Karte",
  "One pair": "Ein Paar",
  "Two pair": "Zwei Paare",
  "Three of a kind": "Drilling",
  Straight: "Straße",
  Flush: "Flush",
  "Full house": "Full House",
  "Four of a kind": "Vierling",
  "Straight flush": "Straight Flush",
  "Royal flush": "Royal Flush",
  "Stand pat": "Alles behalten",
  "Discard {0}": "{0} abwerfen",
  "You win.": "Du gewinnst.",
  "Opponent wins.": "Die Krabbe gewinnt.",
  "Tie.": "Unentschieden.",
  "You drew {0} · {1} · {2}": "Du hast {0} gezogen · {1} · {2}",
  "Opponent drew {0} · {1} · {2}": "Die Krabbe hat {0} gezogen · {1} · {2}",

  Stand: "Stehen bleiben",
  "Hit once and stand": "Eine Karte, dann stehen bleiben",
  "Hit, then draw to {0}": "Eine Karte, dann ziehen bis {0}",
  "soft {0}": "Soft {0}",
  "You start on {0}. The dealer shows {1}.": "Du beginnst mit {0}. Der Dealer zeigt {1}.",
  "You draw {0} for {1}.": "Du ziehst {0} und hast {1}.",
  "You bust. The dealer does not draw.": "Du hast dich überkauft. Der Dealer zieht nicht mehr.",
  "You bust.": "Überkauft.",
  "You have a natural.": "Du hast einen Blackjack.",
  "You stand on {0}.": "Du bleibst bei {0} stehen.",
  "The dealer reveals {0} for {1}.": "Der Dealer deckt {0} auf und hat {1}.",
  "The dealer draws {0} for {1}.": "Der Dealer zieht {0} und hat {1}.",
  "Two naturals tie.": "Zwei Blackjacks, unentschieden.",
  "Your natural wins.": "Dein Blackjack gewinnt.",
  "The dealer's natural wins.": "Der Blackjack des Dealers gewinnt.",
  "The dealer busts. You win.": "Der Dealer hat sich überkauft. Du gewinnst.",
  "Your total wins.": "Du hast mehr und gewinnst.",
  "Equal totals tie.": "Gleichstand, unentschieden.",
  "The dealer's total wins.": "Der Dealer hat mehr und gewinnt.",

  "Keep {0}. The crib gets {1} and {2}.": "Du behältst {0}. In den Crib kommen {1} und {2}.",
  "Starter {0}. Hand {1}, crib {2}, heels {3}, net {4}.":
    "Starterkarte {0}. Hand {1}, Crib {2}, Heels {3}, zusammen {4}.",
  "{0} points": "{0} Punkte",
  "+1 points": "+1 Punkt",
  "-1 points": "-1 Punkt",

  // Errors from the worker
  "This file is not JSON. Choose cards.collectible.json from HearthstoneJSON.":
    "Das ist keine JSON-Datei. Nimm cards.collectible.json von HearthstoneJSON.",
  "Choose a HearthstoneJSON card file or a Deckapod archive.":
    "Nimm eine Kartendatei von HearthstoneJSON oder ein Deckapod-Archiv.",
  "Choose a card file first.": "Wähl zuerst eine Kartendatei aus.",
  "Unknown experiment.": "Unbekannte Anfrage.",
};

// The duel's own card set. The English texts are generated from the effects, so
// a changed effect asks for a new translation.
export const cards = {
  // Decks
  "Red Claw": "Rote Schere",
  "Flood the shore with crabs and end it early.": "Überschwemm den Strand mit Krabben und mach früh Schluss.",
  "Storm Callers": "Sturmrufer",
  "Chain spells, keep the board clear and burn them out.":
    "Wirk Zauber um Zauber, halt das Feld frei und lass es Blitze regnen.",
  "Deep Wardens": "Tiefenwächter",
  "Outlast everything, then send something enormous.": "Sitz alles aus und schick dann etwas Riesiges.",
  "Ghost Fleet": "Geisterflotte",
  "Trade away your crew. They come back angrier.": "Opfere deine Crew. Sie kommt wütender zurück.",

  // Names
  Pearl: "Perle",
  Hatchling: "Krabbenkind",
  "Restless Ghost": "Ruheloser Geist",
  Sailor: "Matrose",
  "Coral Wall": "Korallenwand",
  Waterspout: "Wasserhose",
  Skitter: "Krabbeln",
  Zap: "Stromschlag",
  Brace: "Einigeln",
  "Ferry Toll": "Fährgeld",
  "Sand Flea": "Sandfloh",
  "Pebble Crab": "Kieselkrabbe",
  Mudskipper: "Schlammspringer",
  "Lookout Gull": "Ausguckmöwe",
  "Reef Sentry": "Riffwächter",
  "Deck Drummer": "Bordtrommler",
  Harpooner: "Harpunier",
  "Ship’s Surgeon": "Schiffsarzt",
  "Sea Witch": "Seehexe",
  "Snapping Turtle": "Schnapp\u00adschildkröte",
  "Manta Rider": "Mantareiter",
  Cartographer: "Kartograf",
  Cannoneer: "Kanonier",
  "Ink Squid": "Tintenfisch",
  "Boarding Captain": "Enterkapitän",
  Frigatebird: "Fregattvogel",
  "Old Snapper": "Alter Schnapper",
  Orca: "Orca",
  "The Kraken": "Der Krake",
  "The Leviathan": "Der Leviathan",
  Hatch: "Schlüpfen",
  "Fiddler Crab": "Winkerkrabbe",
  "Shore Sergeant": "Strandfeldwebel",
  "Hermit Crab": "Einsiedlerkrebs",
  "Ambush Crab": "Lauerkrabbe",
  "Brood Mother": "Brutmutter",
  "Rally the Shore": "Scheren hoch!",
  "Sideways Stampede": "Seitwärts, marsch!",
  "Claw Volley": "Scherensalve",
  Spark: "Funke",
  "Storm Jelly": "Sturmqualle",
  Undertow: "Sog",
  "Weather Witch": "Wetterhexe",
  "Read the Tides": "Gezeiten lesen",
  "Cold Snap": "Kälteeinbruch",
  "Chain Lightning": "Kettenblitz",
  Squall: "Sturmbö",
  Thunderhead: "Gewitterwolke",
  Maelstrom: "Mahlstrom",
  Harden: "Aushärten",
  "Stinging Anemone": "Nesselanemone",
  "Barnacle Armor": "Seepocken\u00adpanzer",
  "Deep Current": "Tiefenströmung",
  "Ride it": "Mitreiten",
  "Read it": "Beobachten",
  "Raise the Reef": "Riffbau",
  "Coral Healer": "Korallenheilerin",
  "Drag Under": "Ab in die Tiefe",
  "Elder Turtle": "Uralte Schildkröte",
  Whirlpool: "Strudel",
  "Abyssal Whale": "Tiefseewal",
  "Bilge Rat": "Bilgenratte",
  "Walk the Plank": "Über die Planke",
  "Drowned Deckhand": "Ertrunkener Matrose",
  "Treasure Diver": "Schatztaucher",
  "Soul Ferryman": "Seelenfährmann",
  "Powder Keg": "Pulverfass",
  "Leech Life": "Blutegel",
  Siren: "Sirene",
  "Cursed Captain": "Verfluchter Kapitän",
  "The Ghost Ship": "Das Geisterschiff",

  // Texts
  "Gain 1 mana this turn.": "Erhalte in diesem Zug 1 Mana.",
  "Rush.": "Eile.",
  "Guard.": "Wache.",
  "Charge.": "Sturm.",
  "Stealth.": "Tarnung.",
  "Regrow.": "Rückkehr.",
  "Guard. Rooted.": "Wache. Verwurzelt.",
  "Guard. Shell.": "Wache. Panzer.",
  "Guard. Drain.": "Wache. Lebensraub.",
  "Guard. Venom. Rooted.": "Wache. Gift. Verwurzelt.",
  "Rush. Flurry.": "Eile. Doppelschlag.",
  "Drain. Rush.": "Lebensraub. Eile.",
  "Summon a 1/1 Hatchling.": "Rufe ein 1/1 Krabbenkind herbei.",
  "Deal 1 damage to a character.": "Füge einem Charakter 1 Schaden zu.",
  "Gain 2 armor.": "Erhalte 2 Rüstung.",
  "Deal 2 damage to your hero. Draw a card.": "Füge deinem Helden 2 Schaden zu. Zieh eine Karte.",
  "Play: Draw a card.": "Ausspielen: Zieh eine Karte.",
  "Neighbors have +1 attack.": "Benachbarte Einheiten haben +1 Angriff.",
  "Play: Deal 2 damage to a unit.": "Ausspielen: Füge einer Einheit 2 Schaden zu.",
  "Play: Restore 4 health to an ally.": "Ausspielen: Stelle bei einem Verbündeten 4 Leben wieder her.",
  "Play: Silence a unit.": "Ausspielen: Bring eine Einheit zum Schweigen.",
  "Play: Discover a card.": "Ausspielen: Entdecke eine Karte.",
  "Play: Deal 3 damage to a character.": "Ausspielen: Füge einem Charakter 3 Schaden zu.",
  "Play: Freeze an enemy unit.": "Ausspielen: Friere eine feindliche Einheit ein.",
  "Play: Summon two 2/1 Sailors with Rush.": "Ausspielen: Rufe zwei 2/1 Matrosen mit Eile herbei.",
  "Play: Deal 1 damage to a random enemy 8 times.":
    "Ausspielen: Füge 8-mal einem zufälligen Feind 1 Schaden zu.",
  "Guard. Play: Gain 10 armor.": "Wache. Ausspielen: Erhalte 10 Rüstung.",
  "Summon two 1/1 Hatchlings.": "Rufe zwei 1/1 Krabbenkinder herbei.",
  "After you summon another Crab, give this unit +1 attack.":
    "Wenn du eine weitere Krabbe herbeirufst, erhält diese Einheit +1 Angriff.",
  "Your other Crabs have +1 attack.": "Deine anderen Krabben haben +1 Angriff.",
  "At the end of your turn, summon a 1/1 Hatchling.": "Rufe am Ende deines Zuges ein 1/1 Krabbenkind herbei.",
  "Give your units +1/+1.": "Gib deinen Einheiten +1/+1.",
  "Give your units +2 attack this turn. Draw a card.":
    "Gib deinen Einheiten in diesem Zug +2 Angriff. Zieh eine Karte.",
  "Deal 3 damage to a character, or 5 if you have 3 or more Crabs.":
    "Füge einem Charakter 3 Schaden zu, oder 5, wenn du mindestens 3 Krabben hast.",
  "Deal 2 damage to a character.": "Füge einem Charakter 2 Schaden zu.",
  "After you cast a spell, deal 1 damage to a random enemy.":
    "Nachdem du einen Zauber gewirkt hast, füge einem zufälligen Feind 1 Schaden zu.",
  "Return an enemy unit to its owner’s hand.": "Schick eine feindliche Einheit zurück auf die Hand.",
  "Your spells cost 1 less.": "Deine Zauber kosten 1 weniger.",
  "Draw 2 cards.": "Zieh 2 Karten.",
  "Freeze all enemy units. Draw a card.": "Friere alle feindlichen Einheiten ein. Zieh eine Karte.",
  "Deal 6 damage to a character.": "Füge einem Charakter 6 Schaden zu.",
  "Deal 2 damage to all enemies.": "Füge allen Feinden 2 Schaden zu.",
  "After you cast a spell, deal 1 damage to all enemies.":
    "Nachdem du einen Zauber gewirkt hast, füge allen Feinden 1 Schaden zu.",
  "Deal 4 damage to all enemy units. Summon a 5/5 Waterspout.":
    "Füge allen feindlichen Einheiten 4 Schaden zu. Rufe eine 5/5 Wasserhose herbei.",
  "Give a friendly unit +1/+4 and Guard. Draw a card.":
    "Gib einer eigenen Einheit +1/+4 und Wache. Zieh eine Karte.",
  "Gain 4 armor. Draw a card.": "Erhalte 4 Rüstung. Zieh eine Karte.",
  "Choose one: gain 1 empty mana crystal and gain 2 armor, or draw 2 cards.":
    "Wähle: Erhalte 1 leeren Manakristall und 2 Rüstung, oder zieh 2 Karten.",
  "Gain 1 empty mana crystal. Gain 2 armor.": "Erhalte 1 leeren Manakristall. Erhalte 2 Rüstung.",
  "Summon two 0/4 Coral Walls with Guard and Rooted.":
    "Rufe zwei 0/4 Korallenwände mit Wache und Verwurzelt herbei.",
  "At the end of your turn, restore 2 health to all allies.":
    "Stelle am Ende deines Zuges bei allen Verbündeten 2 Leben wieder her.",
  "Destroy an enemy unit.": "Vernichte eine feindliche Einheit.",
  "Guard. After this takes damage and survives, gain 3 armor.":
    "Wache. Wenn diese Einheit Schaden nimmt und überlebt, erhalte 3 Rüstung.",
  "Destroy all units.": "Vernichte alle Einheiten.",
  "Death: Deal 1 damage to a random enemy.": "Tod: Füge einem zufälligen Feind 1 Schaden zu.",
  "Destroy a friendly unit. Draw 2 cards.": "Vernichte eine eigene Einheit. Zieh 2 Karten.",
  "Death: Summon a 2/1 Restless Ghost.": "Tod: Rufe einen 2/1 Ruhelosen Geist herbei.",
  "Death: Draw a card.": "Tod: Zieh eine Karte.",
  "After another friendly unit dies, give this unit +1/+1.":
    "Wenn eine andere eigene Einheit stirbt, erhält diese Einheit +1/+1.",
  "Death: Deal 3 damage to a random enemy unit.":
    "Tod: Füge einer zufälligen feindlichen Einheit 3 Schaden zu.",
  "Deal 3 damage to a character. Restore 3 health to your hero.":
    "Füge einem Charakter 3 Schaden zu. Stelle bei deinem Helden 3 Leben wieder her.",
  "Drain. Play: Deal 1 damage to all enemy units.":
    "Lebensraub. Ausspielen: Füge allen feindlichen Einheiten 1 Schaden zu.",
  "Death: Summon three 2/1 Restless Ghosts.": "Tod: Rufe drei 2/1 Ruhelose Geister herbei.",
  "At the end of your turn, summon two 2/1 Restless Ghosts.":
    "Rufe am Ende deines Zuges zwei 2/1 Ruhelose Geister herbei.",
};

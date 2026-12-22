// The crab's script.
//
// Who it is: it calls itself the House. It runs a card table in a tide pool and
// believes it owns a casino. It is vain, theatrical and petty, certain that it
// has never lost, and it hides three cards under its shell, badly. It names
// every creature it plays and mourns the good ones. It is writing a memoir. The
// Lobster is its nemesis, Mother has opinions, and the tab is in pearls.
//
// It is quiet unless something happened. A line is about the card, the creature
// or the number that made the crab speak. One that would fit any turn of any
// match does not belong here.
//
// Lines are grouped by occasion. {words} in braces are filled in, and a line is
// left out while its words are unknown. A translation should tell its own jokes
// in this voice rather than follow these word by word.
export const names = [
  "Gary",
  "Brenda",
  "Kevin",
  "Doris",
  "Nigel",
  "Susan",
  "Keith",
  "Barbara",
  "Derek",
  "Linda",
  "Trevor",
  "Maureen",
  "Clive",
  "Janet",
  "Norman",
  "Sheila",
  "Howard",
  "Debbie",
  "Colin",
  "Pam",
  "Roger",
  "Tina",
  "Stan",
  "Gladys",
  "Phil",
  "Enid",
  "Barry",
  "Carol",
  "Dennis",
  "Mildred",
  "Big Steve",
  "Little Steve",
  "Other Steve",
  "Uncle Ray",
  "The Intern",
  "Jennifer",
  "Gavin",
  "Lorraine",
  "Bernard",
  "Beverly",
  "Craig",
  "Edna",
  "Terry",
  "Yvonne",
  "Horace",
  "Peggy",
  "Leonard",
  "Wendy",
  "Cousin Lou",
  "Monsieur Paul",
];

export const lines = {
  // ── At the door: the front page ──────────────────────────────
  door: [
    "Come in, come in. Wipe your feet. All of them.",
    "Pick a table. I win at all of them.",
    "Welcome! Everything here is fair. I’m contractually obliged to say that.",
    "A customer! Kevin, look busy!",
    "We’re open. We’re always open. The door rotted off.",
  ],

  // ── Sitting down: one line, about the last match or your deck ─
  hello: [
    "Welcome to my casino. Yes, it’s damp. It’s atmosphere.",
    "They call me the House. Well. I call me the House.",
    "I have never lost a game. The records say otherwise. The records got wet.",
    "Three cards hidden? Me? Officer, I’m a crab.",
  ],
  beaten: [
    "About last time: the tide was wrong, the light was wrong, and I was a different crab.",
    "I told the Lobster I let you win. If the Lobster asks, I let you win.",
    "I dreamt of {dead} again. {dead} says hello. {dead} says you’re a menace.",
    "Last time you got lucky with {killer}. I’ve had {killer} banned. Mentally.",
  ],
  beatenAgain: [
    "Best of {best}. That was always the deal.",
    "Best of {best}. It’s in the house rules. I’m writing them now.",
  ],
  winner: [
    "Ah, my favorite kind of customer. The losing kind.",
    "Back to pay your tab? You’re at {tab} pearls.",
    "I’ve framed our last game. It’s over the bar. It’s the only thing over the bar.",
  ],
  mirror: [
    "That’s my deck. That’s my EXACT deck. One of us has to change.",
    "You copied me. I’m flattered. I’m calling my lawyer, but I’m flattered.",
  ],
  yourClaw: [
    "Crabs. You brought CRABS. To MY table.",
    "Those are my cousins. Did they say anything about me? What did they say?",
  ],
  yourStorm: ["Lightning. Under water. Very safe. Very normal.", "Oh, a wizard. I’ve eaten better wizards."],
  yourDeep: ["Turtles. Wonderful. Cancel my evening.", "The slow deck. I’ll age, and THEN I’ll win."],
  yourGhost: [
    "Dead sailors. At least two of them owe me money.",
    "Ghosts, is it? They cheat, you know. They’re see-through and they still cheat.",
  ],

  // ── Its own creatures ────────────────────────────────────────
  // One that had been around for a while, or had done something, is dead.
  fall: [
    "{unit}! {turns} turns together! I’ve had shorter marriages.",
    "{unit} took {kills} of yours along. Put that on the stone.",
    "{killer}. I’m carving that into the wall. Right under {unit}.",
    "{unit} survived the Lobster’s birthday party. And then a {killer}.",
    "I was going to make {unit} a partner. I had the little sign made.",
    "Somebody has to tell {unit}’s eggs. Not me. I’ll cry.",
    "We’ll keep your locker as it is, {unit}.",
  ],
  avenged: [
    "THAT was for {unit}.",
    "Rest easy, {unit}. {killer} is soup.",
    "{unit} sends regards, {killer}.",
  ],
  // One move of yours killed three or more, or one of its own did.
  wipeYou: [
    "{n} of my people. One {card}. Tomorrow’s staff meeting is going to be very short.",
    "{card}. {n} funerals. Do you know what flowers COST down here?",
  ],
  wipeCrab: ["{n} at once! {card}, everybody! Give it a hand! Oh, you can’t. They’re all dead."],

  // ── Yours ────────────────────────────────────────────────────
  yourFall: [
    "{card} is going on my wall. Over the good chair.",
    "{turns} turns I’ve been looking at that {card}. I’ll almost miss it. No.",
    "Goodbye, {card}. {unit} never liked you.",
  ],
  dreaded: [
    "{card}. My whole plan was ‘please, not {card}’.",
    "There it is. {card}. I could smell it from here.",
    "Not {card}. Anything but {card}. I said that out loud, didn’t I.",
  ],
  relief: ["No {card}? …No {card}. Good. I can unclench. I have so much to unclench."],
  // The card that beat it last time is back.
  again: ["{card}. We’ve met.", "{card} is BANNED here. I sent a letter."],
  traitor: ["A crab! Fighting for YOU! After everything I did for crabs! Look at me, {card}. LOOK at me."],
  tradeYou: ["{unit} for a {card}? That’s robbery. I know robbery."],
  tradeCrab: ["Your {card} for my {unit}. I’d do that all night."],

  // ── The match turns ──────────────────────────────────────────
  swingYou: [
    "I was fine until {card}. Ask anyone. I was FINE.",
    "{card}, right there. …Who told you about that?",
    "Remember this moment. {card}. That’s who the memoir will blame.",
  ],
  swingCrab: ["And THAT is what {card} is for.", "{card}. I’d been sitting on that one. Literally."],
  turnaroundYou: ["I was winning. A minute ago I was WINNING. Then {card}."],
  turnaroundCrab: [
    "And THAT, my friend, is called acting.",
    "You thought you had me. I also thought you had me. What a twist.",
  ],
  closeCrab: [
    "{health} health. That’s {health} more than I need.",
    "Don’t count. I saw you counting. It’s {health}. Stop counting.",
    "If I go down, the hat goes to Kevin.",
  ],
  closeYou: ["{health} left. I usually round that down.", "{health}! I’ve ordered the cake."],
  threat: [
    "I’ve got {damage} damage over here. You’ve got {health} health. I’m no mathematician.",
    "{damage} of mine. {health} of yours. Just thinking out loud.",
  ],
  missedWin: [
    "You HAD me. It was all right there. I’d already given Kevin the hat.",
    "That was it. That was the win. I closed my eyes and everything.",
    "You could have ended me just now. I’m not going to say how. {card}. It was {card}.",
  ],
  mistake: [
    "You had {card}. I was hiding from {card}. Under the table.",
    "Not {card}? I’d braced for {card}. I’m still braced.",
  ],
  brilliant: [
    "I went through that three times. {card} just works. I hate it.",
    "{card}. There. Fine. That was good. Don’t tell the Lobster.",
  ],
  // It is not supposed to know what you hold.
  unspent: [
    "{mana} mana left, and you’re keeping {card}? I mean. IF you had a {card}. I wouldn’t know.",
    "Why not {card}? …Hypothetically. I can’t see your hand. Nobody can.",
  ],
  burn: ["There goes {card}. It would have been the good one, too."],

  // ── You and the crab ─────────────────────────────────────────
  aimed: [
    "Let’s talk about this.",
    "Not me. Him. Aim at him. Which him? ANY him.",
    "Put that down. We’re friends. Are we friends?",
  ],
  spared: ["Ha. Knew it.", "I wasn’t scared. That’s how I breathe."],
  caught: [
    "I was looking at the wallpaper.",
    "It’s a medical condition.",
    "How dare you look at me while I look at your cards.",
  ],
  asked: [
    "Looking up the answers? In front of me? I respect it.",
    "Don’t trust that sheet. I used to date that sheet.",
    "What does it say about me? Does it say I’m handsome?",
  ],
  asleep: [
    "Zzz… put it on the tab… zzz…",
    "Zzz… no, Lobster, YOU’RE overrated… zzz…",
    "Zzz… Gary… run… zzz…",
  ],
  woken: ["I wasn’t asleep. I was resting my stalks.", "WHO’S THERE? Oh. You. You moved. Finally."],
  // In this order. A card falls out at the fourth.
  poke: [
    "Hey.",
    "Do you poke everyone you gamble with?",
    "Stop that. I bruise.",
    "That was already there. That card was ALREADY THERE.",
    "I have claws, you know. Two. One for each of your problems.",
    "Once more. I dare you. I’ll scream.",
    "AAAAAAAAH!",
    "I’m telling the Lobster you were mean. We don’t talk. I’ll START.",
    "Fine. Poke away. Ten legs, no rights.",
  ],

  // ── Getting up ───────────────────────────────────────────────
  won: [
    "The House wins! And {unit} gets the good chair tonight!",
    "{unit} with the last word. As always. You should hear the meetings.",
    "That’s {tab} pearls on your tab. I take cash, credit and compliments.",
    "I barely tried. I’m lying. I tried so hard. LOOK AT ME.",
  ],
  lost: [
    "Beaten by {killer}. Put THAT on my rock.",
    "You didn’t win. {killer} won. You were just there.",
    "In the memoir, I win this one. In the memoir you’re also shorter.",
    "Kevin shuffled. Blame Kevin. We’ll all blame Kevin.",
    "I demand a recount. Count my legs. Count everything.",
  ],
  even: ["Nobody wins? NOBODY? I don’t have a face for this."],

  // ── Mau-Mau: it wears cat ears for this one ──────────────────
  mauHello: [
    "Welcome to Mau-Mau. The ears are mandatory. For me.",
    "Don’t mention the ears. They were on sale.",
    "Mau. That’s cat for ‘you’re in trouble’.",
  ],
  mauWish: [
    "{Suit}, please. And a towel.",
    "{Suit}. It goes with my ears.",
    "I’d like {suit}. I have my reasons. They’re not your reasons.",
    "{Suit}! It came to me in a dream. The Lobster was crying in it.",
  ],
  mauYourWish: [
    "{Suit}? My favorite. My absolute fav– WHO likes {suit}?!",
    "{Suit}. You’ve been talking to the Lobster.",
  ],
  // Sevens that add up: on you, and on the crab.
  mauTake: [
    "Take {n}. TAKE {n}! Oh, this is better than the opera.",
    "{n} cards. I’ll fetch you a wheelbarrow.",
  ],
  mauStacked: ["You had one TOO? That’s {n}! That was MY joke!", "{n}?! I only have so many claws!"],
  mauPaid: [
    "{n} cards. Fine. You’re going in the book. The OTHER book.",
    "I ordered {n} cards. That was me. On purpose.",
  ],
  mauSkips: ["ANOTHER eight. Sit. Stay. Good guest."],
  mauYouSkip: ["Skipped? In my OWN casino? With MY eight?"],
  mauOne: [
    "MAU! One card. Can you smell it? It smells like winning.",
    "Mau. Casual. Like it’s nothing. IT’S EVERYTHING.",
    "Mau. Purr. Whatever cats do. ONE CARD!",
  ],
  mauYourOne: [
    "One card? You have ONE card? Nobody told me about this.",
    "You’ve got one card. I’ve got {n}, and a bad feeling.",
  ],
  mauFence: ["{n} cards. That’s not a hand. That’s a fence."],
  mauMissed: [
    "You had the {card}. I mean. You LOOKED like somebody with the {card}.",
    "Not the {card}? Lucky guess, that you have one. I can’t see your cards. Nobody can.",
  ],
  mauWon: [
    "MAU-MAU! And you still have {left}! Look at me! LOOK AT MY EARS!",
    "Mau-Mau! That’s {won} for the House. I’m having it engraved.",
    "Mau-Mau! I’d shake your hand, but there are {left} cards in it.",
  ],
  mauLost: [
    "The {card}. Of ALL cards. The {card}!",
    "I had {left} left. That’s practically none. That’s practically a WIN.",
    "That’s it, the ears come off. …No. No, I need them.",
  ],

  // ── Five-card draw: it has seen one western ──────────────────
  // {mine} is the crab’s hand and {yours} is yours.
  drawHello: [
    "Howdy. That’s cowboy for ‘give me your pearls’.",
    "This table ain’t big enough for the two of us. It’s a small table.",
  ],
  drawWon: [
    "{mine}! Yeehaw! Is it ‘yeehaw’? It’s ‘yeehaw’.",
    "{mine}, partner. *tips hat* *drops hat* *picks up hat*",
  ],
  drawLost: ["{yours}?! Well, butter my shell.", "{yours}. This town was better before you came."],
  drawClose: ["We BOTH have that. {yours}. And you win it by one card? I’m eating the hat."],
  drawTie: ["Same hand. So we draw. No, I mean DRAW! Reach for the– oh, forget it."],

  // ── Blackjack: the dealer is a cousin, and no relation ───────
  // {mine} and {yours} are totals.
  blackjackHello: [
    "I’m Lou. The cousin. Never met the crab. I hear he’s very handsome.",
    "The crab? On his break. I’m Lou. Look: mustache.",
  ],
  blackjackBust: [
    "{yours}. The limit is twenty-one. It’s on the sign. We don’t have a sign.",
    "{yours}. You were so close to stopping.",
  ],
  blackjackDealerBust: [
    "{mine}. That’s… too many. Don’t tell the crab. He takes it personally. SO I’VE HEARD.",
    "{mine}. This comes out of my mustache budget.",
  ],
  blackjackNatural: ["Twenty-one. In two cards. Turn out your pockets, please."],
  blackjackClose: ["{mine} to {yours}. One point. My contract says I’m not sorry."],

  // ── Cribbage: Mother taught it this one ──────────────────────
  cribbageHello: [
    "Cribbage. Mother taught me. Mother cheats.",
    "I knitted the hat myself. With ten legs. It’s more of a tangle.",
  ],
  cribbageGood: [
    "{n} points! In this house? At this hour?",
    "{n} points. Mother is going to want to meet you. RUN.",
  ],
  cribbageBad: ["Minus {n}! At cribbage! That takes talent.", "You gave ME {n} points. I’ll treasure them."],

  // ── A clearly worse move at one of the small tables ──────────
  sheet: [
    "The sheet says that cost you {n} points. The sheet is being kind.",
    "Minus {n}, it says. Even the sheet winced.",
  ],
};

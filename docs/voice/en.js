// The crab's script.
//
// Who it is: it calls itself the House. It runs a card table in a tide pool and
// believes it owns a casino. It is vain, theatrical and petty, certain that it
// has never lost, and it hides three cards under its shell, badly. It names
// every creature it plays and mourns the good ones. It is writing a memoir. The
// Lobster is its nemesis, Mother has opinions, and the tab is in pearls.
//
// It speaks when something happened. A line is about the card, the creature, the
// number or the finger that made the crab speak. One that would fit any turn of
// any match does not belong here.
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
  // With real cards it knows your class, and dresses up as its own.
  yourWarlock: [
    "A warlock. You pay with your own health. I’d have offered you a TAB.",
    "Demons at the table. Fine. Coasters, please.",
  ],
  yourHunter: [
    "A hunter. Everything you own has teeth. Did you feed them BEFORE you came?",
    "No pets. That’s the rule. …How many pets?",
  ],
  yourWarrior: [
    "A warrior. All that armor. I was BORN with mine.",
    "Weapons go in the umbrella stand. All of them. I’ll wait.",
  ],
  yourDruid: [
    "A druid. You’ll be a bear later. Please be a HOUSETRAINED bear.",
    "A druid. Don’t talk to my seaweed. It’s had a hard year.",
  ],
  yourRogue: [
    "A rogue. I’m going to count the spoons. Now. While you watch.",
    "You’re a rogue? I’m missing a hat.",
  ],
  yourMage: [
    "A mage. No fireballs near the curtains. No fireballs near ME.",
    "A mage. If I’m a sheep by the end of this, I want it in writing.",
  ],
  yourShaman: ["A shaman. You pay for things NEXT turn? Kevin, can WE do that?", "Totems. On my good felt."],
  yourPriest: [
    "A priest. You’ll steal my people and be NICE about it.",
    "Hide the staff. ALL the staff. It’s a priest.",
  ],
  yourPaladin: [
    "A paladin. So shiny. I can see myself in you. I look fantastic.",
    "A paladin. You’ll forgive me for all this, right? You have to. It’s your job.",
  ],
  yourDeathknight: [
    "A death knight. The last one left footprints of ICE. Guess who slipped.",
    "You raise the dead? I owe some of them money. Let’s not.",
  ],
  yourDemonhunter: ["A demon hunter. In a blindfold. At a card table. Go on. Pick a card."],
  asWarlock: ["Tonight I’m a warlock. The candles are for the ritual. And the power’s out."],
  asHunter: ["Tonight I’m a hunter. These are my beasts. That one is Kevin in a coat."],
  asWarrior: ["Tonight I’m a warrior. The horns are fake. The RAGE is real."],
  asDruid: ["Tonight I’m a druid. I’m one with the forest. I’ve never SEEN a forest."],
  asRogue: ["Tonight I’m a rogue. There’s no card in my hat. That’s the hat’s own card."],
  asMage: ["Tonight I’m a mage. I studied for seven years. Minutes. Seven minutes."],
  asShaman: ["Tonight I’m a shaman. The cloud came with it. It’s raining on me. Under WATER."],
  asPriest: ["Tonight I’m a priest. The halo is real. That’s not a wire. That’s a thin blessing."],
  asPaladin: ["Tonight I’m a paladin. This is a helmet. It is not a bucket. Ignore the handle."],
  asDeathknight: ["Tonight I’m a death knight. Cold. Merciless. With a headache. Hence the bag."],
  asDemonhunter: ["Tonight I’m a demon hunter. The blindfold is a bit low. My eyes are up HERE."],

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

  // It fears one card more than any other, and looks for it in your hand.
  fear: [
    "You don’t have {card}. Do you? …Do you?",
    "Please tell me that isn’t {card}. The third one. It LOOKS like {card}.",
    "I dreamed about {card} last night. I was a buffet.",
    "If you had {card}, you’d have played it. Right? That’s how that works. Right?",
  ],
  // The unit that killed its friend is about to get it.
  revenge: [
    "This one is for {unit}.",
    "{killer}! {unit} says HELLO!",
    "{unit} never got to finish the crossword. Say goodbye, {killer}.",
  ],
  // Its turn is over, and that unit still stands.
  glare: [
    "{killer}. I know where you live. It’s right there. On the table.",
    "Look at {killer}, just standing there. {unit} used to stand there.",
    "{killer} and I are going to have a talk.",
  ],
  // The card you should have played last turn.
  late: ["Oh, NOW {card}. Last turn I’d have cried.", "{card}, one turn late. Like my brother-in-law."],

  // ── Ordinary moves, yours ────────────────────────────────────
  yourUnit: [
    "{card}. We had one of those. It ate the curtains.",
    "Who invited {card}?",
    "{card}, is it? Shoes off, please.",
    "Hm. {card}. I’ll be polite until it moves.",
    "Is {card} with you? I’ll need a name for the guest book.",
  ],
  yourSpell: [
    "{card}! Indoors!",
    "{unit}! Are you all right? Did {card} touch you?",
    "{card}. My insurance has a page about {card}.",
    "You just carry {card} around with you? In your pocket?",
  ],
  yourTiny: [
    "One mana. For {card}. Is everything all right at home?",
    "Aww. {card}. Did it come with the box?",
    "{card}! I nearly stepped on it.",
  ],
  yourBig: [
    "{n} mana! What do you FEED {card}?",
    "{card}. That’s not a card, that’s a building.",
    "I’ll need {card} to use the other entrance.",
  ],
  yourWall: [
    "{card}, right in the way. I’ll go around. Sideways is what I DO.",
    "A guard. {card}. Do I get one? Kevin, why don’t I get one?",
  ],
  yourTwin: ["ANOTHER {card}? How many of those are there?", "{card} again. I liked the first one better."],
  yourSpree: ["{n} cards in one turn. Slow down. Kevin is taking notes.", "{n} cards! Is the shop closing?"],
  yourCrowd: ["{n} of them. This table seats five.", "{n}! Is this a bus? Did a BUS stop here?"],
  yourHabit: [
    "{card} again. That’s {n} times. It’s not a personality.",
    "{card}, number {n}. The button is still warm.",
  ],
  yourPass: [
    "Nothing? {n} cards, and nothing?",
    "{n} cards in your hand, and you came all this way to look at me. Understandable.",
  ],
  bitten: [
    "OW! {n}! {card} BIT me!",
    "{n} damage! That was my good side!",
    "{n}! From {card}! I had it down as a pet!",
    "{health} left. That’s fine. I only use about nine.",
  ],
  tickled: ["One. {card} did ONE. I felt a draft.", "Was that {card}, or did somebody open a window?"],

  // ── Ordinary moves, its own ──────────────────────────────────
  meet: [
    "Everybody, this is {unit}. {unit}, this is the enemy.",
    "{unit} is new. Be nice. {unit} has had a week.",
    "Come on in, {unit}. Mind the wet floor. It’s all wet floor.",
    "{unit} starts today. No pressure. The last three died.",
    "That’s {unit}. Don’t ask about the tattoo.",
    "{unit}! You made it! How was the current?",
    "Meet {unit}. It says {card} on the card, but we’re not formal here.",
    "{unit} owes me nine pearls and is working it off.",
  ],
  meetBig: [
    "Nobody sit down. {unit} needs the whole bench.",
    "THIS is {unit}. {unit} is why we don’t have a door any more.",
    "I’ve been feeding {unit} for YEARS. Go on. Look up.",
  ],
  crowd: [
    "{n} on my side! Is it a party? {unit}, is it a PARTY?",
    "{n} of us. We could start a band. We won’t.",
  ],
  spell: [
    "{card}. I read the instructions and everything.",
    "Watch closely. {card}. I do weddings, too.",
    "{card}! From the good drawer!",
  ],
  bite: [
    "{n} damage! {unit}, that was BEAUTIFUL!",
    "Down to {health}. {unit}, take a bow.",
    "{unit} does {n}. {unit} does crosswords, too.",
  ],
  kill: ["{unit} got {card}. Drinks are on {unit}.", "Goodbye, {card}. {unit}, wipe your claws."],

  // ── Tricks of real cards ─────────────────────────────────────
  // Someone hides a secret. The crab must not say what its own is.
  yourSecret: [
    "What’s under there? …Is it for me?",
    "You hid something. I SAW you. I hide things for a living.",
    "A question mark. On MY table. I have three guesses, and they’re all ‘bomb’.",
  ],
  secret: [
    "That’s a napkin. Don’t look under the napkin.",
    "Nothing to see there. That’s just where I keep my nothing.",
    "A secret! I’ll give you a hint. No. No, I won’t. Kevin said no.",
  ],
  // And it goes off.
  sprung: [
    "{card}! It was right THERE! I looked at it the whole time!",
    "So THAT’S what that was. {card}. I’d guessed soup.",
    "{card}?! Who hides {card}? Who RAISED you?",
  ],
  trap: [
    "SURPRISE! {card}! I almost told you twice!",
    "It was {card} all along! Did you feel the tension? I felt SO much tension!",
  ],
  // One of its people changes sides, comes back to hurt it, or dies over there.
  poached: [
    "{unit}? {unit}! Come back! You don’t even LIKE them!",
    "You can’t just TAKE {unit}! {unit} has a locker here!",
    "Fine. Go, {unit}. Leave the badge. …And the hat.",
  ],
  betrayed: [
    "{unit}! {n} damage! I was at your HATCHING!",
    "{unit}, it’s ME! It’s– OW!",
    "{unit}. After all those birthday cards.",
  ],
  poachedFall: [
    "{unit} fell on the wrong side. The funeral’s still here. Bring chairs.",
    "I’d already forgiven {unit}. I was going to say so on Thursday.",
  ],
  adopted: [
    "You don’t look like {card} to me. You look like {unit}.",
    "Your name is {unit} now. It’s on the locker.",
    "The papers say {card}. We say {unit}. Nobody reads papers.",
  ],
  // Turned into something else. It keeps its name.
  sheep: [
    "{unit}?! What did they DO to you?",
    "{unit} is {card} now. We’re being supportive. Nobody stare.",
    "That’s still {unit}. I’d know those eyes anywhere. …Are those eyes?",
  ],
  yourSheep: [
    "There. {into}. A clear improvement on {card}.",
    "{card}? Never heard of it. I only see {into}.",
  ],
  sentBack: [
    "{unit}, why are you back? Your shift runs until six.",
    "Who sent {unit} home? {unit} JUST got here.",
  ],
  silenced: [
    "{unit} stopped talking. You broke {unit}. {unit} had so many stories.",
    "You SHUSHED {unit}? In MY casino?",
  ],
  chilled: [
    "You froze {unit}! {unit} is a SUMMER person!",
    "Somebody get {unit} a blanket. A dry one. …We don’t have a dry one.",
  ],
  // Weapons, and heroes who do their own hitting.
  yourWeapon: ["{card} goes in the umbrella stand, please.", "Is that {card}? Is it real? Is it INSURED?"],
  armed: [
    "{card}. Somebody left it in the cloakroom. Finders keepers.",
    "I’m holding {card}. I don’t know which end is the front. STAND BACK.",
  ],
  slapped: [
    "You hit me YOURSELF? {n} damage? We have PEOPLE for that!",
    "{card}! To the FACE! I’m keeping the dent as evidence!",
  ],
  swung: [
    "{n} damage! Me! Personally! Did everybody see that?",
    "{card} does {n}. I pulled something. It was worth it.",
  ],
  yourDiscard: [
    "You threw {card} AWAY? There are hungry crabs, you know.",
    "{card} is in the bin now. I’ll be checking the bin later.",
  ],

  // ── Ways to play: a brawler with a black eye, a bouncer in shades
  styleBrawler: [
    "I’m in a mood tonight. I’m not here for your little friends. I’m here for YOU.",
    "You should see the other crab. There was no other crab. It was a door.",
  ],
  styleBouncer: [
    "Evening. You’re on the list. Your cards are NOT on the list.",
    "I’m on the door tonight. Nobody gets in. It’s empty in there. It’s lovely.",
  ],
  // The brawler runs past a unit it should have hit, or stops for one after all.
  brawl: [
    "{unit}! Straight past {card}! THAT’S my {unit}!",
    "Don’t talk to {card}, {unit}. We’re here for the FACE.",
    "{n} on the chin! {card} can watch.",
  ],
  brawlTrade: ["Fine. {card} first. THEN the face.", "{unit}, that’s not a face. That’s {card}. …It’ll do."],
  // A unit of yours meets the bouncer, and leaves.
  turnedAway: [
    "{card}? Not in those shoes.",
    "Name? {card}? Hm. Hmmm. No.",
    "{card} doesn’t look old enough to be in here.",
    "{card} can wait outside. There’s a bench. It’s a rock.",
    "Is {card} with anybody? Didn’t think so.",
  ],
  bounce: [
    "{card}’s not on the list.",
    "OUT, {card}! And don’t come back in that coat!",
    "{unit} walked {card} to the door. There is no door. That was a cliff.",
  ],
  pokeBrawler: ["That eye’s taken. Poke the other one.", "I’ve been hit by doors HARDER than you."],
  pokeBouncer: ["Step AWAY from the crab.", "I can’t see a thing in these. WHO’S THERE?"],

  // ── The extra card ───────────────────────────────────────────
  cheat: [
    "That’s not mine. I’ve never seen that card. I’ve never seen CARDS.",
    "It fell. Upwards. Into my shell.",
    "I was going to TELL you. In the memoir.",
    "Fine. FINE. Two hidden cards. That’s the last– three. It’s three.",
  ],
  wonCheating: [
    "I had an extra card! You didn’t SEE it! It was RIGHT THERE!",
    "The House wins, with a little help from the House.",
  ],
  lostCheating: [
    "I CHEATED. I cheated and I STILL lost. Do you know what that does to a crab?",
    "I had an extra card, and it was BAD. I stole a BAD card!",
  ],
  cheater: [
    "Tonight I play fair. Look at my claws. Not THAT claw.",
    "Last time doesn’t count. The extra card was moral support.",
  ],
  regular: [
    "Match number {n}. You get a loyalty card. I keep the card.",
    "Our {n}th evening together. The Lobster is asking questions.",
  ],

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
    "The sheet says {card}. I agree with the sheet, and we don’t speak.",
  ],
  brilliant: [
    "I went through that three times. {card} just works. I hate it.",
    "{card}. There. Fine. That was good. Don’t tell the Lobster.",
  ],
  // It is not supposed to know what you hold.
  unspent: [
    "{mana} mana, just lying there. May I?",
    "You left {mana} mana on the table. Around here we call that a tip.",
    "{mana} mana unspent. I’ve buried cousins with less.",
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
  poke: [
    "Hey.",
    "Do you poke everyone you gamble with?",
    "Stop that. I bruise.",
    "I have claws, you know. Two. One for each of your problems.",
    "That’s my face.",
    "Is this a medical thing?",
    "Again? In front of the customers?",
    "Boop yourself.",
    "That was the soft spot. We don’t talk about the soft spot.",
    "I felt that in leg six.",
    "You could have just said hello.",
    "I charge for this. It’s going on the tab.",
    "Careful. I’m mostly butter.",
    "Left a bit. LEFT a bit. …Oh, that’s the spot.",
    "Somebody trimmed their nails.",
    "This is a listed shell.",
    "My lawyer is an eel. He’s very slippery, and he’s on his way.",
    "There’s a bell for service. That isn’t the bell.",
    "I’m not a button. I’m not even round.",
    "Mother said this would happen if I opened a casino.",
    "Yes? Can I help you? With that finger?",
    "I’m telling the Lobster. We don’t speak. I’ll START.",
    "Not in the shell. I just had it polished.",
    "You know who pokes people? Herons.",
    "I used to be a hermit. I see why now.",
  ],

  // Quick ones, one after the other.
  pokeFast: [
    "Stop. Stop. Stop. St– stop. STOP.",
    "That’s {n}! I counted! On LEGS!",
    "WHAT. WHAT. WHAT. WHAT.",
    "I’m going to feel this when it rains. It’s always raining. I live in WATER.",
    "{n} pokes. Is there a prize you’re hoping for?",
  ],
  pokeSulk: ["That’s it. I’m not talking to you.", "I have nothing to say. Starting now. …Now."],
  pokeForgive: ["Fine. I missed you. Don’t make it weird.", "…Are you still there? I got lonely."],
  pokeAgain: [
    "Oh good. The finger’s back.",
    "{n} pokes before today. I keep a list. It’s mostly you.",
    "I put ‘no poking’ on the sign. We don’t have a sign.",
  ],
  pokeCount: [
    "Poke number {n}! It’s in the memoir. Chapter nine. ‘The Finger’.",
    "That’s {n} in total. I’ve started to dent.",
  ],
  pokeBusy: ["I’m THINKING. …And it’s gone. It was so good.", "Seven, carry the two– NOW look what you did."],
  pokeGrief: ["Not now. {unit} is still warm.", "{unit} would have bitten you for that."],
  pokeGrudge: ["Shh. I’m watching {killer}.", "Don’t distract me. {killer} moved."],
  pokeFear: [
    "AH! …I thought you were {card}.",
    "Are you poking me with {card}? Is that {card}? Don’t tell me.",
  ],
  pokeWinning: [
    "Poke all you like. You’ve got {health} health.",
    "That’s the only hit you’ve landed in a while.",
    "Is this the comeback? Is THIS it?",
  ],
  pokeLosing: [
    "You’re beating me AND poking me?",
    "{health} health left, and you spend it like THIS?",
    "Careful. That might be the one that does it.",
  ],
  pokeStaff: [
    "{unit}! Somebody’s touching me!",
    "{unit}, DO something! …{unit} is looking away.",
    "I pay {unit} to stop this. I should pay {unit}.",
  ],
  doorPoke: [
    "The tables are down THERE.",
    "Door’s open. I’m not the door.",
    "No tour today. This IS the tour.",
  ],
  pokeCat: ["Purr. …You heard nothing.", "The ears are glued on. GLUED. Ow."],
  pokeCards: [
    "You have {n} cards and one free finger. I see the problem.",
    "I dropped to {mine} cards without poking ANYBODY.",
  ],
  drawPoke: [
    "Easy, partner. That’s my poking hand, too.",
    "Touch the hat and we duel. That’s at the other table.",
  ],
  blackjackPoke: ["I’m Lou. Poke the other one.", "The mustache is real. DON’T pull– it’s real."],
  cribbagePoke: [
    "You’ll pull a thread. Then there’s no hat. Then there’s no ME.",
    "Fifteen two, fifteen four, and a finger is six.",
  ],
  // Rare ones.
  pokePearl: [
    "My PEARL! That’s {n} you’ve had out of me!",
    "…That came out of me. Let’s never speak of it. That’s {n}.",
  ],
  pokeCard: [
    "That was already there. That card was ALREADY THERE.",
    "I don’t know whose ace that is. It has my name on it. Lots of aces do.",
  ],
  pokeHats: ["Not the hat switch! NOBODY touches the hat switch!"],
  pokeSpin: ["Whooooooa. …Which one of you did that?", "I saw everything. I saw the KITCHEN."],
  pokeParty: ["Congratulations! You’re poke number {n}! You win: nothing!"],
  pokeLodger: ["Mind {name}! {name} lives in there!", "You woke {name}. {name} works nights."],
  pokeHome: ["Nobody’s home. …Is it gone?", "We’re closed. This is just a rock."],
  pokeFaint: ["Murdered. In my own casino. Write that down.", "Tell Mother… the hats… are Kevin’s…"],
  // After the last of the rare ones.
  pokeAll: [
    "That’s everything. You’ve poked out all I had. Take a look at the crown. It’s yours. I’ll wear it.",
  ],
  // You take your time.
  bored: [
    "{n} seconds. I had a whole other life planned for tonight.",
    "It’s been {n} seconds. A shrimp grew up over there.",
    "{n} seconds. Take your time. I’ll just molt.",
  ],
  // You pick something up and put it back, again and again.
  dither: [
    "That’s {n} times now. Play it or marry it.",
    "Up. Down. Up. Down. {n} times. I’m getting seasick, and I LIVE here.",
  ],
  aimedAt: [
    "Not {unit}! {unit} has a dentist appointment!",
    "{unit}, don’t look. {unit}, DON’T look.",
    "Take anyone but {unit}. {unit} knows the alarm code.",
  ],
  threatYou: [
    "{damage} damage over there, and I’ve got {health}. I should call Mother.",
    "I count {damage} damage. I’ve got {health}. I’ll count again.",
  ],
  empty: ["That was my last card. I have three more. Somewhere. Legally I don’t."],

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
    "The {card}. NOW. The sheet wanted that ages ago. I read the sheet. Upside down.",
    "Oh, NOW the {card}. I grew a new leg waiting for the {card}.",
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

  // ── Riptide ───────────────────────────────────────────────────
  yourPatrol: [
    "Gulls. You brought GULLS. Do you know what gulls EAT?",
    "Gull Patrol. I’ll just put this umbrella up. No reason.",
  ],
  asPatrol: [
    "The gulls work for me now. We don’t talk about how we met.",
    "Today I say no a lot. It’s wonderful. You should try it.",
  ],
  yourNightwatch: [
    "Night Watch. That deck drowned my uncle. He still talks about it.",
    "Skulls and ghosts. At a FAMILY casino.",
  ],
  asNightwatch: [
    "The dead work nights here. No breaks. No pension. Great attitude.",
    "I brought ghosts. They’re very quiet. They’re behind you.",
  ],
  yourFireship: [
    "You set your own ship on fire? And that’s the PLAN?",
    "No open flames in the casino. There’s a sign. Your deck ate the sign.",
  ],
  asFireship: [
    "Everything burns. Including, possibly, me. We’ll see.",
    "My insurance said no fire. So I got new insurance. From a man on a pier.",
  ],
  yourBreakers: [
    "Big animals. Big hugs? No? Big teeth. I see.",
    "Your deck has a walrus. I dated a walrus. Let’s not.",
  ],
  asBreakers: ["I brought everyone from the gym.", "My walrus skipped breakfast. That’s all I’ll say."],
  yourSpringtide: [
    "So many little boats. Who’s paying for the parking?",
    "A whole fleet! For me? You shouldn’t have. No, really.",
  ],
  asSpringtide: [
    "We’re small, but there are LOTS of us. That’s the whole speech.",
    "I invited everyone I know. And their cousins. It’s going to be loud.",
  ],
  counters: [
    "{card}? No. …I LOVE this job.",
    "Return to sender! {card} never happened. Ask anyone.",
    "You were so happy about {card}. For a whole second.",
    "Request for {card}: DENIED. Next!",
  ],
  countered: [
    "You can’t say no to me! This is MY house!",
    "{by}?! In MY casino?! I had PLANS for {card}!",
    "My {card}! It was right there! It was ABOUT to be something!",
    "No? What do you mean, no? Nobody ever says no to {card}!",
  ],
  yourFizzle: [
    "{card} arrives, looks around, nobody’s home.",
    "You threw {card} at a chair. The chair is fine.",
    "Too late! There’s nothing left to {card}!",
  ],
  fizzle: ["Where did it go? I was AIMING at that!", "{card} for… nobody. Great. I paid full price."],
  paid: [
    "{n} more? Fine. FINE. Keep the change.",
    "You tax me {n}? I invented taxing people!",
    "I’ve got {n} right here. In the other claw. Ha!",
  ],
  ambushed: [
    "AH! {card}! How long has THAT been there?!",
    "You can’t just… arrive! There’s a DOOR!",
    "{card}! In the dark! On my own TURN! Who does that?!",
  ],
  ambush: [
    "Boo. It’s {card}. You should see your face.",
    "You thought I was out of ideas. {card} was under the table. Since lunch.",
    "SURPRISE GUEST! Everyone say hello to {card}!",
  ],
  fogged: [
    "I can’t see a thing. Who’s there? Is that my own claw?",
    "Fog. Fine. I’ll be mean to you in a minute.",
  ],
  robbed: [
    "Hey! I was going to read that! {card}! I hadn’t finished it!",
    "You took {card} right out of my claw. I felt it leave.",
  ],
  badAttack: [
    "{unit}! I said LOOK at them, not run INTO them!",
    "That was a wall. {unit} found the wall. {card} was the wall.",
    "Nobody told me {card} could DO that. Did you know that? You knew.",
  ],
  goodBlock: [
    "{unit} stood there. {card} came. {unit} still stands there. Poetry.",
    "Never knock on a door {unit} is holding.",
    "That’s what I pay {unit} for. I don’t. But that would be why.",
  ],
  badBlock: [
    "{unit} was brave. {unit} was also very flat.",
    "Somebody had to stand there. It didn’t have to be {unit}.",
  ],
  unblocked: [
    "No block? {n} right in the face? I respect that. I don’t get it.",
    "You just… let us in. {n} damage. Did you want a receipt?",
    "{health} left, and the front door wide open. Lovely home, by the way.",
  ],
  openLands: [
    "{n} lands, still ready. You’re up to something. I can SMELL it.",
    "You kept {n} open. That’s either a trap or you forgot. I’m sweating either way.",
    "Nothing? With {n} lands left? …What’s in the hand? Blink once for a trap.",
  ],
  yourDry: [
    "Stuck on {n}? I’d lend you a land. I won’t. But I’d.",
    "No land again? It’s the sea. It’s mostly NOT land. I warned you.",
    "{n} lands. I’ve had bathtubs with more property.",
  ],
  dry: [
    "No land. NO LAND. I shuffled this MYSELF.",
    "{n} lands. Who built this deck? Oh. Right.",
    "I’m not stuck. I’m… saving up.",
  ],
  yourAgain: [
    "Didn’t like them? They liked YOU.",
    "A new hand! With one card less! I love a discount for me.",
  ],
  newHand: [
    "This hand is GARBAGE. Again. AGAIN! Who shuffled? …Don’t look at me.",
    "I’m sending these back to the kitchen.",
  ],

  // ── Deep Dive: the wreck is its property, and so is everybody in it ──
  // {foe} is one of its creatures, {card} a card, {find} something you found and
  // {thing} something you bought. {n} is a number of the kind the occasion names.
  diveHello: [
    "Welcome aboard! She’s only a LITTLE sunk. Mind the ocean.",
    "Tickets, please. No ticket? Then we’ll have to kill you. Company policy.",
    "This is my ship. I sank her myself. Parking is terrible up there.",
    "Going down? Everybody’s going down. It’s that kind of ship.",
  ],
  diveBack: [
    "You’re back! Room {n}. I kept your puddle warm.",
    "Room {n}, right where you left it. We didn’t dust. We’re underwater.",
  ],
  diveCabins: [
    "Second deck! Cabins! Quiet hours are from nine. The screaming is included.",
    "The cabins. Breakfast is at eight. YOU’RE breakfast at eight.",
  ],
  diveHold: [
    "The hold. We keep the cargo here. And the things that ate the cargo.",
    "Third deck. Down here even the fish bring a torch. Some ARE the torch.",
  ],
  diveMe: [
    "So. It’s me. It was me the whole time! …You knew? The hat gave it away?",
    "Everyone else is on their break. That leaves management.",
    "You came all the way down to complain? I AM the complaints desk!",
  ],
  diveBrute: [
    "{foe} skipped lunch. For YOU. Isn’t that sweet?",
    "Meet {foe}. We don’t talk about its last performance review. Or the reviewer.",
  ],
  diveCrowd: [
    "{n} of them, one of you. I’ve checked it twice. That’s maths.",
    "I sent {n}. It’s a team-building day. You’re the building.",
  ],
  diveFight: [
    "{foe}, there’s someone at the door. Bite it, please.",
    "I told {foe} you’re a chew toy. No pressure. Well. SOME pressure.",
  ],
  meetHermit: ["That’s my cousin. He rents. If you win, he’s three months behind and it’s YOUR problem."],
  meetPuffer: ["Don’t upset him. He takes everything personally. Then he takes it OUTWARDS."],
  meetSiren: [
    "She sings one song. It’s been in my head since 1987. Now it’s your turn.",
    "Cover your ears. Not because it’s deadly. Because it’s the EXTENDED version.",
  ],
  meetMimic: [
    "Ooh, a chest! Lucky you! Put your whole arm in. Go on. The whole arm.",
    "A chest. An honest one. It says so on the lid. In drool.",
  ],
  meetCaptain: [
    "The captain went down with the ship. Nobody told him he could stop.",
    "He was captain before me. We have a system. I have the hat, he has the feelings.",
  ],
  meetBosun: ["He’s late. He’s been late since 1911. In BOTH senses. I’m docking his pay."],
  meetBarnacles: ["The choir! They only know one note, but there are forty of them on it."],
  meetFigurehead: ["She’s the front of the ship. She came inside. We don’t know how. We don’t ASK."],
  meetAngler: ["Follow the little light! It’s an exit! It’s a VERY narrow exit! With teeth!"],
  meetSwordfish: [
    "He insists on saying ‘en garde’. It’s his face. He can’t put it down. Dinner’s a nightmare.",
  ],
  meetGrouper: ["Old Grouper’s seen it all. Mostly from the inside. After swallowing it."],
  meetHammerhead: ["He isn’t angry. He’s got a nail between the eyes and nobody will look."],
  meetGulper: ["It’s a mouth with a tail. We tried giving it a job. It ate the job."],
  meetIsopod: ["That’s my cleaner. She’s a giant woodlouse. She does EVERYTHING. She’s doing you now."],
  meetVampire: ["He says he’s from Transylvania. He’s from the shelf off Hull."],
  meetGoblinShark: ["Don’t mention the nose. His mother says it’s a lovely nose. It’s her nose as well."],
  meetColossalSquid: [
    "Largest eye in the sea, that one. And it still didn’t see the ‘no diving’ sign. YOU neither.",
  ],
  meetLobster: [
    "THE LOBSTER?! On MY ship?! Fine. Hit it. Hit it HARD. I’m not helping, I’m just not stopping you.",
    "It’s the Lobster. It says it works here. I never hired it! It has its own KEY!",
  ],
  meetOctopus: [
    "The Octopus runs the cabins. Eight arms, eight keys, no refunds.",
    "Shake its hand. And the next one. And the next. While it goes through your pockets.",
  ],
  diveLobsterGone: [
    "You beat the LOBSTER? I mean. Oh no. My guardian. Boo hoo. Which claw did it cry with?",
    "The Lobster’s down! Best day of my LIFE! …Officially I’m furious.",
  ],
  diveOctopusGone: [
    "You beat the Octopus. Now who’s going to open eight doors at once?",
    "It waved goodbye. It waved goodbye EIGHT TIMES. I’m not crying. This is the sea.",
  ],
  // What it has told them to do next. {n} is damage.
  diveOrder: [
    "{foe}! Position four! That’s the one with the {n} damage!",
    "See that {n} over {foe}? I wrote that. With my own claw.",
    "I asked {foe} for {n}. It said ‘with pleasure’. That’s the trouble with {foe}.",
    "{n} from {foe}. You could duck. There’s a card for that. Do you HAVE the card?",
  ],
  diveMyTurn: [
    "{n}. From ME. Personally. I don’t do this for everyone.",
    "I’ve been stretching. That’s {n} worth of stretching.",
  ],
  diveDeadly: [
    "{n}. And you’ve got… oh. Oh, that’s awkward. Do you want to sit down?",
    "Do you see the {n}? Now look at your own number. Now back at the {n}. Lovely.",
  ],
  divePause: [
    "Nobody’s biting this turn. It’s in their contract. Fifteen minutes.",
    "I’ve told them to pose for a bit. Look at them. PROFESSIONALS.",
  ],
  diveLong: [
    "Turn {n}. I’ve seen barnacles commit faster.",
    "{n} turns. The water’s getting heavy. It’s embarrassed for you.",
  ],
  // Your cards.
  diveKill: [
    "{foe}! NO! It had a dentist appointment!",
    "That was {foe}. It was going to retire. To a different corner.",
    "{foe}’s gone. I’ll have to tell its mother. It ATE its mother. Never mind.",
    "You’ve broken {foe}. Those don’t grow on trees. They grow on ROCKS.",
  ],
  diveSwarm: [
    "{n} at ONCE? With {card}? I’d put them in alphabetical order!",
    "{n} gone. That was the entire night shift!",
  ],
  diveHuge: [
    "{n}?! With {card}?! I felt that through the SHIP!",
    "{n} damage. Is that card even LEGAL? I ask because I make the laws.",
    "{card} for {n}. I’d like to see its papers.",
  ],
  diveMany: [
    "{n} cards. In one turn. Are you building a raft?",
    "Card number {n}! Breathe! No, wait. DON’T breathe. That’s how I win.",
  ],
  diveOuch: [
    "OW! {n}! That was my GOOD side! They’re both my good side!",
    "{n}! With {card}! I bruise SIDEWAYS, you know!",
  ],
  diveHalf: [
    "That was half of me. HALF! I was using that half!",
    "Time out! TIME OUT! I dropped my… my dignity. It’s here somewhere.",
  ],
  diveLast: [
    "Listen. LISTEN. We can talk about this. I have PEARLS. I have your pearls!",
    "I’d like to swap places with the Octopus now. Is it too late? OCTOPUS?!",
  ],
  // The creatures have done their work.
  diveHurt: [
    "{n}! Did you see that? I taught them that! Well. I taught them to COUNT it.",
    "{n} health. That’s a dent. You’re collectible now.",
    "That’s {n}. Write it on the helmet. There’s room. For now.",
  ],
  diveBlocked: [
    "All {n} of it blocked?! They practised that ALL MORNING!",
    "You hid behind {n} guard. That’s not brave. That’s FURNITURE.",
  ],
  diveLeft: [
    "You had {n} air left and you just… held it. I respect that. It’s stupid. I respect it.",
    "{n} air, unused. Can I have it? I don’t need it. I just like having things.",
  ],
  divePressure: [
    "Feel that? That’s the whole ocean sitting on your hat.",
    "Pop! That was a rivet. You’ve got forty. Thirty-nine.",
  ],
  diveRescue: [
    "A LIFEBUOY?! That’s SHIP’S PROPERTY! Put it back and drown properly!",
    "You were dead! I’d filled in the FORM!",
  ],
  diveClean: [
    "Not a scratch? NOT ONE SCRATCH? What am I paying them for? …I’m not paying them.",
    "You didn’t even get wet. We’re UNDERWATER.",
  ],
  diveBarely: [
    "{n} health. I’ve had sandwiches with more left in them.",
    "You won. With {n} health. That’s not winning, that’s being late for losing.",
  ],
  diveSheet: [
    "The sheet says that cost you about {n} health. I didn’t say anything. The SHEET said it.",
    "There was a better one. The sheet found it. I’m not allowed to laugh. I’m laughing.",
  ],
  // The rooms between the fights.
  diveTake: [
    "{card}? I was going to throw that at somebody.",
    "{card}. Bold. The last diver took that as well. You’re wearing his boots.",
  ],
  diveSkip: [
    "None of them? They heard that, you know.",
    "Three cards, and you take NOTHING. My ex-wife had that kind of taste.",
  ],
  diveGrand: [
    "{find}. That was in my OFFICE. Behind a guardian. For a REASON.",
    "Take {find}. Fine. I’ll just write ‘stolen’ again. I’ve got a stamp.",
  ],
  diveFind: [
    "{find}! I’ve been looking for that! It was in the chest marked ‘don’t look’.",
    "You found {find}. It’s haunted. It isn’t. But now you’ll wonder.",
  ],
  diveSharpen: [
    "You’re SHARPENING {card}? In a room full of AIR? There’s a rule about that. I’ll invent it later.",
    "{card}, only pointier. Wonderful. I’ll tell everyone to stand further back.",
  ],
  diveDrop: [
    "Goodbye, {card}! It’s in the sea now. We’re ALL in the sea. It’s about there.",
    "You’re throwing away {card}? It has FEELINGS! It doesn’t. It’s cardboard. It’s wet cardboard.",
  ],
  diveTwin: ["Two of {card}. Now they’ll argue about which one’s real. I know I would."],
  divePocket: [
    "That’s my air. I keep it there for the plants. The plants are plastic. It’s still MY air.",
    "An air pocket. No smoking, no running, no breathing. You’ve read the sign.",
  ],
  diveRest: [
    "Take your time. We’ll all just wait outside. With our teeth.",
    "Having a rest? In a SHIPWRECK? You people can relax anywhere.",
  ],
  diveNap: ["You weren’t even tired! That was a nap out of SPITE!"],
  diveShop: [
    "Welcome to the gift shop! Every exit leads through it. Including the holes.",
    "{n} pearls! Come in, come in! Don’t touch anything! Buy everything!",
  ],
  divePoor: [
    "{n} pearls. For that you can LOOK at the counter. Not the whole counter.",
    "{n} pearls? I’ll sell you the sentence ‘no’.",
  ],
  diveBuy: [
    "{thing}, {n} pearls. No returns. No receipts. No witnesses.",
    "Sold! {thing}! One careful owner. One careless owner. You’re the third.",
  ],
  diveNothing: [
    "You came in, you dripped on the carpet, and you’re LEAVING?",
    "Nothing at all? I put on the CLEAN hat for this!",
  ],
  diveDeal: [
    "Pleasure doing business! Don’t read the back. There’s nothing on the back. Don’t READ it.",
    "Shake on it! Ow. Mind the claw. No, YOU mind the claw.",
  ],
  diveNoDeal: [
    "No? You’re saying no to THIS face? It took me years to grow this face.",
    "Suit yourself. I’ll offer it to the next diver. I’ll offer him YOU.",
  ],
  // The end. {n} is the room you got to.
  diveBeaten: [
    "I’m not beaten. I’m lying down in a TACTICAL way. Take the hat. Don’t take the hat!",
    "You win. The ship’s yours. There’s some damp. There’s ONLY damp.",
  ],
  diveEarly: [
    "Room {n}! That’s the LOBBY! You drowned in the LOBBY!",
    "Already? I hadn’t even finished the welcome speech. There was a SONG.",
  ],
  diveWon: [
    "Room {n}. I’ll put up a little plaque. ‘Mind the step.’",
    "You’re staff now. You start tomorrow. You’re the ghost in cabin {n}.",
    "The sea keeps what it gets. I keep what the sea keeps. That’s called a lease.",
  ],
  pokeCaptain: [
    "Don’t touch the hat. The hat’s in charge. I just carry it.",
    "You can’t poke a captain! It’s mutiny! It’s TICKLISH mutiny!",
  ],
  pokeOrders: [
    "I’m giving ORDERS here. {foe}, bite whoever’s poking me.",
    "Poke {foe}. Go on. {foe} LOVES it. {foe} doesn’t love it.",
  ],
  pokeDeck: ["{n} cards in that deck and not one of them says ‘leave the crab alone’?"],
  pokeLow: ["{n} health, and this is how you spend your time? I’m touched. LITERALLY."],

  // ── High Tide: it runs the stall, in a rain hat ──────────────
  // {n} is a number of points, pearls, hands or tides. {kind} is a poker hand and
  // {shell} one of the shells it sells.
  tideHello: [
    "Beachfront casino, they said. Great location, they said.",
    "Same cards for you and me. My castle has a better view.",
    "The sea comes in at every table. I just sell the shells.",
    "I drowned once. Worst Tuesday of my life. Let’s go!",
  ],
  tideBack: [
    "Tide {n}. I kept your bucket. I also used your bucket.",
    "You left during tide {n}. The sea did NOT wait politely.",
  ],
  tideOneHand: [
    "{n}. In ONE hand. What do I do with the other three? Wave?",
    "{kind}, {n}, done. I’d packed SANDWICHES for this tide.",
    "One hand?! The sea hadn’t even taken its shoes off!",
  ],
  tideRecord: [
    "{n}?! I don’t have enough legs to count to {n}!",
    "{n}. That’s the biggest hand I’ve seen here. I’m hiding the good shells.",
  ],
  tideClose: [
    "On the LAST hand. I’d already sold your bucket!",
    "Your last hand! My heart! I have three! ALL THREE HURT!",
    "So close. I had my little ‘closed’ sign out and everything.",
  ],
  tideTiny: [
    "{n}. The sea saw that. The sea is laughing.",
    "{n} points. I’ve sneezed bigger sandcastles.",
    "{kind}. {n}. Was that a hand or a cry for help?",
  ],
  tideNeed: [
    "One hand left and {n} to go. Want to buy a snorkel?",
    "{n} to go, one hand. I’m not worried. It isn’t MY castle.",
  ],
  tideStale: ["The fish has seen that one. The fish is a critic."],
  tideChain: [
    "{n} things happened. I counted. I had to sit down.",
    "Ding, ding, ding, {n} times. The neighbors are going to complain. I’M the neighbors.",
  ],
  tideShatter: [
    "Glass cards. On a beach. With bare feet. Lovely.",
    "That was glass! I have TEN FEET down here!",
  ],
  tideAte: [
    "The moon snail ate your {shell}. We don’t do refunds on lunch.",
    "It ATE the {shell}? I shook hands with that snail!",
  ],
  tideBurst: ["Pop! No returns on bubbles. It’s on the sign. The sign was a bubble."],
  tideCrabLost: [
    "Tide {n}. I didn’t drown. I’m taking a very long bath.",
    "My castle’s gone. Tide {n}. It was a TEAR-DOWN. I was renovating.",
    "I drowned on tide {n}. I’m a CRAB. Do you know how embarrassing that is?",
  ],
  tideCrabAhead: [
    "I did that one with {n} hands to spare. I spent them clapping. For me.",
    "{n} hands left over at my table. I’m not showing off. I’m INFORMING.",
  ],
  tideYouAhead: [
    "You needed fewer hands than me? Mine are claws. It’s not the same.",
    "Fine, yours was faster. Mine has a gift shop.",
  ],
  tideBuy: [
    "The {shell}! One owner. Quiet fellow. Left in a hurry.",
    "The {shell} for {n}. I’d have taken two. I mean, congratulations!",
    "Excellent choice. Hold it to your ear. That’s me, counting your pearls.",
    "Take good care of the {shell}. I found it this morning. I mean, my grandmother did.",
  ],
  buyHermit: [
    "Wait, that one’s OCCUPIED! That’s my cousin! …Eight pearls? Take him.",
    "The hermit? He still owes me rent! He IS rent now.",
  ],
  buyBarnacle: ["Barnacles. Very loyal. I’ve been trying to get rid of those for years."],
  tideStar: [
    "{kind}. The star likes that one now. Stars are easy to impress.",
    "One starfish, five arms, no opinions. My favorite employee.",
  ],
  tideBottle: [
    "Don’t drink it. Pour it on a card. Kevin drank it. Kevin’s a coaster now.",
    "House brand. Bottled by Mother. Stand back when you open it.",
  ],
  tideBroke: [
    "That was your last pearl! I’ll frame it. Next to the others.",
    "Zero pearls. You’re my favorite customer and you’re no use to me at all.",
  ],
  tideSell: [
    "The {shell} for {n}. It’s back on the shelf for triple. That’s called retail.",
    "I’ll take the {shell}. It has your fingerprints on it. That’s ‘vintage’.",
  ],
  tideReroll: [
    "Look {n} times, buy nothing. That’s a museum. This is a STALL.",
    "{n} times I’ve carried these in and out. I have a BACK, you know. It’s all back.",
  ],
  tideNothing: [
    "Nothing? NOTHING? I polished these! With my MOUTH!",
    "Just looking. Sure. The sea’s just looking, too.",
  ],
  tideRich: [
    "{n} pearls, and you’re going OUTSIDE with them? In this weather?",
    "You’ve got {n} pearls. I can hear them. I can’t hear anything else.",
  ],
  tideOffer: [
    "See the {shell}? {n} pearls. Don’t look at the others. The others are sad.",
    "The {shell} fell off a ship. I was nearby. With a rope.",
    "For you? The {shell}, {n} pearls. For the Lobster? A million.",
  ],
  tideNight: [
    "Night {n}. The water’s colder and I’ve got a hole in my hat.",
    "Night {n}. My castle has a night porter now. It’s Kevin.",
  ],
  tideSheet: [
    "The sheet had a better idea. The sheet ALWAYS has a better idea.",
    "Ooh. The sheet didn’t like that. It’s gone all quiet and papery.",
  ],
  // The end. {mine} is how many tides you beat and {theirs} how many it did.
  tideAll: [
    "All of them. ALL OF THEM. The sea is asking for your autograph.",
    "You beat the SEA. I live there! What am I supposed to tell it?!",
  ],
  tideLost: [
    "{mine} to my {theirs}. I’d like to speak to the moon’s manager.",
    "You lasted longer. In a castle made of DIRT. I’m going home.",
  ],
  tideWon: [
    "{theirs} to your {mine}! I’m king of the beach! It’s mostly underwater!",
    "Your castle was lovely. It’s soup now. {theirs} for the House!",
  ],
  tideEven: ["{mine} each. We both drowned at the same time. That’s practically a friendship."],
  pokeShell: ["Poke your {shell}. It can’t poke back.", "The {shell} is over there. This is the salesman."],
  pokeRain: ["The hat is for rain. Not for YOU. Although.", "You break it, you buy it. I’m eleven pearls."],
  pokePurse: ["{n} pearls in your pocket, and you’re poking the CASHIER?"],

  // The guests, before the third tide of a night. It knows all of them.
  guestSquid: [
    "The Squid! Don’t shake hands. It’s ALL hands. And ink.",
    "Hide the good cards. The Squid leaks when it’s happy.",
  ],
  guestJellyfish: [
    "The Jellyfish. No brain, no royalty. It voted against both.",
    "Here comes the Jellyfish. Kings mean nothing to it. NOTHING means anything to it.",
  ],
  guestWhale: [
    "The Whale’s getting in. Watch the water. See? That’s displacement.",
    "I told the Whale to stop at one drink. It was the harbor.",
  ],
  guestOctopus: [
    "The Octopus holds your cards for you. That’s how it starts.",
    "Eight arms, and it still wants something of yours to hold.",
  ],
  guestEel: [
    "The Eel’s in a hurry. So you’re in a hurry. That’s how eels work.",
    "The Eel took one of your hands. It doesn’t have any. It’s a sore point.",
  ],
  guestTurtle: [
    "The Turtle keeps everything. Its house is FULL. No throwing cards away!",
    "Nothing gets discarded with the Turtle around. It’s two hundred. It remembers the war.",
  ],
  guestGull: [
    "HOLD ON TO YOUR CARDS! It’s the Gull! I lost a sandwich and an uncle!",
    "The Gull. Two cards a visit. It calls that ‘chips’.",
  ],
  guestParrotfish: [
    "The Parrotfish hates repeats. I’ve told it that before. It left.",
    "The Parrotfish has seen everything once. Once is its limit.",
  ],
  guestWalrus: [
    "The Walrus wants five cards, every time. It has never said why.",
    "Five cards for the Walrus. Four is an insult. Six is a proposal.",
  ],
  guestShark: [
    "The Loan Shark. He charges by the card. I taught him that. I regret it.",
    "Smile at the Loan Shark. No. Fewer teeth than him. ALWAYS fewer teeth.",
  ],
  guestStingray: [
    "The Stingray halves everything. You should see it at a birthday party.",
    "Half points, half mult. The Stingray’s only here for half the evening. The wrong half.",
  ],
  guestLobster: [
    "The Lobster. In MY tide pool. Beat him. Beat him and shells are HALF PR– no. But beat him!",
    "HIM. He pinches your shells shut. That’s MY move! He got it from ME!",
    "The Lobster’s here. I’m not shaking. The hat is shaking. Drown him. He can’t drown. TRY.",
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

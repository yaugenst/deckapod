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

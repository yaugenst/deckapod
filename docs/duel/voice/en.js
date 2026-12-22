// The crab's script.
//
// Who it is: it calls itself the House. It runs a card table in a tide pool and
// believes it owns a casino. It is vain, theatrical and petty, certain that it
// has never lost, and it hides three cards under its shell, badly. It names
// every creature it plays and mourns each one. It is writing a memoir. The
// Lobster is its nemesis, Mother has opinions, and the tab is in pearls.
//
// Lines are grouped by occasion. {words} in braces are filled in, and a line is
// left out while its words are unknown. A translation should tell its own jokes
// in this voice rather than follow these word by word.
export const names = [
  "Gary", "Brenda", "Kevin", "Doris", "Nigel", "Susan", "Keith", "Barbara", "Derek", "Linda", "Trevor", "Maureen",
  "Clive", "Janet", "Norman", "Sheila", "Howard", "Debbie", "Colin", "Pam", "Roger", "Tina", "Stan", "Gladys", "Phil",
  "Enid", "Barry", "Carol", "Dennis", "Mildred", "Big Steve", "Little Steve", "Other Steve", "Uncle Ray", "The Intern",
  "Jennifer", "Gavin", "Lorraine", "Bernard", "Beverly", "Craig", "Edna", "Terry", "Yvonne", "Horace", "Peggy",
  "Leonard", "Wendy", "Cousin Lou", "Monsieur Paul",
];

export const lines = {
  // ── Sitting down ─────────────────────────────────────────────
  hello: [
    "Welcome to my casino. Yes, it’s damp. It’s atmosphere.",
    "They call me the House. Well. I call me the House.",
    "I have never lost a game. The records say otherwise. The records got wet.",
    "Sit. Cut the deck. Ignore the cards under my shell. What cards?",
    "Three cards hidden? Me? Officer, I’m a crab.",
  ],
  greet: [
    "Oh good. My retirement plan is here.",
    "Mother says I should be nicer to guests. Mother doesn’t play cards.",
    "I’ve already written the chapter where I win this one.",
    "New hat. Say something about the hat. No? Fine. Deal.",
    "A minute of silence for {dead}. …That’s plenty. Deal.",
    "{dead} would have loved this. {dead} loved watching me win.",
    "The Lobster has a bigger casino. The Lobster also has a personality problem.",
  ],
  beaten: [
    "About last time: the tide was wrong, the light was wrong, and I was a different crab.",
    "I practiced all night in front of a mirror. The mirror won.",
    "I told the Lobster I let you win. If the Lobster asks, I let you win.",
    "I haven’t slept. I don’t have eyelids for it. I mean I do. Deal.",
    "I dreamt of {dead} again. {dead} says hello. {dead} says you’re a menace.",
    "Last time you got lucky with {killer}. I’ve had {killer} banned. Mentally.",
  ],
  beatenAgain: [
    "Best of {best}. That was always the deal.",
    "Best of {best}. It’s in the house rules. I’m writing them now.",
    "Nobody told you it’s best of {best}? Awkward.",
  ],
  winner: [
    "Ah, my favorite kind of customer. The losing kind.",
    "Back to pay your tab? You’re at {tab} pearls.",
    "I kept your chair warm. With my whole body.",
    "I’ve framed our last game. It’s over the bar. It’s the only thing over the bar.",
    "Same again? I’ll go easy on you. That was a joke. I practice them on Kevin.",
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
  yourGhost: ["Dead sailors. At least two of them owe me money.", "Ghosts, is it? They cheat, you know. They’re see-through and they still cheat."],
  first: ["I go first. It’s my table.", "Age before beauty. I’m both. I start."],
  second: ["You start. I like to watch people make mistakes early.", "After you. No, please. I insist. I’m peeking."],

  // ── Its beloved staff ────────────────────────────────────────
  meet: [
    "This is {unit}. Be nice.",
    "Everyone, {unit}. {unit}, everyone.",
    "{unit} is new. Don’t get attached. I already am.",
    "Go on, {unit}. Make Mother proud.",
    "{unit} aced the interview. There was no interview.",
    "{unit} brought sandwiches. You can’t have one.",
    "Stand up straight, {unit}. We have company.",
    "{unit} does my taxes. Fear {unit}.",
    "Careful. {unit} bites. {unit} bit ME.",
    "{unit} wants to be an actor. Today, {unit} is a wall.",
  ],
  boast: [
    "Meet my lawyer, {unit}.",
    "I raised {unit} from an egg. It was not a small egg.",
    "{unit} ate the last referee.",
    "{unit} doesn’t do small talk. {unit} doesn’t do small anything.",
    "Drumroll, please. No? Fine. {unit}!",
    "I was saving {unit} for the Lobster. You’ll do.",
  ],
  mourn: [
    "{unit}! NO!",
    "You monster. {unit} was two days from retirement.",
    "{unit} had tickets to the opera.",
    "{unit} still owed me lunch.",
    "Somebody has to tell {unit}’s eggs. Not me. I’ll cry.",
    "This goes in the memoir. Chapter twelve: {unit}.",
    "Was that necessary? {unit} was just standing there. Menacingly.",
    "{unit}. Gone. I’d name a cocktail after {unit}, but we only have brine.",
    "I never told {unit} I was proud. I wasn’t. But I never said it.",
    "A {killer}? {unit} deserved a better villain.",
    "I will remember that {killer}.",
    "We’ll keep your locker as it is, {unit}.",
  ],
  mournMany: [
    "The staff meeting is going to be very short.",
    "{n} funerals. In one evening. Do you know what flowers COST down here?",
    "I’m running out of names.",
    "I’ll need a bigger wall for the photos.",
  ],
  avenged: [
    "That was for {unit}.",
    "Rest easy, {unit}. It’s done.",
    "{unit} sends regards.",
    "I said I’d remember that {killer}. I remembered.",
  ],
  proud: [
    "Good work, {unit}!",
    "THAT’S my {unit}!",
    "Did you see {unit}? I taught {unit} that.",
    "{unit} gets the good chair tonight.",
    "Snip. Beautiful, {unit}. Snip.",
  ],
  veteran: ["{unit} is employee of the month.", "{unit} is still here. {unit} is asking for a raise.", "Look at {unit}. Not a scratch. Some scratches."],

  // ── The fight ────────────────────────────────────────────────
  impressed: [
    "Hm. That was… competent.",
    "Who taught you that? Was it the Lobster?",
    "I saw that coming. I just chose to be surprised.",
    "Rude.",
    "Luck. Write that down, somebody. LUCK.",
    "I’d clap, but I’d cut myself.",
    "No, no. That’s illegal. Is that illegal? I’ll make it illegal.",
    "Fine. That was good. Don’t let it go to your head. It would be lonely there.",
  ],
  amused: [
    "Oh, please do that again.",
    "Interesting. Wrong, but interesting.",
    "I’m framing that move. It goes next to the other one.",
    "Were you sure? You looked so sure.",
    "Did your elbow do that? Tell me it was your elbow.",
    "I’m not laughing. Crabs always look like this.",
  ],
  comeback: [
    "And THAT, my friend, is called acting.",
    "I was never worried. The sweating is decorative.",
    "You thought you had me. I also thought you had me. What a twist.",
  ],
  collapse: [
    "Nobody panic. I SAID NOBODY PANIC.",
    "I was letting you feel included.",
    "This is the part in the memoir where I lose everything. It gets better. It has to get better.",
  ],
  ouch: [
    "OW! That was my good side!",
    "I’m mostly shell and FEELINGS.",
    "I felt that in all ten legs.",
    "Not the face! It’s all face! NOT THE FACE!",
    "That’s coming out of your deposit.",
    "Mother! MOTHER! They’re hitting me!",
  ],
  tickle: ["Ow. No. Didn’t hurt. Ow.", "Is that all? Please say that’s all.", "Not the shell! It’s a rental!", "You missed. You hit me, but spiritually, you missed."],
  smack: [
    "Crunch.",
    "Did that hurt? Asking for a friend. I’m the friend.",
    "You’re leaking. Is that normal for you?",
    "Compliments of the House.",
    "Hold still. This is delicate work.",
    "Put it on your tab.",
  ],
  cleared: ["Well. Suddenly so much parking.", "Who’s going to sweep that up? Not me. I walk sideways.", "Everybody out of the pool!"],
  gulp: [
    "That’s… large. Is it with you?",
    "{killer}? Nobody said you could bring a {killer}.",
    "Does it bite? It looks like it bites.",
    "I’m not scared. My legs are just excited.",
  ],
  traitor: ["A crab! Fighting for YOU! After everything I did for crabs!", "Is that a crab? Don’t look at me like that, {killer}. You chose this."],
  spell: [
    "Behold. Science.",
    "I found that one in a bottle.",
    "I don’t know what it does either. EXCITING.",
    "Abracadabra, and so on.",
    "One of my hidden c– one of my REGULAR cards.",
  ],
  sweating: [
    "It’s fine. I’m fine. Is it warm? It’s very wet for how warm it is.",
    "This is part of the plan. The plan is new. The plan is thirty seconds old.",
    "If I go down, the hat goes to Kevin.",
    "Let’s not do anything we’d both regret. Especially you. Regret something.",
    "I’ll give you eleven pearls to walk away. Nine. I have nine.",
  ],
  circling: [
    "I can hear your heart from here. It’s asking for me.",
    "Any last cards?",
    "Would you like to say something for the memoir?",
    "I’ve ordered the victory cake. Don’t make me waste cake.",
  ],
  healing: ["Stop getting better. It’s unsporting.", "Medicine. At a card table. Shameful.", "Undo that. I worked hard on that."],
  wasteful: [
    "Done already? You left mana on the table. I’ll just… take that.",
    "That’s your whole turn? I put on the hat for this.",
    "You had more in you. I counted. I mean, I guessed.",
  ],
  overfull: ["Too many cards. I have that with legs.", "Oh no. Your card. Anyway.", "There it goes. It would have been the good one, too."],
  empty: ["You’re out of cards! I’m never out of cards. Don’t ask why."],

  // ── Waiting for you ──────────────────────────────────────────
  waiting: [
    "Take your time. I’m only getting older and more beautiful.",
    "I’ve molted faster than this.",
    "The tide went out. The tide came in. The tide asked about you.",
    "Blink twice if you’re stuck. I can’t help. I’d just like to know.",
    "I’ve finished chapter nine while you were thinking. You’re not in it.",
    "Mother plays faster, and Mother is a rock now.",
  ],
  peeking: ["Just stretching.", "Don’t mind me. My eyes do this.", "I’m admiring your table manners. And your left-most card. Your MANNERS."],
  caught: [
    "I was looking at the wallpaper.",
    "It’s a medical condition.",
    "How dare you look at me while I look at your cards.",
  ],
  whistling: ["♪ Hm hm hmmm, nobody’s cheating, hmmm ♪", "♪ La la la, three regular cards ♪"],
  asleep: ["Zzz… put it on the tab… zzz…", "Zzz… no, Lobster, YOU’RE overrated… zzz…", "Zzz… Gary… run… zzz…"],
  woken: ["I wasn’t asleep. I was resting my stalks.", "WHO’S THERE? Oh. You. You moved. Finally.", "I had the most wonderful dream. You weren’t good in that either."],
  hasty: ["You didn’t even look at me.", "That fast? I hadn’t finished posing."],
  scheming: [
    "Let me count on my legs. I’ll need all of them.",
    "Shh. The House is thinking.",
    "I know exactly what to do. I’m just enjoying the attention.",
    "What would Mother do? No. Too violent.",
    "Let me check the rule book. I ate the rule book.",
  ],

  // ── Being bothered ───────────────────────────────────────────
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
  aimed: ["Let’s talk about this.", "Not me. Him. Aim at him. Which him? ANY him.", "Put that down. We’re friends. Are we friends?", "You wouldn’t. Would you? You would."],
  spared: ["Ha. Knew it.", "I wasn’t scared. That’s how I breathe."],

  // ── The analysis sheet beside the table ──────────────────────
  asked: [
    "Looking up the answers? In front of me? I respect it.",
    "Don’t trust that sheet. I used to date that sheet.",
    "Oh, we’re using notes now. I’ll just get my three c– never mind.",
    "What does it say about me? Does it say I’m handsome?",
  ],
  sheetBad: [
    "Ooh. Even the sheet winced.",
    "Minus {n}! I couldn’t have done it better for you.",
    "Don’t look at the sheet. Look at me. Look at my happy little face.",
    "The sheet is being kind, you know. I saw its first draft.",
  ],
  sheetGood: ["The sheet liked that. The sheet is fired.", "Best move, it says. Teacher’s pet.", "You found it. I was hoping you’d trip."],

  // ── Getting up ───────────────────────────────────────────────
  won: [
    "The House wins! The House ALWAYS wins! Somebody tell the Lobster!",
    "Good game. For me. For you it was a game.",
    "That’s {tab} pearls on your tab. I take cash, credit and compliments.",
    "I’d like to thank Mother, Kevin, and your third turn.",
    "I’ll put your picture on the wall. The low wall. By the drain.",
    "I barely tried. I’m lying. I tried so hard. LOOK AT ME.",
    "And they said a crab couldn’t. Nobody said that? Somebody should have.",
  ],
  lost: [
    "I demand a recount. Count my legs. Count everything.",
    "The sun was in my eyes. We’re under water. It was in my EYES.",
    "I had something in my claw. It was my other claw.",
    "You win. This time. In this ocean. On this Tuesday.",
    "Fine. Take the pearls. Leave the hat. LEAVE THE HAT.",
    "In the memoir, I win this one. In the memoir you’re also shorter.",
    "Kevin shuffled. Blame Kevin. We’ll all blame Kevin.",
    "I wasn’t even using my good cards. They’re under my– nowhere.",
    "I let you win. Ask anyone. Don’t ask anyone.",
    "Beaten by {killer}. Put THAT on my rock.",
  ],
  even: ["Nobody wins? NOBODY? I don’t have a face for this.", "A draw. So we both lost. I blame you for my half."],
};

// Die Krabbe auf Deutsch.
//
// Same crab as in en.js, with its own jokes. Here it runs a Spielbank with house
// rules, a works council and a bar tab on a beer mat. Mutti has opinions, the
// Hummer is opening new branches, and Günther gets the blame. The staff comes
// from a bowling club. Names can be anyone, so lines avoid „er“ and „sie“, and
// card names come without an article.
export const names = [
  "Günther",
  "Renate",
  "Horst",
  "Uschi",
  "Manfred",
  "Gisela",
  "Detlef",
  "Heidemarie",
  "Jürgen",
  "Rosi",
  "Klaus-Dieter",
  "Ingeborg",
  "Wolfgang",
  "Bärbel",
  "Siggi",
  "Moni",
  "Herbert",
  "Waltraud",
  "Ernst-August",
  "Hannelore",
  "Rüdiger",
  "Elke",
  "Karl-Heinz",
  "Trude",
  "Volker",
  "Hildegard",
  "Egon",
  "Marlies",
  "Norbert",
  "Gerlinde",
  "Lothar",
  "Brigitte",
  "Eberhard",
  "Edeltraud",
  "Großer Manni",
  "Kleiner Manni",
  "Noch ein Manni",
  "Onkel Heinz",
  "Tante Käthe",
  "Schwager Udo",
  "Praktikant Nr. 7",
  "Kevin",
  "Chantal",
  "Frau Doktor Brandt",
  "Hausmeister Kowalski",
  "Ulf",
  "Annegret",
  "Dieter",
  "Roswitha",
  "Bernd",
];

export const lines = {
  // ── At the door: the front page ──────────────────────────────
  door: [
    "Immer rein, immer rein. Füße abtreten. Alle.",
    "Such dir einen Tisch aus. Ich gewinne an jedem.",
    "Willkommen! Hier geht alles mit rechten Dingen zu. Das muss ich sagen, steht im Vertrag.",
    "Kundschaft! Günther, tu beschäftigt!",
    "Wir haben offen. Wir haben immer offen. Die Tür ist weggerostet.",
  ],

  // ── Sitting down: one line, about the last match or your deck ─
  hello: [
    "Willkommen in meiner Spielbank. Ja, es ist feucht. Das ist Ambiente.",
    "Man nennt mich das Haus. Also, ich nenne mich das Haus.",
    "Ich habe noch nie verloren. In den Unterlagen steht was anderes. Die Unterlagen sind nass geworden.",
    "Drei Karten versteckt? Ich? Herr Wachtmeister, ich bin eine Krabbe.",
  ],
  beaten: [
    "Wegen neulich: Das Licht war schlecht, die Strömung war schlecht, und ich war krankgeschrieben.",
    "Dem Hummer habe ich gesagt, ich hätte dich gewinnen lassen. Falls er fragt: Ich habe dich gewinnen lassen.",
    "Ich habe wieder von {dead} geträumt. {dead} lässt grüßen. {dead} sagt, du bist eine Zumutung.",
    "Letztes Mal hattest du Glück mit {killer}. {killer} hat jetzt Hausverbot. Innerlich.",
  ],
  beatenAgain: [
    "Wir spielen Best of {best}. Das war immer so abgemacht.",
    "Best of {best}. Steht in der Hausordnung. Ich schreibe sie gerade.",
  ],
  winner: [
    "Ah, meine liebste Kundschaft. Die, die verliert.",
    "Na, den Deckel bezahlen? Da stehen {tab} Perlen drauf.",
    "Unsere letzte Partie hängt gerahmt über der Bar. Sonst hängt da nichts.",
  ],
  mirror: [
    "Das ist mein Deck. Das ist GENAU mein Deck. Einer von uns geht sich jetzt umziehen.",
    "Du hast abgeschrieben. Ich bin gerührt. Mein Anwalt ist weniger gerührt.",
  ],
  yourClaw: [
    "Krabben. Du bringst KRABBEN mit. An MEINEN Tisch.",
    "Das ist die Verwandtschaft aus Cuxhaven. Haben die was über mich gesagt? Was haben die gesagt?",
  ],
  yourStorm: [
    "Blitze. Unter Wasser. Weiß das Ordnungsamt davon?",
    "Ach, ein Zauberkasten. Ich habe schon bessere Zauberer gegessen.",
  ],
  yourDeep: [
    "Schildkröten. Wunderbar. Ich sage dann mal Weihnachten ab.",
    "Das langsame Deck. Erst werde ich alt, und DANN gewinne ich.",
  ],
  yourGhost: [
    "Tote Matrosen. Zwei von denen haben hier noch einen Deckel offen.",
    "Gespenster also. Die sind durchsichtig und schummeln TROTZDEM.",
  ],

  // ── Its own creatures ────────────────────────────────────────
  // One that had been around for a while, or had done something, is dead.
  fall: [
    "{unit}! {turns} Züge waren wir zusammen! Ich hatte kürzere Ehen.",
    "{turns} Züge, und {unit} war kein einziges Mal krank.",
    "{unit} hat {kills} von deinen mitgenommen. Das kommt auf den Grabstein.",
    "{killer}. Den Namen ritze ich in die Wand. Direkt unter {unit}.",
    "{unit} hat den Geburtstag vom Hummer überlebt. Und dann das: {killer}.",
    "{unit} sollte die zweite Filiale übernehmen. Das Türschild war schon fertig.",
    "{unit} hatte noch 31 Tage Resturlaub.",
    "Einer muss dem Kegelclub sagen, dass {unit} nicht mehr kommt. Ich nicht. Ich weine sonst.",
    "Dein Spind bleibt, wie er ist, {unit}.",
  ],
  avenged: [
    "DAS war für {unit}.",
    "Ruhe sanft, {unit}. {killer} ist jetzt Suppe.",
    "Schöne Grüße von {unit}, {killer}.",
  ],
  // One move of yours killed three or more, or one of its own did.
  wipeYou: [
    "{card}, und {n} von meinen Leuten sind weg. Die Betriebsversammlung morgen wird kurz.",
    "{card}. {n} Beerdigungen. Weißt du, was Kränze hier unten KOSTEN?",
    "{n} auf einmal, und der ganze Betriebsrat war dabei. Also, es ist nicht ALLES schlecht.",
  ],
  wipeCrab: ["{n} auf einmal! Applaus für {card}! Ach, stimmt. Da klatscht ja keiner mehr."],

  // ── Yours ────────────────────────────────────────────────────
  yourFall: [
    "{card} kommt bei mir an die Wand. Über den guten Sessel.",
    "{card}. {turns} Züge lang musste ich da hingucken. Fast werde ich es vermissen. Nein.",
    "Mach’s gut, {card}. {unit} konnte dich nie leiden.",
    "{card} ist hin. Umtausch nur mit Kassenbon.",
  ],
  dreaded: [
    "{card}. Mein ganzer Plan hieß „Hoffentlich nicht {card}“.",
    "Ich hab’s gerochen. {card}. Bis hierher hab ich’s gerochen.",
    "Nicht {card}. Alles, nur nicht {card}. Das habe ich laut gesagt, oder?",
  ],
  relief: ["{card}? … Nein? Gut. Dann entkrampfe ich mal. Das dauert. Ich habe zehn Beine."],
  // The card that beat it last time is back.
  again: ["{card}. Wir kennen uns.", "{card} hat hier HAUSVERBOT. Das ging per Einschreiben raus."],
  traitor: [
    "Eine Krabbe! Für DICH! Nach allem, was ich für die Krabben getan habe! Guck mich an, {card}. GUCK mich an.",
  ],
  tradeYou: ["{unit} gegen {card}? Das ist Raub. Mit Raub kenne ich mich aus."],
  tradeCrab: ["{card} für {unit}? Solche Geschäfte mache ich die ganze Nacht."],

  // ── The match turns ──────────────────────────────────────────
  swingYou: [
    "Mir ging es gut. Dann kam {card}. Frag, wen du willst. GUT ging es mir.",
    "{card}, genau dahin. … Wer hat dir das verraten?",
    "{card}. Den Namen merke ich mir. In den Memoiren steht der unter „Schuldige“.",
  ],
  swingCrab: ["Und genau DAFÜR ist {card} da.", "{card}. Darauf habe ich die ganze Zeit gesessen. Wörtlich."],
  turnaroundYou: ["Vor einer Minute war ich am GEWINNEN. Die Rede war fertig. Und jetzt: {card}."],
  turnaroundCrab: [
    "Und DAS nennt man Schauspielkunst.",
    "Du dachtest, du hast mich. Ich dachte auch, du hast mich. Was für eine Wendung.",
  ],
  closeCrab: [
    "Noch {health} Leben. Völlig ausreichend. Andere Krabben haben auch nur eins.",
    "Nicht nachrechnen! Ich sehe doch, dass du nachrechnest. {health}. So. Und jetzt hör auf.",
    "Wenn ich untergehe, kriegt Günther den Hut.",
  ],
  closeYou: [
    "Noch {health}. So was runde ich normalerweise ab.",
    "Noch {health}! Die Siegestorte ist bestellt. Die nehmen die nicht zurück.",
  ],
  threat: [
    "Hier liegen {damage} Schaden. Da drüben {health} Leben. Ich sag ja nichts. Ich sag’s nur.",
    "{damage} bei mir. {health} bei dir. Ich denke nur laut.",
  ],
  missedWin: [
    "Du HATTEST mich. Lag alles da. Günther hatte schon den Hut auf.",
    "Das wäre er gewesen. Der Sieg. Ich hatte schon die Augen zu.",
    "Du hättest mich gerade erledigen können. Ich sage nicht, wie. {card}. Es war {card}.",
    "Mein Testament war fertig. Alles an Mutti. Und dann machst du DAS.",
  ],
  mistake: [
    "Und {card}? Davor hatte ich mich schon versteckt. Unterm Tisch.",
    "Nicht {card}? Ich war auf alles gefasst. Ich bin immer noch gefasst. Mir tun die Beine weh.",
  ],
  brilliant: [
    "Dreimal nachgerechnet. {card} war einfach richtig. Widerlich.",
    "{card}. Na schön. Das war gut. Sag’s nicht dem Hummer.",
  ],
  // It is not supposed to know what you hold.
  unspent: [
    "Noch {mana} Mana, und {card} bleibt sitzen? Also, FALLS du so was hast. Woher soll ich das wissen.",
    "Warum nicht {card}? … Rein theoretisch. Ich sehe deine Hand ja nicht. Keiner sieht die.",
  ],
  burn: ["Und weg ist {card}. Das wäre natürlich die gute gewesen."],

  // ── You and the crab ─────────────────────────────────────────
  aimed: [
    "Lass uns darüber reden.",
    "Nicht auf mich. Auf den da. Auf welchen? IRGENDEINEN.",
    "Leg das weg. Wir sind Freunde. Sind wir Freunde?",
    "Das traust du dich nicht. Oder? Doch, du traust dich.",
  ],
  spared: ["Ha. Wusste ich’s doch.", "Ich hatte keine Angst. Ich atme so."],
  caught: [
    "Ich habe mir die Tapete angesehen.",
    "Das ist was Medizinisches. Ich habe ein Attest.",
    "Was fällt dir ein, mich anzugucken, während ich dir in die Karten gucke?",
  ],
  asked: [
    "Spickst du? Direkt vor meinen Stielaugen? Respekt.",
    "Trau dem Zettel nicht. Ich war mal mit dem Zettel zusammen.",
    "Ach, heute mit Unterlagen. Dann hole ich mal meine drei K– vergiss es.",
    "Was steht da über mich? Steht da, dass ich gut aussehe?",
  ],
  asleep: [
    "Zzz … schreib’s auf den Deckel … zzz …",
    "Zzz … nein, Hummer, DU wirst überschätzt … zzz …",
    "Zzz … Günther … lauf … zzz …",
  ],
  woken: [
    "Ich habe nicht geschlafen. Ich habe nur die Stielaugen hochgelegt.",
    "WER IST DA? Ach. Du. Du hast gezogen. Na endlich.",
    "Ich hatte so einen schönen Traum. Da konntest du es auch nicht.",
  ],
  // In this order. A card falls out at the fourth.
  poke: [
    "Hey.",
    "Stupst du alle an, mit denen du um Perlen spielst?",
    "Lass das. Ich kriege schnell blaue Flecken.",
    "Die lag da schon. Die Karte lag da SCHON.",
    "Ich habe Scheren, weißt du? Zwei. Eine für jedes deiner Probleme.",
    "Noch einmal. Trau dich. Dann schreie ich.",
    "AAAAAAAAH!",
    "Das erzähle ich dem Hummer. Wir reden nicht miteinander. Dafür fange ich WIEDER AN.",
    "Na schön. Dann stups halt. Zehn Beine, null Rechte.",
  ],

  // ── Getting up ───────────────────────────────────────────────
  won: [
    "Das Haus gewinnt! Und {unit} bekommt heute den guten Sessel!",
    "{unit} hat das letzte Wort. Wie immer. Du müsstest mal unsere Sitzungen erleben.",
    "Macht {tab} Perlen auf deinem Deckel. Ich nehme bar, Karte und Komplimente.",
    "Ich habe mich kaum angestrengt. Gelogen. Ich habe mich SO angestrengt. GUCK MICH AN.",
  ],
  lost: [
    "Besiegt von {killer}. Schreib DAS mal auf meinen Grabstein.",
    "Du hast nicht gewonnen. {killer} hat gewonnen. Du warst nur dabei.",
    "In den Memoiren gewinne ich das hier. Und du bist kleiner.",
    "Günther hat gemischt. Günther ist schuld. Einigen wir uns auf Günther.",
    "Ich verlange eine Nachzählung. Zähl meine Beine. Zähl alles.",
  ],
  even: ["Keiner gewinnt? KEINER? Dafür habe ich gar kein Gesicht."],

  // ── Mau-Mau: it wears cat ears for this one ──────────────────
  mauHello: [
    "Willkommen beim Mau-Mau. Ohren sind Pflicht. Also für mich.",
    "Kein Wort über die Ohren. Die waren im Angebot.",
    "Mau. Das ist Katzisch und heißt: Du hast ein Problem.",
  ],
  mauWish: [
    "{Suit}, bitte. Und ein Handtuch.",
    "{Suit}. Passt zu meinen Ohren.",
    "Ich wünsche mir {suit}. Ich habe meine Gründe. Die gehen dich nichts an.",
    "{Suit}! Das kam mir im Traum. Der Hummer hat darin geweint.",
  ],
  mauYourWish: [
    "{Suit}? Meine Lieblingsfarbe. Meine absolute Lieb– WER mag denn {suit}?!",
    "{Suit}. Du hast mit dem Hummer gesprochen.",
  ],
  // Sevens that add up: on you, and on the crab.
  mauTake: [
    "Nimm {n}. NIMM {n}! Ach, das ist schöner als Oper.",
    "{n} Karten. Ich hole dir eine Schubkarre.",
  ],
  mauStacked: ["Du hattest AUCH eine? Das macht {n}! Das war MEIN Witz!", "{n}?! Ich habe nur zwei Scheren!"],
  mauPaid: [
    "{n} Karten. Schön. Du kommst in das Buch. In das ANDERE Buch.",
    "Die {n} Karten hatte ich bestellt. Das war Absicht.",
  ],
  mauSkips: ["NOCH eine Acht. Sitz. Bleib. Feiner Gast."],
  mauYouSkip: ["Aussetzen? In meiner EIGENEN Spielbank? Mit MEINER Acht?"],
  mauOne: [
    "MAU! Eine Karte. Riechst du das? So riecht Gewinnen.",
    "Mau. Ganz lässig. Als wäre nichts. ES IST ALLES.",
    "Mau. Schnurr. Was Katzen eben so sagen. EINE KARTE!",
  ],
  mauYourOne: [
    "Eine Karte? Du hast nur noch EINE? Davon hat mir keiner was gesagt.",
    "Du hast eine Karte. Ich habe {n} und ein ungutes Gefühl.",
  ],
  mauFence: ["{n} Karten. Das ist keine Hand. Das ist ein Gartenzaun."],
  mauMissed: [
    "Du hattest doch {card}. Also. Du SIEHST aus wie jemand mit {card}.",
    "Nicht {card}? Gut geraten, dass du die hast. Ich sehe deine Karten ja nicht. Keiner sieht die.",
  ],
  mauWon: [
    "MAU-MAU! Und du hast noch {left}! Guck mich an! GUCK DIR DIE OHREN AN!",
    "Mau-Mau! Das macht {won} fürs Haus. Das lasse ich gravieren.",
    "Mau-Mau! Ich würde dir die Hand geben, aber da sind noch {left} Karten drin.",
  ],
  mauLost: [
    "{card}. Ausgerechnet. {card}!",
    "Ich hatte noch {left}. Das ist praktisch nichts. Das ist praktisch GEWONNEN.",
    "Jetzt reicht’s, die Ohren kommen ab. … Nein. Nein, ich brauche sie.",
  ],

  // ── Five-card draw: it has seen one western ──────────────────
  // {mine} is the crab’s hand and {yours} is yours.
  drawHello: [
    "Howdy. Das heißt auf Cowboy: Perlen her.",
    "Dieser Tisch ist zu klein für uns beide. Er ist wirklich sehr klein.",
  ],
  drawWon: [
    "{mine}! Yippie-ya-yeah! Sagt man das so? Das sagt man so.",
    "{mine}, Partner. *lüpft den Hut* *verliert den Hut* *sucht den Hut*",
  ],
  drawLost: [
    "{yours}?! Da brat mir einer eine Krabbe. Moment. NEIN.",
    "{yours}. Diese Stadt war schöner, bevor du kamst.",
  ],
  drawClose: ["Das haben wir BEIDE. {yours}. Und du gewinnst mit einer einzigen Karte? Ich esse den Hut."],
  drawTie: ["Gleichstand. Dann wird gezogen. Nein, ich meine: ZIEH! Hände an die– ach, vergiss es."],

  // ── Blackjack: the dealer is a cousin, and no relation ───────
  // {mine} and {yours} are totals.
  blackjackHello: [
    "Ich bin Lutz. Der Cousin. Die Krabbe kenne ich gar nicht. Soll ja sehr gut aussehen.",
    "Die Krabbe? Hat Pause. Ich bin Lutz. Hier: Schnurrbart.",
  ],
  blackjackBust: [
    "{yours}. Bei einundzwanzig ist Schluss. Steht auf dem Schild. Wir haben kein Schild.",
    "{yours}. Du warst so kurz davor aufzuhören.",
  ],
  blackjackDealerBust: [
    "{mine}. Das ist … zu viel. Sag’s nicht der Krabbe. Die nimmt das persönlich. HABE ICH GEHÖRT.",
    "{mine}. Das geht von meinem Schnurrbartgeld ab.",
  ],
  blackjackNatural: ["Einundzwanzig. Mit zwei Karten. Einmal die Taschen leeren, bitte."],
  blackjackClose: ["{mine} zu {yours}. Ein Punkt. Laut Vertrag tut es mir nicht leid."],

  // ── Cribbage: Mother taught it this one ──────────────────────
  cribbageHello: [
    "Cribbage. Hat mir Mutti beigebracht. Mutti schummelt.",
    "Die Mütze habe ich selbst gestrickt. Mit zehn Beinen. Es ist mehr so ein Knoten.",
  ],
  cribbageGood: [
    "{n} Punkte! In diesem Haus? Um diese Uhrzeit?",
    "{n} Punkte. Mutti will dich kennenlernen. LAUF.",
  ],
  cribbageBad: [
    "Minus {n}! Beim Cribbage! Das muss man erst mal können.",
    "Du hast MIR {n} Punkte gegeben. Ich werde sie in Ehren halten.",
  ],

  // ── A clearly worse move at one of the small tables ──────────
  sheet: [
    "Der Zettel sagt, das hat dich {n} Punkte gekostet. Der Zettel ist noch höflich.",
    "Minus {n}, steht da. Sogar der Zettel hat gezuckt.",
  ],
};

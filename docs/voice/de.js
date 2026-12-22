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
  // With real cards it knows your class, and dresses up as its own.
  yourWarlock: [
    "Hexenmeister. Du zahlst mit deinem eigenen Leben. Ich hätte dir einen DECKEL gemacht.",
    "Dämonen am Tisch. Meinetwegen. Aber mit Untersetzer.",
  ],
  yourHunter: [
    "Jäger also. Alles, was du hast, hat Zähne. Hast du die VORHER gefüttert?",
    "Keine Haustiere. Steht an der Tür. … WIE viele Haustiere?",
  ],
  yourWarrior: [
    "Krieger. So viel Rüstung. Ich bin mit meiner GEBOREN.",
    "Waffen bitte in den Schirmständer. Alle. Ich warte.",
  ],
  yourDruid: [
    "Druide. Du wirst nachher ein Bär. Bitte ein STUBENREINER Bär.",
    "Druide. Red nicht mit meinem Seetang. Der hatte ein schweres Jahr.",
  ],
  yourRogue: [
    "Schurke. Ich zähle jetzt die Löffel. Jetzt. Vor deinen Augen.",
    "Du bist Schurke? Mir fehlt nämlich ein Hut.",
  ],
  yourMage: [
    "Magier. Kein Feuer bei den Gardinen. Und keins bei MIR.",
    "Magier. Falls ich nachher ein Schaf bin, will ich das schriftlich.",
  ],
  yourShaman: [
    "Schamane. Du zahlst erst NÄCHSTEN Zug? Günther, können WIR das auch?",
    "Totems. Auf dem guten Filz.",
  ],
  yourPriest: [
    "Priester. Du klaust mir gleich das Personal und bist auch noch NETT dabei.",
    "Versteckt euch! ALLE! Da sitzt ein Priester!",
  ],
  yourPaladin: [
    "Paladin. Wie das glänzt. Ich kann mich in dir spiegeln. Ich sehe fantastisch aus.",
    "Paladin. Du verzeihst mir das hier alles, ja? Du musst. Das ist dein Beruf.",
  ],
  yourDeathknight: [
    "Todesritter. Der letzte hat Fußspuren aus EIS hinterlassen. Rat mal, wer ausgerutscht ist.",
    "Du weckst die Toten? Lass mal. Einigen schulde ich noch Geld.",
  ],
  yourDemonhunter: ["Dämonenjäger. Mit Augenbinde. Am Kartentisch. Na dann. Zieh eine Karte."],
  asWarlock: ["Heute bin ich Hexenmeister. Die Kerzen sind fürs Ritual. Und die Stromrechnung war hoch."],
  asHunter: ["Heute bin ich Jäger. Das sind meine wilden Tiere. Das da ist Günther im Mantel."],
  asWarrior: ["Heute bin ich Krieger. Die Hörner sind vom Karneval. Die WUT ist echt."],
  asDruid: ["Heute bin ich Druide. Ich bin eins mit dem Wald. Ich habe noch nie einen Wald GESEHEN."],
  asRogue: ["Heute bin ich Schurke. In meinem Hut steckt keine Karte. Die gehört dem Hut."],
  asMage: ["Heute bin ich Magier. Sieben Jahre studiert. Minuten. Sieben Minuten. Volkshochschule."],
  asShaman: ["Heute bin ich Schamane. Die Wolke war dabei. Es regnet auf mich. Unter WASSER."],
  asPriest: [
    "Heute bin ich Priester. Der Heiligenschein ist echt. Das ist kein Draht. Das ist ein dünner Segen.",
  ],
  asPaladin: [
    "Heute bin ich Paladin. Das ist ein Helm. Das ist kein Putzeimer. Den Henkel bitte ignorieren.",
  ],
  asDeathknight: ["Heute bin ich Todesritter. Eiskalt. Gnadenlos. Mit Kopfschmerzen. Daher der Beutel."],
  asDemonhunter: ["Heute bin ich Dämonenjäger. Die Augenbinde sitzt etwas tief. Meine Augen sind hier OBEN."],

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

  // It fears one card more than any other, and looks for it in your hand.
  fear: [
    "{card}. Hast du nicht. Oder? … Oder?",
    "Sag mir, dass das nicht {card} ist. Die eine da. Die GUCKT so.",
    "Heute Nacht im Traum: {card}. Und ich war das kalte Buffet.",
    "Wäre {card} dabei, läge das längst auf dem Tisch. Richtig? So läuft das doch. Richtig?",
  ],
  // The unit that killed its friend is about to get it.
  revenge: [
    "Das hier ist für {unit}.",
    "{killer}! Hier kommt die Rechnung von {unit}!",
    "{unit} war mit dem Kreuzworträtsel noch nicht fertig. Sag Tschüs, {killer}.",
  ],
  // Its turn is over, and that unit still stands.
  glare: [
    "{killer}. Ich weiß, wo du wohnst. Genau da. Auf dem Tisch.",
    "{killer} steht einfach so da. Da stand mal {unit}.",
    "{killer} und ich gehen nachher mal vor die Tür. Sobald wir wieder eine haben.",
  ],
  // The card you should have played last turn.
  late: [
    "Ach, JETZT {card}. Letzten Zug hätte ich geweint.",
    "{card}, mit einem Zug Verspätung. Wir danken für Ihr Verständnis.",
  ],

  // ── Ordinary moves, yours ────────────────────────────────────
  yourUnit: [
    "{card}. So was hatten wir auch mal. Hat die Gardinen gefressen.",
    "{card}? Wer hat DAS denn eingeladen?",
    "{card}, ja? Schuhe bitte ausziehen.",
    "Hm. {card}. Ich bleibe höflich, bis sich da was bewegt.",
    "{card} gehört zu dir? Dann bitte einmal ins Gästebuch eintragen.",
    "{card}. Haustiere kosten extra.",
  ],
  yourSpell: [
    "{card}! In geschlossenen Räumen!",
    "{unit}! Alles in Ordnung? Hat {card} dich erwischt?",
    "{card}. Dafür hat meine Versicherung eine eigene Seite.",
    "{card}? So was trägst du einfach mit dir rum? In der Hosentasche?",
    "{card}! Und ich hatte gerade gewischt!",
  ],
  yourTiny: [
    "Ein Mana. {card}. Ist zu Hause alles in Ordnung?",
    "Och. {card}. War das mit in der Packung?",
    "{card}! Fast wäre ich draufgetreten. Mit drei Füßen.",
  ],
  yourBig: [
    "{card}! {n} Mana! Was kriegt so was zu FRESSEN?",
    "{card}. Das ist keine Karte, das ist ein Gebäude.",
    "{card} bitte durch den Lieferanteneingang.",
  ],
  yourWall: [
    "{card}, mitten im Weg. Dann gehe ich außen rum. Seitwärts KANN ich.",
    "Ein Türsteher. {card}. Kriege ich auch einen? Günther, warum habe ich keinen?",
  ],
  yourTwin: [
    "NOCH MAL {card}? Wie viele gibt es davon?",
    "Schon wieder {card}. Beim ersten Mal war es schöner.",
  ],
  yourSpree: [
    "{n} Karten in einem Zug. Langsam. Günther schreibt mit.",
    "{n} Karten! Ist hier Räumungsverkauf?",
  ],
  yourCrowd: [
    "{n} Stück. Der Tisch ist für fünf reserviert.",
    "{n}! Ist das eine KAFFEEFAHRT? Ich kaufe keine Heizdecken!",
  ],
  yourHabit: [
    "Schon wieder {card}. Zum {n}. Mal. Das ersetzt keine Persönlichkeit.",
    "{card}, Nummer {n}. Der Knopf ist noch warm.",
  ],
  yourPass: [
    "Nichts? {n} Karten, und nichts?",
    "{n} Karten auf der Hand, und du guckst lieber mich an. Verständlich.",
  ],
  bitten: [
    "AUA! {n}! {card} hat mich GEBISSEN!",
    "{n} Schaden! Das war meine Schokoladenseite!",
    "{n}! {card}! Und ich dachte, das ist ein Haustier!",
    "Noch {health} Leben. Geht schon. Mehr als eins auf einmal benutze ich nie.",
    "{n} Schaden! Und die Kasse zahlt wieder NICHTS!",
  ],
  tickled: [
    "Eins. {card} macht EINEN Schaden. Das poliert Günther raus.",
    "War das {card}? Oder ZIEHT es hier?",
  ],

  // ── Ordinary moves, its own ──────────────────────────────────
  meet: [
    "Alle mal herhören, das ist {unit}. {unit}, das ist der Feind.",
    "{unit} ist neu hier. Seid nett. {unit} hatte eine schwere Woche.",
    "Komm rein, {unit}. Vorsicht, frisch gewischt. Hier ist IMMER frisch gewischt.",
    "{unit} fängt heute an. Kein Druck. Die letzten drei sind tot.",
    "Das ist {unit}. Frag nicht nach dem Tattoo.",
    "{unit}! Da bist du ja! Wieder Stau in der Strömung?",
    "Darf ich vorstellen: {unit}. Auf der Karte steht {card}, aber wir duzen uns hier.",
    "{unit} schuldet mir neun Perlen und arbeitet die jetzt ab.",
    "{unit} ist noch in der Probezeit. Wer da angreift, füllt das Formular aus.",
  ],
  meetBig: [
    "Alle aufstehen. {unit} braucht die ganze Bank.",
    "DAS ist {unit}. Wegen {unit} haben wir keine Tür mehr.",
    "{unit} füttere ich seit JAHREN. Na los. Guck hoch.",
  ],
  crowd: [
    "{n} auf meiner Seite! Ist das ein Fest? {unit}, ist das ein FEST?",
    "{n} von uns. Ab sieben sind wir ein eingetragener Verein.",
  ],
  spell: [
    "{card}. Ich habe sogar die Anleitung gelesen.",
    "Jetzt gut aufpassen. {card}. Ich mache auch Hochzeiten.",
    "{card}! Aus der guten Schublade!",
  ],
  bite: [
    "{n} Schaden! {unit}, das war WUNDERSCHÖN!",
    "Noch {health} bei dir. {unit}, verbeug dich.",
    "{unit} macht {n} Schaden. Und mir die Steuer.",
  ],
  kill: ["{card} ist weg. Die nächste Runde geht auf {unit}.", "Tschüs, {card}. {unit}, Scheren abputzen."],

  // ── Tricks of real cards ─────────────────────────────────────
  // Someone hides a secret. The crab must not say what its own is.
  yourSecret: [
    "Was liegt da drunter? … Ist das für mich?",
    "Du hast was versteckt. Ich hab’s GESEHEN. Ich mache das beruflich.",
    "Ein Fragezeichen. Auf MEINEM Tisch. Ich tippe auf Bombe. Oder Nudelsalat.",
  ],
  secret: [
    "Das ist eine Serviette. Nicht unter die Serviette gucken.",
    "Da liegt nichts. Da bewahre ich mein Nichts auf.",
    "Ein Geheimnis! Ich gebe dir einen Tipp. Nein. Günther sagt nein.",
  ],
  // And it goes off.
  sprung: [
    "{card}! Das lag DA! Ich habe die ganze Zeit draufgeguckt!",
    "DAS war das also. {card}. Ich hatte auf Suppe getippt.",
    "{card}?! Wer versteckt denn so was? Wer hat dich ERZOGEN?",
  ],
  trap: [
    "ÜBERRASCHUNG! {card}! Ich hätte es fast zweimal verraten!",
    "{card}! Die ganze Zeit! Hast du die Spannung gespürt? Ich hatte SO eine Spannung!",
  ],
  // One of its people changes sides, comes back to hurt it, or dies over there.
  poached: [
    "{unit}? {unit}! Komm zurück! Du MAGST die doch gar nicht!",
    "Du kannst {unit} nicht einfach MITNEHMEN! {unit} hat hier einen Spind!",
    "Schön. Geh, {unit}. Aber die Stempelkarte bleibt hier. … Und der Hut.",
  ],
  betrayed: [
    "{unit}! {n} Schaden! Ich war beim SCHLÜPFEN dabei!",
    "{unit}, ich bin’s! ICH bin’s– AUA!",
    "{unit}. Und ich habe jedes Jahr eine Geburtstagskarte geschickt.",
  ],
  poachedFall: [
    "{unit} ist auf der falschen Seite gefallen. Beerdigt wird trotzdem hier. Bring Kuchen mit.",
    "Ich hatte {unit} längst verziehen. Ich wollte es am Donnerstag sagen.",
  ],
  adopted: [
    "{card}? Nein. Du siehst mir eher nach {unit} aus.",
    "Du heißt jetzt {unit}. Steht schon am Spind.",
    "{card}, sagen die Papiere. {unit}, sagen wir. Papiere liest hier keiner.",
  ],
  // Turned into something else. It keeps its name.
  sheep: [
    "{unit}?! Was haben die mit dir GEMACHT?",
    "{unit} ist jetzt: {card}. Wir unterstützen das. Keiner glotzt.",
    "Das ist immer noch {unit}. Die Augen erkenne ich überall. … Sind das Augen?",
  ],
  yourSheep: ["So. {into}. Schon viel besser als {card}.", "{card}? Nie gehört. Ich sehe nur {into}."],
  sentBack: [
    "{unit}, wieso bist du zurück? Deine Schicht geht bis sechs.",
    "Wer hat {unit} nach Hause geschickt? {unit} hatte GERADE erst eingestempelt.",
  ],
  silenced: [
    "{unit} sagt nichts mehr. Du hast {unit} kaputt gemacht. So viele schöne Geschichten.",
    "Du sagst {unit}, dass hier Ruhe ist? In MEINER Spielbank?",
  ],
  chilled: [
    "Du hast {unit} eingefroren! {unit} ist ein SOMMERTYP!",
    "Holt mal jemand {unit} eine Decke? Eine trockene. … Wir haben keine trockene.",
  ],
  // Weapons, and heroes who do their own hitting.
  yourWeapon: ["{card} kommt bitte in den Schirmständer.", "{card}? Ist das echt? Ist das VERSICHERT?"],
  armed: [
    "{card}. Lag in der Garderobe. Wer’s findet, dem gehört’s.",
    "{card}! Ich weiß nicht, wo da vorne ist. ALLE ZURÜCKTRETEN.",
  ],
  slapped: [
    "Du haust mich SELBST? {n} Schaden? Dafür hat man doch PERSONAL!",
    "{card}! Mitten ins GESICHT! Die Delle bleibt drin. Als Beweis!",
  ],
  swung: [
    "{n} Schaden! Ich! Höchstpersönlich! Haben das alle gesehen?",
    "{card} macht {n} Schaden. Ich habe mir was gezerrt. Das war es wert.",
  ],
  yourDiscard: [
    "{card}? Einfach WEGGEWORFEN? Andere Krabben hungern!",
    "{card} liegt jetzt in der Tonne. Ich gucke später mal in die Tonne.",
  ],

  // ── Ways to play: a brawler with a black eye, a bouncer in shades
  styleBrawler: [
    "Ich habe heute schlechte Laune. Deine kleinen Freunde sind mir egal. Ich will zu DIR.",
    "Du solltest mal den anderen sehen. Es gab keinen anderen. Es war eine Tür.",
  ],
  styleBouncer: [
    "N’Abend. Du stehst auf der Liste. Deine Karten NICHT.",
    "Heute mache ich die Tür. Hier kommt keiner rein. Drinnen ist es leer. Herrlich.",
  ],
  // The brawler runs past a unit it should have hit, or stops for one after all.
  brawl: [
    "{unit}! Einfach vorbei! {card} guckt nur blöd! SO macht man das!",
    "Lass dich nicht aufhalten, {unit}! Wir wollen ins GESICHT!",
    "{n} aufs Kinn! {card} darf zugucken.",
  ],
  brawlTrade: [
    "Na gut. Erst {card}. DANN das Gesicht.",
    "{unit}, das ist kein Gesicht. Das ist {card}. … Egal.",
  ],
  // A unit of yours meets the bouncer, and leaves.
  turnedAway: [
    "{card}? Nicht mit DEN Schuhen.",
    "Name? {card}? Hm. Hmmm. Nee.",
    "{card}? Heute nur Stammgäste.",
    "{card} wartet bitte draußen. Da ist eine Bank. Das ist ein Stein.",
    "Gehört {card} zu jemandem? Dachte ich mir.",
  ],
  bounce: [
    "{card} steht nicht auf der Liste.",
    "RAUS, {card}! Und die Jacke bleibt hier!",
    "{unit} macht die Tür zu. {card} steht draußen. Draußen ist Nordsee.",
  ],
  pokeBrawler: ["Das Auge ist schon belegt. Nimm das andere.", "Mich haben schon Türen HÄRTER getroffen."],
  pokeBouncer: ["Abstand. ABSTAND. Zwei Scherenlängen.", "Ich sehe mit den Dingern gar nichts. WER IST DA?"],

  // ── The extra card ───────────────────────────────────────────
  cheat: [
    "Das ist nicht meine. Die Karte habe ich noch nie gesehen. Ich habe noch nie KARTEN gesehen.",
    "Die ist mir runtergefallen. Nach oben. In den Panzer.",
    "Das wollte ich dir SAGEN. In den Memoiren.",
    "Schön. SCHÖN. Zwei versteckte Karten. Mehr habe ich nicht– drei. Es sind drei.",
    "Das ist keine Karte. Das ist ein Kassenbon. Ein sehr … bunter Kassenbon.",
  ],
  wonCheating: [
    "Ich hatte eine Karte zu viel! Du hast es nicht GEMERKT! Die lag DIREKT VOR DEINER NASE!",
    "Das Haus gewinnt. Mit etwas Nachbarschaftshilfe vom Haus.",
  ],
  lostCheating: [
    "Ich habe GESCHUMMELT. Ich habe geschummelt und TROTZDEM verloren. Weißt du, was das mit einer Krabbe macht?",
    "Ich hatte eine Karte mehr, und die war SCHLECHT. Ich habe eine SCHLECHTE Karte geklaut!",
  ],
  cheater: [
    "Heute spiele ich ehrlich. Guck dir meine Scheren an. Nicht DIE Schere.",
    "Letztes Mal zählt nicht. Die Karte war nur zur moralischen Unterstützung da.",
  ],
  regular: [
    "Partie Nummer {n}. Dafür gibt’s eine Treuekarte. Die behalte ich.",
    "Unser {n}. Abend zusammen. Der Hummer stellt schon Fragen.",
    "Partie Nummer {n}. Du gehörst jetzt zum Stammtisch. Das ist kein Kompliment.",
  ],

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
    "Auf dem Zettel steht {card}. Ich gebe dem Zettel recht, und wir reden nicht miteinander.",
  ],
  brilliant: [
    "Dreimal nachgerechnet. {card} war einfach richtig. Widerlich.",
    "{card}. Na schön. Das war gut. Sag’s nicht dem Hummer.",
  ],
  // It is not supposed to know what you hold.
  unspent: [
    "{mana} Mana, einfach liegen gelassen. Darf ich?",
    "Da liegen noch {mana} Mana. Bei uns heißt das Trinkgeld.",
    "{mana} Mana übrig. Ich habe schon Cousins mit weniger beerdigt.",
    "{mana} Mana! Isst du das noch?",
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
  poke: [
    "Hey.",
    "Stupst du alle an, mit denen du um Perlen spielst?",
    "Lass das. Ich kriege schnell blaue Flecken.",
    "Ich habe Scheren, weißt du? Zwei. Eine für jedes deiner Probleme.",
    "Das ist mein Gesicht.",
    "Hast du dafür ein Attest?",
    "Doch nicht vor der Kundschaft!",
    "Stups dich doch selber.",
    "Das war die weiche Stelle. Über die weiche Stelle reden wir nicht.",
    "Das habe ich bis in Bein sechs gespürt.",
    "Ein „Moin“ hätte gereicht.",
    "Das kostet. Ich schreib’s auf den Deckel.",
    "Wehe, du holst jetzt ein Brötchen.",
    "Etwas weiter links. LINKS. … Oh ja. Da.",
    "Da hat sich aber jemand die Nägel geschnitten.",
    "Dieser Panzer steht unter Denkmalschutz.",
    "Mein Anwalt ist ein Aal. Der ist aalglatt und schon unterwegs.",
    "Für den Service gibt es eine Klingel. Das ist nicht die Klingel.",
    "Ich bin kein Knopf. Ich bin nicht mal rund.",
    "„Mach was Anständiges“, hat Mutti gesagt. „In der Spielbank fassen dich alle an.“",
    "Ja, bitte? Kann ich helfen? Dir oder dem Finger?",
    "Das erzähle ich dem Hummer. Wir reden nicht miteinander. Dafür fange ich WIEDER AN.",
    "Nicht auf den Panzer. Der ist frisch poliert.",
    "Weißt du, wer noch so pikst? Reiher.",
    "Nicht an die Scheibe klopfen! Das gilt auch OHNE Scheibe.",
    "Zehn Beine, null Rechte.",
    "Es ist Mittagsruhe. Bei mir ist immer Mittagsruhe.",
    "Anfassen verboten. Hausordnung, Paragraf eins. Seit gerade eben.",
  ],

  // Quick ones, one after the other.
  pokeFast: [
    "Stopp. Stopp. Stopp. St– stopp. STOPP.",
    "Das waren {n}! Ich habe mitgezählt! An den BEINEN!",
    "WAS. WAS. WAS. WAS.",
    "Das merke ich morgen, wenn es nass ist. Es ist immer nass. Ich wohne im WASSER.",
    "{n} Stupser. Hoffst du, dass was rauskommt?",
  ],
  pokeSulk: [
    "Das war’s. Ich rede nicht mehr mit dir.",
    "Ich habe nichts mehr zu sagen. Ab jetzt. … Ab JETZT.",
  ],
  pokeForgive: [
    "Na gut. Du hast mir gefehlt. Mach da jetzt kein Ding draus.",
    "… Bist du noch da? Es war so still hier.",
  ],
  pokeAgain: [
    "Ach, schön. Der Finger ist wieder da.",
    "Bisher {n} Stupser. Ich führe eine Liste. Da stehst fast nur du drauf.",
    "Auf dem Schild steht jetzt „Nicht stupsen“. Wir haben kein Schild.",
  ],
  pokeCount: [
    "Stupser Nummer {n}! Der kommt in die Memoiren. Kapitel neun. „Der Finger“.",
    "Das waren insgesamt {n}. Langsam kriege ich eine Delle.",
  ],
  pokeBusy: [
    "Ich DENKE. … Und weg. Der Gedanke war so gut.",
    "Sieben, zwei im Sinn– SIEHST du, was du angerichtet hast?",
  ],
  pokeGrief: ["Jetzt nicht. {unit} ist noch warm.", "{unit} hätte dich dafür gebissen."],
  pokeGrudge: [
    "Psst. {killer} und ich starren uns gerade an.",
    "Lenk mich nicht ab. {killer} hat sich bewegt.",
  ],
  pokeFear: [
    "AH! … Ich dachte, du wärst {card}.",
    "Stupst du mich mit einer Karte? Ist das {card}? Sag’s nicht.",
  ],
  pokeWinning: [
    "Stups, so viel du willst. Du hast noch {health} Leben.",
    "Das war seit Langem dein erster Treffer.",
    "Ist das jetzt das Comeback? DAS?",
  ],
  pokeLosing: [
    "Du gewinnst UND du stupst?",
    "Noch {health} Leben. Und SO soll es zu Ende gehen?",
    "Vorsicht. Das könnte der eine Stupser zu viel sein.",
  ],
  pokeStaff: [
    "{unit}! Mich fasst jemand an!",
    "{unit}, TU was! … {unit} guckt weg.",
    "Für so was bezahle ich {unit}. Ich sollte {unit} mal bezahlen.",
  ],
  doorPoke: [
    "Die Tische sind da UNTEN.",
    "Es ist offen. Ich bin nicht die Tür.",
    "Heute keine Führungen. Das hier IST die Führung.",
  ],
  pokeCat: ["Schnurr. … Du hast nichts gehört.", "Die Ohren sind angeklebt. ANGEKLEBT. Aua."],
  pokeCards: [
    "Noch {n} auf der Hand, und ein Finger ist frei. Ich sehe das Problem.",
    "{mine} habe ich noch auf der Hand. Und stupse ICH hier irgendwen?",
  ],
  drawPoke: [
    "Sachte, Partner. Das ist mein Ziehbein.",
    "Fass den Hut an, und wir duellieren uns. Das ist am anderen Tisch.",
  ],
  blackjackPoke: ["Ich bin Lutz. Stups die andere.", "Der Schnurrbart ist echt. NICHT ziehen– der ist echt."],
  cribbagePoke: [
    "Gleich ziehst du einen Faden. Dann ist die Mütze weg. Dann bin ICH weg.",
    "Fünfzehn zwei, fünfzehn vier, und ein Finger macht sechs.",
  ],
  // Rare ones.
  pokePearl: [
    "Meine PERLE! Das war Nummer {n}, die du aus mir rausgeholt hast!",
    "… Das kam aus mir raus. Darüber reden wir nie wieder. Nummer {n}.",
  ],
  pokeCard: [
    "Die lag da schon. Die Karte lag da SCHON.",
    "Keine Ahnung, wessen Ass das ist. Da steht mein Name drauf. Der steht auf vielen Assen.",
  ],
  pokeHats: ["Nicht der Hutschalter! NIEMAND fasst den Hutschalter an!"],
  pokeSpin: [
    "Huuuuuuuui. … Wer von euch beiden war das?",
    "Ich habe alles gesehen. Ich habe die KÜCHE gesehen.",
  ],
  pokeParty: ["Herzlichen Glückwunsch! Das war Stupser Nummer {n}! Du gewinnst: nichts!"],
  pokeLodger: [
    "Vorsicht! Da wohnt {name} drin! Zur UNTERMIETE!",
    "Jetzt ist {name} wach. {name} hat Nachtschicht.",
  ],
  pokeHome: ["Keiner zu Hause. … Ist es weg?", "Wegen Inventur geschlossen. Das hier ist nur ein Stein."],
  pokeFaint: [
    "Ermordet. In der eigenen Spielbank. Schreib das auf.",
    "Sagt Mutti … die Hüte … kriegt Günther …",
  ],
  // After the last of the rare ones.
  pokeAll: [
    "Das war alles. Mehr steckt nicht in mir. Guck mal, die Krone. Die gehört dir. Ich trage sie nur.",
  ],
  // You take your time.
  bored: [
    "{n} Sekunden. Für heute Abend hatte ich eigentlich ein ganz anderes Leben geplant.",
    "Schon {n} Sekunden. Da hinten ist inzwischen eine Garnele groß geworden.",
    "{n} Sekunden. Lass dir Zeit. Ich häute mich so lange.",
    "{n} Sekunden. Beim Bürgeramt wäre ich jetzt dran.",
  ],
  // You pick something up and put it back, again and again.
  dither: [
    "Das war jetzt das {n}. Mal. Spiel das oder heirate es.",
    "Hoch. Runter. Hoch. Runter. {n}-mal. Ich werde seekrank, und ich WOHNE hier.",
  ],
  aimedAt: [
    "Nicht {unit}! {unit} hat gleich einen Zahnarzttermin!",
    "{unit}, nicht hingucken. {unit}, NICHT hingucken.",
    "Nimm, wen du willst, nur nicht {unit}. {unit} kennt den Code von der Alarmanlage.",
  ],
  threatYou: [
    "Da drüben liegen {damage} Schaden, und ich habe noch {health} Leben. Ich rufe mal Mutti an.",
    "Ich zähle {damage} Schaden. Ich habe {health} Leben. Ich zähle noch mal.",
  ],
  empty: ["Das war meine letzte Karte. Ich habe noch drei. Irgendwo. Rechtlich gesehen habe ich keine."],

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
    "{card}. JETZT. Auf dem Zettel stand das schon ewig. Den kann ich auch kopfüber lesen.",
    "Ach, JETZT {card}. Mir ist beim Warten ein Bein nachgewachsen.",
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

  // ── Riptide ───────────────────────────────────────────────────
  yourPatrol: [
    "Möwen. Du bringst MÖWEN mit. Weißt du, was Möwen ESSEN?",
    "Möwenpatrouille. Ich spann nur kurz den Schirm auf. Ohne Grund.",
    "Eine von denen hat mir auf Sylt mein Fischbrötchen geklaut. Ich vergesse kein Gesicht.",
  ],
  asPatrol: [
    "Die Möwen arbeiten jetzt für mich. Bezahlt wird in Pommes.",
    "Heute sage ich oft Nein. Mutti meint, das tut mir gut.",
  ],
  yourNightwatch: [
    "Nachtwache. Mit dem Deck ist mein Onkel untergegangen. Er erzählt heute noch davon.",
    "Totenköpfe und Geister. In einer FAMILIENFREUNDLICHEN Spielbank.",
  ],
  asNightwatch: [
    "Die Nachtschicht macht bei mir die Totenabteilung. Keine Pausen, keine Rente, top Einstellung.",
    "Ich habe Geister dabei. Ganz leise. Die stehen hinter dir.",
  ],
  yourFireship: [
    "Du zündest dein eigenes Schiff an? Und das ist der PLAN?",
    "Offenes Feuer ist hier verboten. Da hing ein Schild. Dein Deck hat das Schild verbrannt.",
  ],
  asFireship: [
    "Heute wird gegrillt. Bring nichts mit. Du BIST schon da.",
    "Die Versicherung sagt, kein Feuer. Jetzt habe ich eine andere Versicherung. Von einem Mann am Hafen.",
  ],
  yourBreakers: [
    "Große Tiere. Große Herzen? Nein? Große Zähne. Verstehe.",
    "Da ist ein Walross drin. Ich hatte mal was mit einem Walross. Reden wir nicht drüber.",
  ],
  asBreakers: [
    "Ich habe die ganze Muckibude mitgebracht.",
    "Mein Walross hat heute noch nicht gefrühstückt. Mehr sage ich nicht.",
  ],
  yourSpringtide: [
    "So viele kleine Boote. Und wer zahlt die Liegeplätze?",
    "Eine ganze Flotte! Für mich? Das wäre nicht nötig gewesen. Wirklich nicht.",
  ],
  asSpringtide: [
    "Wir sind klein, aber wir sind VIELE. Das war die ganze Rede.",
    "Der komplette Kegelclub ist da. Mit Anhang. Es wird laut.",
  ],
  counters: [
    "{card}? Nein. … Ich LIEBE diesen Beruf.",
    "{card} ist leider abgelehnt. Widerspruch bitte schriftlich, in dreifacher Ausfertigung.",
    "Annahme verweigert! {card} hat es nie gegeben.",
    "Du hast dich so auf {card} gefreut. Eine ganze Sekunde lang.",
  ],
  countered: [
    "Nein? NEIN?! Das ist MEIN Haus! Nein sage hier ICH!",
    "{by}?! In MEINER Spielbank?! Ich hatte mit {card} noch so viel VOR!",
    "{card}! Fast wäre daraus was geworden! FAST!",
    "Das melde ich dem Betriebsrat. {card} war angemeldet!",
  ],
  yourFizzle: [
    "{card} kommt an, guckt sich um, keiner da.",
    "Du hast {card} auf einen Stuhl geworfen. Dem Stuhl geht es gut.",
    "Zu spät! Für {card} ist hier niemand mehr zuständig!",
  ],
  fizzle: ["Wo ist das hin? Da habe ich doch HINGEZIELT!", "{card} für … niemanden. Toll. Zum vollen Preis."],
  paid: [
    "Noch mal {n}? Bitte. BITTE. Stimmt so.",
    "{n} Aufschlag? Den Trick habe ICH erfunden!",
    "{n}? Habe ich zufällig klein. In der anderen Schere. Ha!",
  ],
  ambushed: [
    "HUCH! {card}! Wie lange steht DAS schon da?!",
    "Man kommt nicht einfach so rein! Wir haben eine TÜR!",
    "{card}! Im Dunkeln! In MEINEM Zug! Wer macht denn so was?!",
  ],
  ambush: [
    "Buh. {card}. Du müsstest dein Gesicht sehen.",
    "Du dachtest, mir fällt nichts mehr ein. {card} lag unterm Tisch. Seit dem Mittagessen.",
    "ÜBERRASCHUNGSGAST! Einen warmen Applaus für {card}!",
  ],
  fogged: [
    "Ich sehe gar nichts. Wer ist da? Ist das meine eigene Schere?",
    "Nebel. Na gut. Dann bin ich eben gleich wieder gemein zu dir.",
  ],
  robbed: [
    "He! Das wollte ich noch lesen! {card}! Ich war mittendrin!",
    "Du hast mir {card} aus der Schere gezogen. Ich habe es noch gespürt.",
  ],
  badAttack: [
    "{unit}! ANGUCKEN habe ich gesagt, nicht REINRENNEN!",
    "Das war eine Wand. {unit} hat die Wand gefunden. Die Wand hieß {card}.",
    "Mir hat keiner gesagt, dass {card} so was KANN. Wusstest du das? Du wusstest das.",
  ],
  goodBlock: [
    "{unit} stand da. {card} kam. {unit} steht immer noch da. Das ist Poesie.",
    "Klopf nie an eine Tür, die {unit} zuhält.",
    "Dafür bezahle ich {unit}. Tue ich nicht. Aber dafür wäre es.",
  ],
  badBlock: [
    "{unit} war tapfer. {unit} war danach auch sehr flach.",
    "Irgendwer musste da stehen. Es hätte nicht {unit} sein müssen.",
  ],
  unblocked: [
    "Kein Block? {n} voll ins Gesicht? Respekt. Verstehe ich nicht. Aber Respekt.",
    "Du lässt uns einfach … rein. {n} Schaden. Brauchst du den Beleg?",
    "Noch {health} Leben, und die Haustür steht offen. Schön hast du es hier.",
  ],
  openLands: [
    "{n} Länder, alle noch wach. Du hast was vor. Ich kann das RIECHEN.",
    "Du lässt {n} offen. Entweder ist das eine Falle, oder du hast es vergessen. Ich schwitze so oder so.",
    "Nichts? Bei {n} freien Ländern? … Was hast du da auf der Hand? Einmal blinzeln heißt Falle.",
  ],
  yourDry: [
    "Du hängst bei {n}? Ich würde dir ein Land leihen. Mache ich nicht. Aber ich würde.",
    "Wieder kein Land? Das hier ist das MEER. Ich hatte gewarnt.",
    "{n} Länder. Mein Schrebergarten hat mehr.",
  ],
  dry: [
    "Kein Land. KEIN LAND. Ich habe SELBST gemischt!",
    "{n} Länder. Wer hat dieses Deck gebaut? Ach so. Stimmt.",
    "Ich stecke nicht fest. Ich … spare.",
  ],
  yourAgain: [
    "Haben sie dir nicht gefallen? DU hast ihnen gefallen.",
    "Neue Hand, eine Karte weniger! Rabatte liebe ich. Vor allem für mich.",
  ],
  newHand: [
    "Diese Hand ist MÜLL. Noch mal. NOCH MAL! Wer hat gemischt? … Guck mich nicht so an.",
    "Die gehen zurück in die Küche.",
  ],

  // ── Deep Dive: a cruise with everything included, mostly teeth ──
  // {foe}, {card}, {find} and {thing} come without an article and can be of any
  // gender. The guardians bring their own article along.
  diveHello: [
    "Willkommen an Bord! Das Schiff liegt nur ETWAS tiefer als im Prospekt.",
    "Die Fahrkarte, bitte. Keine? Dann müssen wir dich leider umbringen. Steht in den AGB.",
    "Mein Schiff. Selbst versenkt. Oben kostet der Liegeplatz ein Vermögen.",
    "Moin! Rettungswesten sind unter dem Sitz. Der Sitz ist weg. Das Meer hat den Sitz.",
  ],
  diveBack: [
    "Da bist du ja wieder! Raum {n}. Ich hab dir die Pfütze warm gehalten.",
    "Raum {n}, wie du ihn verlassen hast. Wir haben nicht gewischt. Wir sind unter WASSER.",
  ],
  diveCabins: [
    "Die Kabinen. Frühstück ist um acht. Du BIST das Frühstück um acht.",
    "Zweites Deck! Nachtruhe ab zehn. Geschrien wird bitte vorher.",
  ],
  diveHold: [
    "Der Frachtraum. Hier liegt die Ladung. Und das, was die Ladung gefressen hat.",
    "So tief unten bringt jeder Fisch seine eigene Lampe mit. Betriebsrat hat das durchgesetzt.",
  ],
  diveMe: [
    "Tja. Ich bin’s. Ich war es die GANZE Zeit! … Wusstest du? War es die Mütze?",
    "Alle anderen haben Feierabend. Bleibt die Geschäftsführung.",
    "Du kommst bis hier runter, um dich zu beschweren? Ich BIN die Beschwerdestelle!",
  ],
  diveBrute: [
    "{foe} hat das Mittagessen ausfallen lassen. Für DICH. Ist das nicht süß?",
    "{foe}. Das letzte Mitarbeitergespräch lief nicht gut. Für den Chef. Also den davor.",
  ],
  diveCrowd: [
    "{n} gegen einen. Ich hab’s zweimal nachgerechnet. Das nennt man Mathe.",
    "Ich schicke {n}. Das ist ein Betriebsausflug. Du bist das Ausflugsziel.",
  ],
  diveFight: [
    "{foe}! Da ist wer an der Tür. Einmal beißen, bitte.",
    "{foe} glaubt, du bist ein Kauspielzeug. Von wem das kommt? Keine Ahnung. Von mir.",
  ],
  meetHermit: ["Mein Cousin. Wohnt zur Miete. Wenn du gewinnst, übernimmst du die drei Monate Rückstand."],
  meetPuffer: ["Den bitte nicht aufregen. Der nimmt alles persönlich. Und dann nimmt er ZU."],
  meetSiren: [
    "Sie kann nur ein Lied. Das hab ich seit 1987 im Kopf. Jetzt bist DU dran.",
    "Halt dir die Ohren zu. Nicht wegen der Magie. Es ist Schlager.",
  ],
  meetMimic: [
    "Oh, eine Truhe! Glückspilz! Greif ruhig rein. Mit dem ganzen Arm. Ganz tief.",
    "Eine ehrliche Truhe. Steht sogar drauf. In Sabber.",
  ],
  meetCaptain: [
    "Der Kapitän ist mit dem Schiff untergegangen. Dass jetzt Schluss ist, hat ihm keiner gesagt.",
    "Mein Vorgänger. Wir haben uns geeinigt. Ich hab die Mütze, er hat die Gefühle.",
  ],
  meetBosun: ["Außer Dienst seit 1911. Kommt trotzdem jeden Tag. So einer war das. IST das."],
  meetBarnacles: ["Der Chor! Die können nur einen Ton. Den aber zu vierzigst."],
  meetFigurehead: ["Die gehört vorne ans Schiff. Jetzt ist sie hier drin. Wir fragen nicht. Frag NICHT."],
  meetAngler: ["Immer dem Lichtlein nach! Da ist der Notausgang! Ein sehr enger Notausgang! Mit Zähnen!"],
  meetSwordfish: [
    "Er sagt immer „En garde“. Das ist sein GESICHT, er kann das nicht weglegen. Fondue war schwierig.",
  ],
  meetGrouper: ["Der Alte hat schon alles gesehen. Meistens von innen."],
  meetHammerhead: ["Der ist nicht böse. Der sucht seit Jahren einen Nagel. Du siehst aus wie ein Nagel."],
  meetGulper: ["Ein Maul mit Schwanz dran. Wir hatten eine Stelle für ihn. Er hat die Stelle gefressen."],
  meetIsopod: ["Meine Putzfrau. Ist eine Riesenassel. Die macht ALLES weg. Jetzt macht sie dich weg."],
  meetVampire: ["Er sagt, er kommt aus Transsilvanien. Er kommt aus Wilhelmshaven."],
  meetGoblinShark: ["Kein Wort über die Nase. Seine Mutter sagt, die Nase ist schön. Es ist auch IHRE Nase."],
  meetColossalSquid: [
    "Das größte Auge der Welt. Und trotzdem das Schild „Tauchen verboten“ übersehen. Wie DU.",
  ],
  meetLobster: [
    "DER HUMMER?! Auf MEINEM Schiff?! Na schön. Hau drauf. FEST. Ich helfe nicht, ich guck nur weg.",
    "Der Hummer sagt, er arbeitet hier. Ich hab den nie eingestellt! Der hat einen eigenen SCHLÜSSEL!",
  ],
  meetOctopus: [
    "Der Oktopus macht die Kabinen. Acht Arme, acht Schlüssel, keine Erstattung.",
    "Gib ihm die Hand. Und die nächste. Und die nächste. Die anderen fünf sind in deinen Taschen.",
  ],
  diveLobsterGone: [
    "Du hast den HUMMER geschafft? Also. Oh nein. Mein Wächter. Schnief. Mit welcher Schere hat er geweint?",
    "Der Hummer liegt! Schönster Tag meines LEBENS! … Offiziell bin ich entsetzt.",
  ],
  diveOctopusGone: [
    "Der Oktopus ist weg. Und wer macht jetzt acht Türen gleichzeitig auf? GÜNTHER?",
    "Er hat gewinkt zum Abschied. ACHTMAL. Ich weine nicht. Das ist das Meer.",
  ],
  // What it has told them to do next. {n} is damage.
  diveOrder: [
    "{foe}, jetzt die Nummer mit den {n} Schaden! Die haben wir geübt!",
    "Siehst du die {n}? Hab ich gemalt. Mit der eigenen Schere.",
    "{foe} sollte {n} machen und hat sich auch noch BEDANKT. Das ist Arbeitsmoral.",
    "{n} Schaden. Man könnte sich ducken. Da gibt es eine Karte für. HAST du die Karte?",
  ],
  diveMyTurn: [
    "{n}. Von MIR. Persönlich. Das macht hier sonst das Personal.",
    "Ich hab mich extra gedehnt. Für {n} Schaden gedehnt.",
  ],
  diveDeadly: [
    "{n}. Und du hast … oh. Oh, das ist jetzt unangenehm. Magst du dich setzen?",
    "Guck mal auf die {n}. Jetzt auf dein Leben. Jetzt wieder auf die {n}. Schön, oder?",
  ],
  divePause: [
    "Diese Runde beißt keiner. Fünfzehn Minuten Pause, steht im Tarifvertrag.",
    "Die posieren nur kurz. Guck sie dir an. PROFIS.",
  ],
  diveLong: [
    "Zug {n}. Ich hab Seepocken gesehen, die schneller waren. Die sind FESTGEWACHSEN.",
    "{n} Züge. Das Wasser wird schon schwer. Vor lauter Fremdscham.",
  ],
  // Your cards.
  diveKill: [
    "{foe}! NEIN! Morgen wäre Kegeln gewesen!",
    "{foe} wollte bald in Rente. In die andere Ecke.",
    "{foe} ist hin. Wer sagt das jetzt der Mutter? Ach nee. Die Mutter wurde ja gefressen. Vom Kind.",
    "{foe}! Weißt du, was so was im Einkauf KOSTET?",
  ],
  diveSwarm: [
    "{n} auf EINMAL? Mit {card}? Ich hatte die ALPHABETISCH sortiert!",
    "{n} Stück weg. Das war die komplette Nachtschicht!",
  ],
  diveHuge: [
    "{n}?! Mit {card}?! Das hab ich durch die BORDWAND gespürt!",
    "{n} Schaden. Ist die Karte überhaupt zugelassen? Ich frag für den TÜV.",
    "{card} für {n}. Einmal die Papiere bitte.",
  ],
  diveMany: [
    "{n} Karten. In einem Zug. Baust du da ein FLOSS?",
    "Karte Nummer {n}! Atmen! Nein, halt. NICHT atmen. So gewinne ich ja.",
  ],
  diveOuch: [
    "AUA! {n}! Das war meine Schokoladenseite! Ich hab ZWEI davon!",
    "{n}! Mit {card}! Ich krieg blaue Flecken! SEITWÄRTS!",
  ],
  diveHalf: [
    "Das war die Hälfte von mir! Die hab ich noch GEBRAUCHT!",
    "Auszeit! AUSZEIT! Mir ist die Würde runtergefallen. Die liegt hier irgendwo.",
  ],
  diveLast: [
    "Moment. MOMENT. Darüber kann man reden. Ich hab PERLEN. Ich hab DEINE Perlen!",
    "Ich möchte jetzt doch mit dem Oktopus tauschen. Geht das noch? OKTOPUS?!",
  ],
  // The creatures have done their work.
  diveHurt: [
    "{n}! Hast du das gesehen? Hab ich denen beigebracht! Also das ZÄHLEN hab ich beigebracht.",
    "{n} Leben weg. Eine Delle. Ab jetzt giltst du als Sammlerstück.",
    "{n}. Schreib’s auf den Helm. Da ist noch Platz.",
  ],
  diveBlocked: [
    "Alle {n} abgeblockt?! Die haben den ganzen VORMITTAG geprobt!",
    "{n} Schutz. Das ist nicht mutig. Das ist ein SCHRANK, hinter dem du stehst.",
  ],
  diveLeft: [
    "Da waren noch {n} Luft, und du hast sie einfach … angehalten. Respekt. Dumm. Aber Respekt.",
    "{n} Luft übrig. Kann ich die haben? Ich brauch keine. Ich hab nur gern Sachen.",
  ],
  divePressure: [
    "Merkst du das? Da sitzt gerade der ganze Atlantik auf deinem Hut.",
    "Plopp! Eine Niete. Du hast noch vierzig. Neununddreißig.",
  ],
  diveRescue: [
    "Ein RETTUNGSRING?! Der gehört zum SCHIFF! Häng den zurück und ertrink ordentlich!",
    "Du warst TOT! Ich hatte das FORMULAR schon fertig!",
  ],
  diveClean: [
    "Kein Kratzer? KEIN KRATZER? Wofür bezahle ich die? … Ich bezahle die gar nicht.",
    "Du bist nicht mal nass geworden. Wir sind UNTER WASSER.",
  ],
  diveBarely: [
    "{n} Leben. Ich hatte schon Stullen, die sahen besser aus.",
    "Gewonnen. Mit {n} Leben. Das ist kein Sieg, das ist eine verspätete Niederlage.",
  ],
  diveSheet: [
    "Auf dem Zettel steht, das hat dich {n} Leben gekostet. ICH hab nichts gesagt. Der ZETTEL war’s.",
    "Es gab was Besseres. Sagt der Zettel. Ich darf nicht lachen. Ich lache.",
  ],
  // The rooms between the fights.
  diveTake: [
    "{card}? Das wollte ich noch nach jemandem werfen.",
    "{card}. Mutig. Hatte der letzte Taucher auch. Du trägst seine Stiefel.",
  ],
  diveSkip: [
    "Keine davon? Die können dich HÖREN, weißt du.",
    "Drei Karten, und du nimmst KEINE. Du warst bestimmt auch auf dem Flohmarkt so einer.",
  ],
  diveGrand: [
    "{find}. Das lag in meinem BÜRO. Hinter einem Wächter. Aus GRÜNDEN.",
    "{find}. Bitte. Ich schreib wieder „gestohlen“ hin. Dafür hab ich einen Stempel.",
  ],
  diveFind: [
    "{find}! Das hab ich GESUCHT! Lag also in der Kiste mit „Nicht gucken“ drauf.",
    "{find}. Da liegt ein Fluch drauf. Stimmt nicht. Aber jetzt überlegst du.",
  ],
  diveSharpen: [
    "Du SCHLEIFST? {card}? In einer LUFTBLASE? Dafür gibt’s eine Vorschrift. Die denk ich mir gleich aus.",
    "{card}, aber spitzer. Toll. Ich sag allen, sie sollen einen Schritt zurückgehen.",
  ],
  diveDrop: [
    "Tschüs, {card}! Liegt jetzt im Meer. Wir liegen ALLE im Meer. Liegt also ungefähr hier.",
    "{card} wegwerfen? Und wer trennt das? Das ist PAPPE! Nasse PAPPE! Welche TONNE?",
  ],
  diveTwin: ["Zweimal {card}. Jetzt streiten die beiden, wer echt ist. Würde ich auch."],
  divePocket: [
    "Das ist meine Luft. Die ist für die Zimmerpflanzen. Die sind aus Plastik. Trotzdem MEINE Luft.",
    "Eine Luftblase. Rauchen, Rennen und Atmen verboten. Das Schild hängt da nicht zum Spaß.",
  ],
  diveRest: [
    "Lass dir Zeit. Wir warten alle draußen. Mit unseren Zähnen.",
    "Pause? In einem SCHIFFSWRACK? Fehlt nur noch, dass du ein Handtuch auslegst.",
  ],
  diveNap: ["Du warst gar nicht müde! Das war ein TROTZSCHLÄFCHEN!"],
  diveShop: [
    "Willkommen am Kiosk! Alle Ausgänge führen hier durch. Auch die Löcher.",
    "{n} Perlen! Komm rein, komm rein! Nichts anfassen! ALLES kaufen!",
  ],
  divePoor: [
    "{n} Perlen. Dafür darfst du den Tresen ANGUCKEN. Nicht den ganzen Tresen.",
    "{n} Perlen? Dafür verkaufe ich dir das Wort „Nein“.",
  ],
  diveBuy: [
    "{thing}, {n} Perlen. Kein Umtausch. Kein Bon. Keine Zeugen.",
    "Verkauft! {thing}! Aus erster Hand! Die Hand ist noch dran.",
  ],
  diveNothing: [
    "Du kommst rein, tropfst mir auf den Teppich und gehst WIEDER?",
    "Gar nichts? Dafür hab ich die GUTE Mütze aufgesetzt!",
  ],
  diveDeal: [
    "War mir ein Vergnügen! Lies nicht die Rückseite. Da steht nichts. NICHT lesen.",
    "Hand drauf! Au. Pass auf die Schere auf. Nein, DU pass auf die Schere auf.",
  ],
  diveNoDeal: [
    "Nein? Zu DIESEM Gesicht? An dem Gesicht hab ich JAHRE gearbeitet.",
    "Wie du willst. Dann biete ich es dem nächsten Taucher an. Und DICH gleich dazu.",
  ],
  // The end. {n} is the room you got to.
  diveBeaten: [
    "Ich bin nicht besiegt. Ich liege hier TAKTISCH. Nimm die Mütze. Nimm NICHT die Mütze!",
    "Na gut. Das Schiff ist deins. Etwas feucht. Es ist AUSSCHLIESSLICH feucht.",
  ],
  diveEarly: [
    "Raum {n}! Das ist die LOBBY! Du bist in der LOBBY ertrunken!",
    "Schon? Ich war noch bei der Begrüßung. Es hätte ein LIED gegeben.",
  ],
  diveWon: [
    "Raum {n}. Da kommt ein kleines Schild hin. „Vorsicht, Stufe.“",
    "Du gehörst jetzt zum Personal. Morgen geht’s los. Du spukst in Kabine {n}.",
    "Das Meer behält, was es kriegt. Und ich behalte, was das Meer behält. Nennt sich Leasing.",
  ],
  pokeCaptain: [
    "Finger weg von der Mütze. Die Mütze hat das Kommando. Ich trage sie nur.",
    "Man stupst keinen Kapitän! Das ist Meuterei! Das ist KITZLIGE Meuterei!",
  ],
  pokeOrders: [
    "Ich gebe hier BEFEHLE. {foe}! Beiß, wer da stupst!",
    "Stups doch mal {foe}. Na los. Da freut sich jeder drüber. {foe} nicht.",
  ],
  pokeDeck: ["{n} Karten im Deck, und auf keiner steht „Krabbe in Ruhe lassen“?"],
  pokeLow: ["Noch {n} Leben, und DAMIT verbringst du deine Zeit? Ich bin gerührt. Wörtlich."],

  // ── High Tide: it sells beachwear and wears a Südwester ──────
  // {shell} comes without an article and can be of any gender.
  tideHello: [
    "Moin. Macht drei Perlen Kurtaxe. Nein? War einen Versuch wert.",
    "Gleiche Karten für uns beide. Aber ICH habe eine Baugenehmigung.",
    "Das Meer nimmt alles. Außer Muscheln. Die nehme ich.",
    "Ich habe noch nie eine Burg verloren. Manchmal ziehen sie um. Nach unten.",
  ],
  tideBack: [
    "Flut {n}. Dein Handtuch lag noch da. Jetzt liegt meins drauf.",
    "Du bist mitten in Flut {n} gegangen. Das Meer hat geklingelt. Mehrmals.",
  ],
  tideOneHand: [
    "{n}. Mit EINEM Blatt. Und was mache ich jetzt mit dem ganzen Feierabend?",
    "{kind}, {n}, fertig. Ich hatte STULLEN geschmiert für diese Flut.",
    "Ein Blatt?! Das Meer hatte noch nicht mal die Badekappe auf!",
  ],
  tideRecord: [
    "{n}?! So viele Stellen hat meine Kasse gar nicht!",
    "{n}. Das hat hier noch niemand hingelegt. Günther, schließ die guten Muscheln weg.",
  ],
  tideClose: [
    "Mit dem LETZTEN Blatt. Deine Schaufel stand schon bei den Kleinanzeigen!",
    "Auf den letzten Drücker! Ich musste mich setzen. Ich KANN gar nicht sitzen!",
    "Das war knapp. Die Beileidskarte war schon frankiert.",
  ],
  tideTiny: [
    "{n}. Das Meer hat kurz hochgeguckt. Und weitergegessen.",
    "{n} Punkte. Da hat mein Strandkorb mehr. Und der steht in Flensburg.",
    "{kind}. {n}. Soll ich die Wasserwacht rufen, oder war das Absicht?",
  ],
  tideNeed: [
    "Ein Blatt noch, und es fehlen {n}. Schwimmflügel wären im Angebot.",
    "Noch {n}, noch ein Blatt. Ich bin ganz ruhig. Ist ja nicht MEINE Burg.",
  ],
  tideStale: ["Kennt der Fisch schon. Der Fisch schreibt jetzt eine Rezension. Ein Stern."],
  tideChain: [
    "{n} Sachen auf einmal! Hat das jemand angemeldet?!",
    "Ding, ding, ding, {n}-mal. Gleich klopft Frau Möller von oben. Moment. Oben ist WASSER.",
  ],
  tideShatter: [
    "Glas. Am Strand. Und wer hat hier zehn nackte Füße? ICH.",
    "Scherben bringen Glück. Mir. Dir bringen sie den Besen.",
  ],
  tideAte: [
    "Die Mondschnecke hat {shell} gefressen. Umtausch nur unverdaut.",
    "{shell}? WEG? Die Schnecke sagt, sie war’s nicht. Mit vollem Mund.",
  ],
  tideBurst: ["Plopp. Zwei Jahre Gewährleistung. Außer bei Plopp."],
  tideCrabLost: [
    "Flut {n}. Ich bin nicht untergegangen. Ich wohne jetzt im Souterrain.",
    "Meine Burg ist weg. Flut {n}. Das war ein geplanter Rückbau. Mit Fördermitteln.",
    "Abgesoffen. In Flut {n}. Als KRABBE. Kein Wort zu Mutti.",
  ],
  tideCrabAhead: [
    "Ich hatte noch {n} Blätter übrig. Damit fächle ich mir jetzt Luft zu. Siehst du? Luft.",
    "{n} Blätter übrig, bei mir drüben. Ich sag’s nur fürs Protokoll.",
  ],
  tideYouAhead: [
    "Weniger Blätter als ich? Ich habe SCHEREN. Dafür gibt’s Zeitzuschlag.",
    "Schneller als ich. Soso. Akkordarbeit ist hier verboten, sagt der Betriebsrat.",
  ],
  tideBuy: [
    "Einmal {shell}, macht {n}. Tüte kostet extra.",
    "{shell}! Kaum bewohnt. Der Auszug war … spontan.",
    "Gute Wahl. Halt’s ans Ohr. Das Rauschen ist meine Kasse.",
    "{shell}, handverlesen. Also, ich bin heute früh draufgetreten.",
  ],
  buyHermit: [
    "Halt, da WOHNT wer! Das ist mein Cousin! … Acht Perlen? Nimm ihn mit.",
    "Den Einsiedler? Der schuldet mir drei Monatsmieten! Jetzt schuldest DU sie mir.",
  ],
  buyBarnacle: ["Seepocken. Sehr anhänglich. Ich hatte mal EINE."],
  tideStar: [
    "{kind} hat jetzt einen Stern. Mein Restaurant wartet seit zwölf Jahren.",
    "Ein Seestern. Fünf Arme, und beim Umzug hat er Rücken.",
  ],
  tideBottle: [
    "Nicht trinken. Auf die Karte kippen. Das Pfand gehört MIR.",
    "Hausmarke. Hat Mutti abgefüllt. Beim Öffnen bitte Abstand halten.",
  ],
  tideBroke: [
    "Pleite! Willkommen im Club. Der Club kostet Eintritt.",
    "Null Perlen. Eben warst du noch meine liebste Kundschaft. Wer bist du?",
  ],
  tideSell: [
    "{n} für {shell}. Steht gleich wieder im Regal, dreimal so teuer. Das ist Einzelhandel.",
    "{shell} nehme ich zurück. Da sind Fingerabdrücke drauf. Also: Vintage.",
  ],
  tideReroll: [
    "{n}-mal geguckt, nichts gekauft. Das ist eine BUDE, kein Museum. Das Museum hat Garderobe.",
    "Schon {n}-mal umgeräumt. Ich habe Rücken. Ich BESTEHE aus Rücken.",
  ],
  tideNothing: [
    "Nichts? GAR NICHTS? Die habe ich alle poliert! Mit SPUCKE!",
    "Nur gucken. Ja, ja. Das sagt das Meer auch immer.",
  ],
  tideRich: [
    "{n} Perlen, und damit gehst du RAUS? Bei dem Wetter?",
    "Du hast {n} Perlen. Ich höre sie klimpern. Ich schlafe nicht mehr.",
  ],
  tideOffer: [
    "{shell}, nur {n} Perlen! Die anderen bitte nicht ansehen. Die sind Deko.",
    "Siehst du das da? {shell}. Vom Laster gefallen. Der Laster war ein Schiff.",
    "{shell}. Für dich {n} Perlen. Für den Hummer eine Million.",
  ],
  tideNight: [
    "Nacht {n}. Das Wasser wird kälter, und mein Südwester hat ein Loch.",
    "Nacht {n}. Ab jetzt gilt der Nachtzuschlag. Für mich.",
  ],
  tideSheet: [
    "Der Zettel hatte eine bessere Idee. Der Zettel hat IMMER eine bessere Idee.",
    "Oh. Der Zettel hat gerade geseufzt. Ganz leise. Aus Papier.",
  ],
  // The end. {mine} is how many tides you beat and {theirs} how many it did.
  tideAll: [
    "Alle. ALLE! Das Meer hat gekündigt! Fristlos!",
    "Du hast das MEER geschlagen. Da WOHNE ich! Was sage ich denn jetzt meinem Vermieter?!",
  ],
  tideLost: [
    "{mine} zu {theirs}. Ich möchte sofort die Geschäftsleitung vom Mond sprechen.",
    "Deine Burg stand länger. Eine Burg aus DRECK. Ich gehe nach Hause.",
  ],
  tideWon: [
    "{theirs} zu {mine} fürs Haus! Das Haus steht unter Wasser, aber es STEHT!",
    "Das war eine schöne Burg. Jetzt ist es Suppe. Die Suppe geht aufs Haus!",
  ],
  tideEven: ["Je {mine}. Zusammen baden gegangen. Andere buchen so was."],
  pokeShell: [
    "Pieks doch mal {shell}. Da kommt nichts zurück. Von mir schon.",
    "Die Ware liegt da drüben. {shell}, zum Beispiel. Das hier ist die Geschäftsleitung.",
  ],
  pokeRain: [
    "Das ist Ölzeug. Da perlt alles ab. Auch du.",
    "Berühren verboten. Steht auf dem Schild. Das Schild hat der Wind.",
  ],
  pokePurse: ["Du hast {n} Perlen in der Tasche und piekst die KASSE?"],

  // The guests, before the third tide of a night. It knows all of them.
  guestSquid: [
    "Der Kalmar! Gib ihm nicht die Hand. Sonst schüttelst du bis Dienstag.",
    "Versteck die guten Karten. Wenn der Kalmar lacht, läuft er aus.",
  ],
  guestJellyfish: [
    "Die Qualle. Kein Hirn, kein Rückgrat, hat den Adel abgeschafft.",
    "Vorsicht, die Qualle. Könige sind ihr egal. Ihr ist alles egal. Sie ist WASSER.",
  ],
  guestWhale: [
    "Der Wal geht baden. Behalt den Pegel im Auge. DEN da.",
    "Ich hatte dem Wal gesagt: ein Glas. Er hat den Hafen genommen.",
  ],
  guestOctopus: [
    "Der Oktopus hält nur mal kurz deine Karten. So fängt es an.",
    "Acht Arme, und die Tür musste trotzdem ICH aufhalten.",
  ],
  guestEel: [
    "Der Aal hat’s eilig. Also hast du’s auch eilig. Ein Blatt weniger, und weg ist er.",
    "Der Aal. Windet sich aus allem raus. Jetzt auch aus deinem letzten Blatt.",
  ],
  guestTurtle: [
    "Die Schildkröte wirft nichts weg. Du also auch nicht. Da steht noch ein Röhrenfernseher.",
    "Abwerfen ist heute nicht. Die Schildkröte ist zweihundert und trennt Müll.",
  ],
  guestGull: [
    "KARTEN FESTHALTEN! Die Möwe! Auf Norderney hat sie mir ein Brötchen geklaut. Und Onkel Heinz!",
    "Die Möwe. Zwei Karten pro Besuch. Sie nennt das ‚Pommes‘.",
  ],
  guestParrotfish: [
    "Der Papageifisch hasst Wiederholungen. Der Papageifisch hasst Wiederholungen. … Jetzt ist er sauer.",
    "Jedes Blatt nur einmal. Der Papageifisch hat deswegen schon den Fernseher abgemeldet.",
  ],
  guestWalrus: [
    "Das Walross will fünf Karten. Jedes Mal. Bei DEN Zähnen frage ich nicht nach.",
    "Fünf Karten fürs Walross. Bei vier ruft es den Kellner. ICH bin der Kellner.",
  ],
  guestShark: [
    "Der Kredithai. Eine Perle pro Karte. Der hat bei MIR gelernt.",
    "Lächle den Kredithai an. Aber zeig nicht mehr Zähne als er. Gut. Das schafft auch keiner.",
  ],
  guestStingray: [
    "Der Stachelrochen halbiert alles. War auf Kindergeburtstagen sehr beliebt. Einmal.",
    "Halbe Punkte, halber Mult. Beim Bezahlen macht der Stachelrochen das genauso.",
  ],
  guestLobster: [
    "Der Hummer. In MEINEM Priel. Mach ihn fertig, dann gibt’s Muscheln zum halben Pr– nein. Aber mach ihn FERTIG!",
    "DER. Kneift dir die Muscheln zu. Das ist MEIN Kniff! Den hat er von MIR!",
    "Der Hummer ist da. Ich zittere nicht. Der Hut zittert. Ersäuf ihn. Geht nicht. VERSUCH’S.",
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

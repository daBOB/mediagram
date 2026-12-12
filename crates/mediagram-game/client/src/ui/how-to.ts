import type { GameKind } from "../protocol/GameKind";
import type { PowerPlay } from "../protocol/PowerPlay";

/** How the games built on the buzzer quiz score a question. */
const SPEED_POINTS =
  "Je schneller du richtig liegst, desto mehr Punkte: 1.000 sofort, 500 kurz vor Schluss. Falsch oder zu spät bringt nichts.";

const MOST_POINTS = "Wer am Ende die meisten Punkte hat, gewinnt.";

/** The early lock of every buzzer: a press before it opens, and any press while locked, locks it a second. */
const EARLY_BUZZ =
  "Drückst du, bevor der Buzzer frei ist, ist er eine Sekunde gesperrt („Zu früh!“). Jeder weitere Druck startet die Sekunde neu.";

/** Eulenspiegel and Im Bilde share the buzzer round of pictures; only what the TV shows differs. */
const BUZZ_PICTURE = [
  "Erkennst du es, drück „BUZZ!“ und sag die Lösung laut. Wer zuerst drückt, ist dran; mit „Passe“ steigst du bei diesem Bild aus.",
  EARLY_BUZZ,
  "Kurz darauf zeigt dein Handy die Lösung. Tipp ehrlich „Richtig“ oder „Falsch“; falsch heißt, bei diesem Bild bist du raus.",
  `Richtig bringt 1.000 Punkte. Buzzert eine Weile niemand, löst der Fernseher auf. ${MOST_POINTS}`,
];

/** How each game is played, step by step: the lobby's ready screen and a guest round's intro in Kopfnuss read it.
 *  No wildcard: a new game does not compile without its steps. */
export const HOW_TO: Record<GameKind, readonly string[]> = {
  quiz: [
    "Der Fernseher zeigt eine Frage aus Filmen, Allgemeinwissen oder beidem. Dein Handy zeigt dieselbe Frage mit vier Antworten.",
    "Nach ein paar Sekunden gehen die Antworten frei: Tipp eine an. Nur dein erster Tipp zählt, ändern geht nicht.",
    SPEED_POINTS,
    `Danach zeigt der Fernseher die Lösung. ${MOST_POINTS}`,
  ],
  poster: [
    "Der Fernseher zeigt ein Film- oder Serienplakat, erst ganz verschwommen, dann Schritt für Schritt schärfer.",
    "Auf deinem Handy stehen vier Titel. Tipp an, welcher Film oder welche Serie es ist.",
    "Nur wer zuerst richtig tippt, holt das Plakat: 1.000 Punkte, solange es verschwommen ist, bis hinunter zu 500, wenn es scharf ist.",
    `Falsch getippt heißt: Bei diesem Plakat bist du raus. ${MOST_POINTS}`,
  ],
  grenzfall: [
    "Der Fernseher zeigt nur den Umriss eines Landes. Erst kommen die bekannten Formen, zum Schluss die kniffligen.",
    "Auf deinem Handy stehen vier Länder, später oft Nachbarn. Tipp an, welches es ist – nur dein erster Tipp zählt.",
    SPEED_POINTS,
    MOST_POINTS,
  ],
  spruchreif: [
    "Der Fernseher zeigt den Anfang eines Sprichworts, abwechselnd ein deutsches und ein englisches. Zum Schluss kommen die seltenen.",
    "Auf deinem Handy stehen vier Enden, die alle passend klingen. Tipp an, wie es wirklich weitergeht – nur dein erster Tipp zählt.",
    SPEED_POINTS,
    MOST_POINTS,
  ],
  zuendstoff: [
    "Der Fernseher zeigt euch im Kreis und eine Bombe mit verstecktem Zünder. Niemand weiß, wann sie hochgeht.",
    "Hast du die Bombe, tipp auf deinem Handy einen Namen an: So wirfst du sie dem zu.",
    "Fliegt sie zu dir, tipp „Fangen!“, wenn sie bei dir landet. Zu früh oder gar nicht getippt, fällt sie runter, und Aufheben kostet Zeit.",
    "Wer die Bombe beim Knall hält, verliert ein Leben. Ohne Leben bist du raus; wer als Letzter übrig ist, gewinnt.",
  ],
  letztes_wort: [
    "Jede Runde moderiert ein anderer von euch. Der Fernseher zeigt eine Frage mit vielen richtigen Antworten; eine Uhr läuft, die keiner sieht.",
    "Weißt du eine Antwort, drück „BUZZ!“ und sag sie laut. Die Moderation hat alle Antworten auf dem Handy und entscheidet.",
    EARLY_BUZZ,
    "Richtig, und du nimmst den Stab. Falsch oder schon genannt, und du bist für diese Runde raus.",
    "Wer den Stab hält, wenn die Zeit um ist, hat das letzte Wort und gewinnt die Runde. Die meisten gewonnenen Runden gewinnen.",
  ],
  gleich_und_gleich: [
    "Der Fernseher zeigt zwei Themen. Auf deinem Handy kommen acht Namen nacheinander, bei jedem in anderer Reihenfolge.",
    "Tipp bei jedem Namen das Thema an, zu dem er gehört. Jeder Tipp ist endgültig.",
    "Dein Handy verrät nicht, ob es stimmte. Erst wenn alle fertig sind oder die Zeit um ist, löst der Fernseher auf.",
    "Jeder richtig sortierte Name bringt 125 Punkte, alle acht zusammen 1.000.",
  ],
  der_reihe_nach: [
    "Der Fernseher sagt, worum es geht: „Was war zuerst?“ oder „Wie geht der Satz?“. Dein Handy zeigt fünf Teile, bei jedem anders gemischt.",
    "Tipp sie der Reihe nach an: das früheste Ereignis zuerst, beim Satz den Anfang zuerst. Jeder Tipp ist endgültig.",
    "Sind alle fertig oder ist die Zeit um, zeigt der Fernseher die Lösung, bei Ereignissen mit Jahreszahlen.",
    "Es zählen die meisten Teile, die untereinander richtig stehen: 200 Punkte für jedes, alles richtig gibt 1.000.",
  ],
  eulenspiegel: ["Der Fernseher zeigt ein Bilderrätsel: ein Wort oder einen Spruch, wörtlich gemalt.", ...BUZZ_PICTURE],
  im_bilde: [
    "Der Fernseher zeigt ein Bild mit einer Frage dazu, bunt gemischt: Spielekarten, alte Logos, Drachen und mehr.",
    ...BUZZ_PICTURE,
  ],
  kopfnuss: [
    "Qual der Wahl: Vor jeder Frage stimmt ihr am Handy über die Kategorie ab. Die mit den meisten Stimmen kommt dran.",
    "Dann die Frage mit vier Antworten: Je schneller richtig, desto mehr Punkte. Im Stammpublikum zählt jede Frage doppelt.",
    "Bei der Abstimmung kannst du ein Power-Play auf jemanden werfen. Bei der nächsten Frage versperrt es ihm die Antwortknöpfe.",
    "Dazwischen laufen die anderen Spiele als Gastrunden und der Hot Seat: Einer antwortet gegen die Uhr, die anderen wetten auf ihn.",
    "Zum Schluss der Gipfelsturm: Wer mehr Punkte hat, startet höher am Berg. Wer zuerst den Gipfel erreicht, gewinnt die Show.",
  ],
  dreifelder: [
    "Der Fernseher zeigt eine Frage und drei Felder mit je einer Antwort. Dieselben drei stehen auf deinem Handy.",
    "Tipp an, auf welches Feld du dich stellst. Falsch oder gar nicht gewählt, und du fliegst raus.",
    "Liegen alle, die noch drin sind, daneben, bleiben alle drin. Wer raus ist, rät weiter – Treffer zählen für den Platz.",
    "Wer als Letzter übrig ist, gewinnt. Sind nach der letzten Frage noch mehrere drin, gewinnt, wer schneller richtig lag.",
  ],
  preisfrage: [
    "Der Fernseher zeigt ein seltsames Produkt aus dem Netz. Dein Handy zeigt es auch, mit einem Tastenfeld darunter.",
    "Tipp den Preis in Euro und Cent ein und drück „Tipp abgeben“. Du hast einen Versuch.",
    "Je näher du am echten Preis liegst, ob drüber oder drunter, desto mehr Punkte, bis 1.000. Auf den Cent genau gibt es 500 extra.",
    `Wer das Doppelte oder mehr tippt, bekommt nichts. ${MOST_POINTS}`,
  ],
  kritzelei: [
    "Reihum zeichnet einer. Wer dran ist, holt sich das Zeichenbrett und tippt „Ich bin dran“; dann steht dort das Wort.",
    "Gezeichnet wird mit dem Finger, der Fernseher zeigt jeden Strich live. Alle anderen raten laut.",
    "Hat es jemand, tippt der Zeichner „Erraten!“ und dann den Namen. Schafft es keiner, tippt er „Niemand“.",
    `Wer es errät, bekommt 2 Punkte, der Zeichner 1. ${MOST_POINTS}`,
  ],
  race: [
    "Jeder hat vier Figuren im Haus. Bist du dran, tipp „Würfeln“; der Würfel fliegt auf dem Fernseher.",
    "Mit einer 6 kommt eine neue Figur raus, und du würfelst nochmal. Steht nichts auf dem Brett, hast du drei Versuche für eine 6.",
    "Kannst du mehrere Figuren ziehen, wählst du am Handy, welche. Landest du auf einer fremden Figur, muss sie zurück ins Haus.",
    "Ins Ziel geht es nur mit passender Augenzahl. Wer zuerst alle vier Figuren im Ziel hat, gewinnt.",
  ],
  grand_allee: [
    "Der Fernseher zeigt den Boulevard. Bist du dran, tipp „Würfeln“ und lauf. Eine 6 darf nochmal.",
    "Freies Grundstück? Kaufen. Auf einer Baustelle baust du ein Hotel – der Genehmigungswürfel entscheidet, ob du darfst.",
    "Am Rathaus vorbei kaufst du Eingänge. Landet jemand auf deinem Eingang, zahlt er: Nächte × Preis des Hotels.",
    "Über die Bank gibt es Geld. Fehlt dir Geld, versteigerst du Besitz an die anderen; wer eine Rechnung nicht zahlen kann, ist raus.",
    "Nach der letzten Runde gewinnt, wer am meisten besitzt: Geld, Grundstücke und gebaute Hotels zählen.",
  ],
  fluechtig: [
    "Einer ist flüchtig und fährt unsichtbar durch die Stadt auf dem Fernseher. Die anderen jagen ihn mit ihren Figuren.",
    "Bist du dran, tipp am Handy, wohin du fährst, und wenn nötig, womit: Taxi, Bus oder U-Bahn. Jede Fahrt kostet ein Ticket.",
    "Vom Flüchtigen sehen alle nur das Ticket im Fahrtenbuch. In manchen Runden taucht er kurz auf dem Plan auf.",
    "Er hat dazu Schattenfahrten: Dann bleibt sogar die Linie geheim, und nur so kommt er mit der Fähre über den Fluss.",
    "Fährt ein Jäger auf sein Feld, ist er gefangen. Hält er alle Runden durch, ist er entkommen.",
  ],
  nachtwache: [
    "Der Wächter im Fernseher lässt eine Uhr laufen, die nie anhält. Steht sie auf null, hat er gewonnen.",
    "Bist du dran, wähl „1 Würfel“ oder „2 Würfel“, dann den Stein, auf den du ziehst. Auf einem Schlüsselstein bekommst du einen Schlüssel.",
    "Sammle Schlüssel in allen sechs Farben. Mit dem Schwarzen Schlüssel darfst du nicht durch die Pforte.",
    "An der Pforte ziehst du eine Angst. Ist es deine eigene, besiegst du den Wächter; sonst geht es zurück zum Grabstein, die Schlüssel bleiben.",
    "Ruft der Wächter, tipp schnell „JA, MEIN WÄCHTER!“. Wer zu langsam ist, landet im Schwarzen Loch.",
  ],
  mau_mau: [
    "Jeder hat fünf Karten auf dem Handy, der Fernseher zeigt die oberste Karte. Leg eine gleicher Farbe oder gleichen Werts.",
    "Passt nichts, tipp „Karte ziehen“. Passt die gezogene, darfst du sie gleich spielen, sonst „Behalten“.",
    "Sieben: Der Nächste zieht zwei, außer er legt eine Sieben nach. Acht: Der Nächste setzt aus. Bube: geht immer und wünscht eine Farbe.",
    "Mit der vorletzten Karte tipp „Mau! und spielen“, sonst gibt es eine Strafkarte. Wer zuerst keine Karten mehr hat, gewinnt.",
  ],
  schwimmen: [
    "Jeder hat drei Karten auf dem Handy, drei liegen offen in der Mitte. Gezählt wird nur deine beste Farbe.",
    "Ass zählt 11, Zehn und Bilder 10, die anderen ihren Wert. Drei gleiche Werte zählen 30½, mehr als 31 geht nicht.",
    "Bist du dran: „Tauschen“ (eine Karte gegen eine aus der Mitte), „Alle drei tauschen“, „Schieben“ oder „Klopfen“.",
    "Nach dem Klopfen hat jeder noch einen Zug, dann wird aufgedeckt. Wer 31 hat, beendet die Runde sofort.",
    "Das schwächste Blatt verliert ein Leben. Ohne Leben schwimmst du, beim nächsten Mal bist du raus. Wer übrig bleibt, gewinnt.",
  ],
  durak: [
    "Jeder hat sechs Karten auf dem Handy, eine Farbe ist Trumpf. Wer angreift, legt eine Karte mit „Ausspielen“.",
    "Wer verteidigt, schlägt sie mit einer höheren Karte derselben Farbe oder mit Trumpf („Schlagen“) – oder nimmt alles auf („Aufnehmen“).",
    "Die anderen dürfen Karten dazulegen, deren Wert schon auf dem Tisch liegt, dann „Fertig“. Ist alles geschlagen, sind die Karten weg.",
    "Danach wird auf sechs Karten nachgezogen, solange der Stapel reicht. Wer am Ende noch Karten hält, ist der Durak.",
  ],
  tien_len: [
    "Jeder hat 13 Karten auf dem Handy. Die 2 ist die höchste, die 3 die niedrigste; bei gleichem Wert schlägt Herz Karo, Kreuz und Pik.",
    "Wer die niedrigste Karte hat, fängt an und legt sie mit aus: einzeln, als Paar, Drilling, Vierling oder Straße.",
    "Der Nächste legt dieselbe Art mit gleich vielen Karten, nur höher („Legen“), oder er passt und ist raus, bis der Tisch leer ist.",
    "Legt keiner drüber, wird abgeräumt, und wer zuletzt gelegt hat, spielt neu aus.",
    "Auf Zweien darf auch eine Bombe, sogar nach dem Passen: ein Vierling oder eine Doppelstraße. Wer zuerst alle Karten los ist, gewinnt.",
  ],
  spielwiese: [
    "Vier Minispiele nacheinander auf dem Fernseher, dein Handy ist der Controller.",
    "Wiesenlauf: Lauf mit dem Daumen-Stick und sammle die meisten Blumen. Krähenschreck: Ziel mit dem Handy, tipp und verscheuch Krähen.",
    "Hufeisen: Daumen halten, ausholen, loslassen, nah an den Pfosten. Seifenkiste: Handy als Lenkrad, als Erster ins Ziel.",
    `Platz 1, 2 und 3 jedes Minispiels bringen 3, 2 und 1 Punkt. ${MOST_POINTS}`,
  ],
};

/** The parts of the Kopfnuss show that are no guest game, by their title in the show: the announcement after
 *  each part's bumper film reads them. */
export const SHOW_PART_HOW_TO: Record<"Qual der Wahl" | "Stammpublikum" | "Hot Seat" | "Gipfelsturm", readonly string[]> = {
  "Qual der Wahl": [
    "Drei Fragen, vor jeder eine Abstimmung: Der Fernseher zeigt die Kategorien, du tippst bei „Welche Kategorie?“ eine an.",
    "Die meisten Stimmen gewinnen; bei Gleichstand zählt die Stimme dessen, der hinten liegt. Dann kommt eine Frage daraus mit vier Antworten.",
    "Zu Beginn kommt per Los ein Power-Play in deinen Beutel, wenn er nicht voll ist. Nach deiner Stimme fragt das Handy „Power-Play werfen?“.",
    "Such eins aus und tipp an, auf wen, oder „Nicht werfen“. Wen eins trifft, dem liegt es bei der Frage über den Antwortknöpfen.",
    SPEED_POINTS,
  ],
  Stammpublikum: [
    "Zwei Fragen aus Filmen und Serien eurer Mediathek. Vor jeder stimmt ihr wie in Qual der Wahl über die Kategorie ab.",
    "Unter der Frage steht auf dem Fernseher, woher sie stammt, etwa aus „Die Simpsons“. Dein Handy zeigt vier Antworten.",
    "Auch hier kommt zu Beginn per Los ein Power-Play dazu, wenn dein Beutel nicht voll ist, und bei der Abstimmung darfst du werfen.",
    "Jede Frage zählt doppelt: 2.000 Punkte sofort, 1.000 kurz vor Schluss. Falsch oder zu spät bringt nichts.",
  ],
  "Hot Seat": [
    "Jeder sitzt einmal auf dem Hot Seat, wer hinten liegt, zuerst. Der Fernseher zeigt, wer sitzt, und seine Kategorie, gezogen per Los.",
    "Die anderen wetten, wie viele er schafft, etwa „3 bis 4“, tippen den Einsatz ein und drücken „Einsatz setzen“. Ohne Punkte keine Wette.",
    "Wer sitzt, beantwortet gegen die Uhr so viele Fragen wie möglich. Ob sie stimmen, zeigt der Fernseher erst, wenn die Zeit um ist.",
    "Jede richtige Antwort bringt dem Sitzenden 200 Punkte. Wer richtig gewettet hat, gewinnt seinen Einsatz dazu, sonst verliert er ihn.",
  ],
  Gipfelsturm: [
    "Der Berg hat 20 Stufen. Wer führt, startet auf Stufe 10, die anderen je nach Punkten tiefer. Wer zuerst oben ist, gewinnt die Show.",
    "Vor jeder Runde nennt der Fernseher das Spiel. Hast du noch Power-Plays, wirf eins: „Ausrutscher“ oder „Bremsklotz“, dann auf wen.",
    "Ein Ausrutscher kostet sofort eine Stufe, ein Bremsklotz eine Stufe beim Steigen dieser Runde.",
    "Bei Folge, Vokale und Verbindung: „BUZZ!“, Lösung laut sagen, „Richtig“ oder „Falsch“. Zu früh gedrückt sperrt eine Sekunde, jedes Mal neu.",
    "Wer in der Runde die meisten Punkte holt, steigt zwei Stufen, wer die zweitmeisten hat, eine. Gleichstand vorn klärt eine Schätzfrage.",
  ],
};

/** Before the practice round: what power plays are, how you get one and how you throw it. */
export const POWER_PLAYS_INTRO: readonly string[] = [
  "Ein Power-Play ist ein Streich: Du wirfst es auf das Handy eines anderen, und bei der nächsten Frage liegt es über seinen Antwortknöpfen.",
  "Zu Beginn jeder Fragerunde, Qual der Wahl wie Stammpublikum, bekommt jeder eins per Los. In deinen Beutel passen drei.",
  "Geworfen wird bei der Abstimmung: Erst die Kategorie wählen, dann bei „Power-Play werfen?“ eins aussuchen und antippen, auf wen.",
  "Pro Abstimmung wirfst du höchstens eins. Mit „Nicht werfen“ behältst du es für später, auch für den Gipfelsturm.",
  "Trifft dich eins: Antwort freimachen, dann doppelt antippen. Dasselbe zweimal wirkt stärker; Lauffeuer hebt Eiszeit und Verschnürt auf.",
];

/** Each power play: what it does to the phone it hits, and how the hit player gets through it. */
export const POWER_PLAY_HOW_TO: Record<PowerPlay, { does: string; free: string }> = {
  eiszeit: {
    does: "Auf jedem Antwortknopf liegt Eis, die Antworten darunter sind verschwommen. Wer öfter getroffen ist, hat bis zu drei Schichten.",
    free: "Tipp achtmal auf deine Antwort, dann bricht eine Schicht. Ist das Eis ab, tipp sie doppelt an. Es kommt nicht wieder.",
  },
  glibber: {
    does: "Grüner Glibber läuft über deine Antwortknöpfe.",
    free: "Wisch deine Antwort mit dem Finger frei und tipp sie sofort doppelt an: Nach etwa einer Sekunde fließt der Glibber zurück.",
  },
  verschnuert: {
    does: "Um jeden Antwortknopf sind Seile geknotet: drei, bei mehr Treffern fünf oder sechs.",
    free: "Wisch quer über die Seile, jeder Wisch schneidet eins durch. Sind alle an deiner Antwort durch, tipp sie doppelt an.",
  },
  lauffeuer: {
    does: "Feuer frisst sich von unten über deine Knöpfe. Nach ein paar Sekunden sind sie abgebrannt und lassen sich nicht mehr antippen.",
    free: "Freimachen musst du nichts, nur schnell sein: Tipp deine Antwort doppelt an, bevor sie abgebrannt ist.",
  },
  lichtkegel: {
    does: "Dein Bildschirm wird schwarz, und die Antworten liegen an neuen Plätzen, nicht so wie auf dem Fernseher.",
    free: "Dein Finger ist die Taschenlampe: Fahr über den Bildschirm, bis du deine Antwort findest, dann tipp sie doppelt an.",
  },
};

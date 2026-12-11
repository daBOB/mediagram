import type { GameEntry } from "../protocol/GameEntry";
import type { GameKind } from "../protocol/GameKind";

/** The shelf's two halves, one row at a time: quick party rounds, and the board and card games. */
export type ShelfGroup = "mini" | "full";
export const GROUP_NAMES: Record<ShelfGroup, string> = { mini: "Minispiele", full: "Spiele" };
export const GROUPS: readonly ShelfGroup[] = ["mini", "full"];

/** A game on the shelf that cannot be started yet: being built, or only planned. */
export type Badge = "wip" | "soon";
export const BADGE_TEXT: Record<Badge, string> = { wip: "WIP", soon: "Coming soon" };

/** One poster on the shelf. `key` is the host's game kind for a playable game, the art's file stem otherwise. */
export type ShelfItem = {
  key: string;
  name: string;
  min: number;
  max: number;
  blurb: string;
  group: ShelfGroup;
  /** The host's entry; absent while the game is not playable. */
  game?: GameEntry;
  badge?: Badge;
};

/** What the shelf says about each game the host offers. No wildcard: a new game does not compile without its text. */
const PLAYABLE: Record<GameKind, { blurb: string; group: ShelfGroup }> = {
  quiz: { group: "mini", blurb: "Fragen aus Filmen, Allgemeinwissen oder beidem. Wer zuerst richtig drückt, holt die meisten Punkte." },
  poster: { group: "mini", blurb: "Ein Film- oder Serienplakat wird Schritt für Schritt schärfer. Wer es zuerst erkennt, gewinnt die Runde – falsch getippt heißt aussetzen." },
  grenzfall: { group: "mini", blurb: "Auf dem Fernseher erscheint nur der Umriss eines Landes. Welches ist es? Erst die bekannten, am Ende die kniffligen – je schneller richtig, desto mehr Punkte." },
  spruchreif: { group: "mini", blurb: "Der Fernseher zeigt den Anfang eines Sprichworts, abwechselnd deutsch und englisch. Wie geht es weiter? Vier Enden stehen zur Wahl – je schneller richtig, desto mehr Punkte." },
  zuendstoff: { group: "mini", blurb: "Alle stehen im Kreis, eine Bombe mit verstecktem Zünder fliegt herum. Tipp an, wem du sie zuwirfst – und fang sie mit Fangen!, wenn sie bei dir landet. Fallen lassen kostet Zeit. Wer sie beim Knall hält, verliert ein Leben." },
  letztes_wort: { group: "mini", blurb: "Eine Frage, viele richtige Antworten und eine versteckte Uhr. Wer buzzert, sagt seine Antwort laut, die Moderation entscheidet. Richtig holt dir den Stab, falsch bist du raus – wer ihn hält, wenn die Zeit um ist, hat das letzte Wort." },
  gleich_und_gleich: { group: "mini", blurb: "Zwei Themen, acht Namen: Jeder sortiert auf dem eigenen Handy, was wohin gehört. Erst am Ende zeigt der Fernseher, wer richtig lag." },
  der_reihe_nach: { group: "mini", blurb: "Fünf Ereignisse oder die Teile eines Satzes: Tipp sie auf dem Handy in der richtigen Reihenfolge an. Der Fernseher löst auf." },
  eulenspiegel: { group: "mini", blurb: "Ein Wort oder ein Spruch, wörtlich gemalt. Wer es erkennt, drückt BUZZ! und sagt es laut – die Lösung kommt aufs eigene Handy, und ehrlich sagst du, ob es stimmte." },
  im_bilde: { group: "mini", blurb: "Spielekarten, alte Logos, Drachen und mehr: Bilder einer Kategorie. Erkennen, buzzern, laut sagen – richtig gibt 1.000 Punkte." },
  kopfnuss: { group: "full", blurb: "Die ganze Show: Qual der Wahl mit Streichen aufs Handy, die anderen Spiele als Gastrunden, Stammpublikum mit doppelten Punkten – und am Ende der Gipfelsturm um den Sieg." },
  dreifelder: { group: "mini", blurb: "Eine Frage, drei Felder. Wer falsch steht, fliegt raus – wer als Letzter übrig bleibt, gewinnt." },
  preisfrage: { group: "mini", blurb: "Seltsame Produkte aus dem Netz: Wer schätzt den Preis am genauesten? Je näher dran, desto mehr Punkte." },
  kritzelei: { group: "mini", blurb: "Einer zeichnet mit dem Finger auf dem Tablet, der Fernseher zeigt jeden Strich live. Alle raten laut – wer's zuerst hat, punktet." },
  race: { group: "full", blurb: "Das Rennen ums Brett: vier Figuren, mit einer Sechs geht es los, und wer geschlagen wird, muss zurück nach Hause." },
  grand_allee: { group: "full", blurb: "Grundstücke kaufen, Hotels bauen, Eingänge setzen – und die Gäste zahlen. Der reichste Hotelier am Boulevard gewinnt." },
  fluechtig: { group: "full", blurb: "Einer flieht unsichtbar durch die Stadt, die anderen jagen ihn. Nur seine Tickets verraten, wie er fährt – und ab und zu taucht er auf." },
  nachtwache: { group: "full", blurb: "Ein unheimlicher Wächter im Fernseher treibt euch an: Sammelt alle sechs Schlüssel vor Ablauf der Uhr – sonst gewinnt er. Spuknacht (12+) & Blutnacht (18+)." },
  mau_mau: { group: "full", blurb: "Farbe oder Wert bedienen: Sieben zieht zwei, Acht setzt aus, der Bube wünscht – und wer die vorletzte Karte legt, ruft „Mau!“." },
  schwimmen: { group: "full", blurb: "Drei Karten auf der Hand, drei in der Mitte: tauschen, klopfen, 31 sammeln. Wer am schwächsten bleibt, verliert ein Leben." },
  durak: { group: "full", blurb: "Angreifen, verteidigen, dazulegen. Wer am Ende noch Karten hält, ist der Durak." },
  tien_len: { group: "full", blurb: "Der vietnamesische Klassiker: Paare, Drillinge und Straßen höher legen als die anderen. Wer zuerst alle Karten los ist, gewinnt." },
  spielwiese: { group: "full", blurb: "Vier Minispiele mit dem Handy als Controller: laufen, zielen, werfen, lenken. Die meisten Punkte gewinnen." },
};

/** The games in the works and the ones planned, in the order the shelf shows them within their half. */
/** What a game is about, in the shelf's first sentence: enough to name a round before it starts. */
export const gameInOneLine = (kind: GameKind) => PLAYABLE[kind].blurb.split(/(?<=[.!?])\s/)[0];

export const UPCOMING: readonly ShelfItem[] = [
  { key: "neunmalklug", name: "Neunmalklug", min: 2, max: 8, group: "mini", badge: "soon", blurb: "Ein Quiz mit frechem Moderator: knifflige Fragen, fiese Fallen und jede Menge Sprüche über eure Antworten." },
  { key: "lebensweg", name: "Lebensweg", min: 2, max: 6, group: "full", badge: "wip", blurb: "Mit dem Auto den Lebensberg hinauf: Ausbildung, Beruf, Familie und Haus. Wer oben am meisten erreicht hat, gewinnt." },
  { key: "wissensreise", name: "Wissensreise", min: 2, max: 6, group: "full", badge: "soon", blurb: "Würfeln, ziehen, Frage beantworten: In sechs Kategorien je einen Stein sammeln – wer zuerst alle hat, gewinnt die Reise." },
  { key: "grundstueck", name: "Grundstück", min: 2, max: 6, group: "full", badge: "soon", blurb: "Grundstücke in einer erfundenen Stadt kaufen, Häuser bauen und Miete kassieren, wenn die anderen bei dir landen." },
  { key: "wortwerk", name: "Wortwerk", min: 2, max: 4, group: "full", badge: "soon", blurb: "Buchstabensteine legen, Wörter kreuzen, Bonusfelder nutzen. Die höchste Punktzahl gewinnt, wenn die Steine ausgehen." },
  { key: "neuland", name: "Neuland", min: 3, max: 4, group: "full", badge: "soon", blurb: "Eine neue Insel: Rohstoffe sammeln, tauschen, Straßen und Siedlungen bauen. Wer zuerst sein Bauziel erreicht, gewinnt." },
  { key: "feldzug", name: "Feldzug", min: 2, max: 6, group: "full", badge: "soon", blurb: "Gebiete auf einer erfundenen Karte erobern: Armeen setzen, mit Würfeln angreifen, Grenzen halten." },
  { key: "gassenwechsel", name: "Gassenwechsel", min: 2, max: 4, group: "full", badge: "soon", blurb: "Gassen ins Labyrinth schieben und dir den Weg zu deinen geheimen Schätzen bahnen. Wer zuerst alle hat, gewinnt." },
  { key: "pleitier", name: "Pleitier", min: 2, max: 4, group: "full", badge: "soon", blurb: "Alle starten mit einer Million – und müssen sie loswerden. Wer zuerst pleite ist, gewinnt." },
  { key: "radau", name: "Radau", min: 3, max: 6, group: "full", badge: "soon", blurb: "Würfeln, dann erklären, vorspielen, Geräusche machen oder zeichnen – gegen die Uhr. Richtig geraten bringt euch voran." },
  { key: "sprechstunde", name: "Sprechstunde", min: 3, max: 6, group: "full", badge: "soon", blurb: "Ehrliche Fragen über dich und die anderen, durch sechs Lebensabschnitte: Wie gut kennt ihr euch wirklich?" },
  { key: "herz", name: "Herz", min: 4, max: 4, group: "full", badge: "soon", blurb: "Stiche vermeiden – vor allem Herzen und die Pik-Dame. Wenige Punkte gewinnen; wer alles einsammelt, dreht den Spieß um." },
  { key: "euchre", name: "Euchre", min: 4, max: 4, group: "full", badge: "soon", blurb: "Zwei gegen zwei: Trumpf wählen, die Buben stechen am höchsten. Drei von fünf Stichen bringen Punkte." },
  { key: "pikett", name: "Pikett", min: 2, max: 2, group: "full", badge: "soon", blurb: "Das alte französische Duell zu zweit: Blätter melden, Stiche machen, Punkte sammeln." },
  { key: "schafkopf", name: "Schafkopf", min: 4, max: 4, group: "full", badge: "soon", blurb: "Der bayerische Klassiker zu viert: Ober und Unter sind Trumpf, Spieler und Partner gegen die anderen zwei." },
  { key: "klabberjass", name: "Klabberjass", min: 2, max: 4, group: "full", badge: "soon", blurb: "Trumpf wählen, Folgen melden, Stiche zählen: das Kartenspiel aus der Jass-Familie, in Holland und der Schweiz zu Hause." },
];

const RANK = { mini: 0, full: 10, playable: 0, wip: 1, soon: 2 } as const;
const rank = (i: ShelfItem) => RANK[i.group] + RANK[i.badge ?? "playable"];

/**
 * The shelf, in order: the minigames, then the full games; in each half the playable ones in the
 * host's order, then the ones being built, then the planned ones.
 */
export function shelfItems(games: readonly GameEntry[]): ShelfItem[] {
  const playable = games.map((game): ShelfItem => ({ key: game.kind, name: game.name, min: game.min, max: game.max, game, ...PLAYABLE[game.kind] }));
  // sort is stable, so each rank keeps the order it came in
  return [...playable, ...UPCOMING].sort((a, b) => rank(a) - rank(b));
}

/** The line under an unplayable game's name, where a playable one says what OK does. */
export const upcomingLine = (badge: Badge) => (badge === "wip" ? "In Arbeit – noch nicht spielbar" : "Kommt bald – noch nicht spielbar");

//! Word pool for Kritzelei, the drawing game: kids mode draws from the simple words here,
//! normal mode from one topic of `kritzelei_topics`.
use rand::{seq::{IndexedRandom, SliceRandom}, Rng};

use crate::kritzelei_topics::TOPICS;

/// Drawable German nouns; `true` = simple enough for kids mode.
pub(crate) const WORDS: &[(&str, bool)] = &[
    ("Hund", true), ("Katze", true), ("Haus", true), ("Sonne", true), ("Mond", true), ("Stern", true), ("Baum", true),
    ("Blume", true), ("Auto", true), ("Boot", true), ("Ball", true), ("Fisch", true), ("Vogel", true), ("Maus", true),
    ("Kuh", true), ("Schwein", true), ("Pferd", true), ("Schaf", true), ("Ente", true), ("Hase", true),
    ("Apfel", true), ("Banane", true), ("Birne", true), ("Kirsche", true), ("Erdbeere", true), ("Torte", true),
    ("Eis", true), ("Brot", true), ("Ei", true), ("Käse", true), ("Wurst", true), ("Pizza", true), ("Kuchen", true),
    ("Keks", true), ("Milch", true), ("Tasse", true), ("Teller", true), ("Löffel", true), ("Gabel", true),
    ("Messer", true), ("Stuhl", true), ("Tisch", true), ("Bett", true), ("Tür", true), ("Fenster", true),
    ("Lampe", true), ("Uhr", true), ("Buch", true), ("Stift", true), ("Schere", true), ("Schuh", true),
    ("Socke", true), ("Hose", true), ("Mütze", true), ("Hut", true), ("Brille", true), ("Regenschirm", true),
    ("Zug", true), ("Bus", true), ("Flugzeug", true), ("Fahrrad", true), ("Traktor", true), ("Ampel", true),
    ("Brücke", true), ("Berg", true), ("Wolke", true), ("Regen", true), ("Schnee", true), ("Regenbogen", true),
    ("Feuer", true), ("Fahne", true), ("Herz", true), ("Krone", true), ("Schloss", true), ("Drache", true),
    ("Gespenst", true), ("Hexe", true), ("Elefant", true), ("Giraffe", true), ("Löwe", true), ("Affe", true),
    ("Bär", true), ("Schlange", true), ("Frosch", true), ("Schmetterling", true), ("Biene", true),
    ("Marienkäfer", true), ("Spinne", true), ("Schnecke", true), ("Igel", true), ("Eule", true), ("Pinguin", true),
    ("Krokodil", true), ("Zebra", true), ("Nilpferd", true), ("Schildkröte", true), ("Tulpe", true), ("Pilz", true),
    ("Kürbis", true), ("Karotte", true), ("Tomate", true), ("Traube", true), ("Zitrone", true), ("Ananas", true),
    ("Zahnbürste", true), ("Schlüssel", true), ("Rakete", true), ("Roboter", true), ("Schneemann", true),
    ("Zelt", true), ("Leiter", true), ("Kerze", true), ("Geschenk", true), ("Luftballon", true), ("Trommel", true),
    ("Gitarre", true), ("Schaukel", true), ("Rutsche", true), ("Sandburg", true), ("Eimer", true), ("Besen", true),
    ("Telefon", true), ("Fernseher", true), ("Nase", true), ("Hand", true), ("Fuß", true), ("Auge", true),
    ("Mund", true), ("Ohr", true), ("Zahn", true), ("Glocke", true), ("Sessel", true), ("Kamm", true),
    ("Seife", true), ("Flasche", true), ("Handschuh", true), ("Schal", true), ("Jacke", true), ("Kleid", true),
    ("Rock", true), ("Leuchtturm", false), ("Windmühle", false), ("Vulkan", false), ("Wasserfall", false),
    ("Insel", false), ("Wüste", false), ("Kaktus", false), ("Palme", false), ("Tannenzapfen", false),
    ("Sonnenblume", false), ("Gänseblümchen", false), ("Fernglas", false), ("Kompass", false), ("Landkarte", false),
    ("Schatztruhe", false), ("Piratenschiff", false), ("Anker", false), ("Segelboot", false), ("Hubschrauber", false),
    ("Ballon", false), ("Fallschirm", false), ("Skateboard", false), ("Motorrad", false), ("Wohnwagen", false),
    ("Feuerwehr", false), ("Krankenwagen", false), ("Polizeiauto", false), ("Bagger", false), ("Kran", false),
    ("Baustelle", false), ("Eisenbahn", false), ("Bahnhof", false), ("Tankstelle", false), ("Wecker", false),
    ("Sanduhr", false), ("Taschenlampe", false), ("Staubsauger", false), ("Waschmaschine", false),
    ("Kühlschrank", false), ("Toaster", false), ("Mikrofon", false), ("Kamera", false), ("Lautsprecher", false),
    ("Kopfhörer", false), ("Klavier", false), ("Geige", false), ("Trompete", false), ("Flöte", false),
    ("Saxophon", false), ("Akkordeon", false), ("Mundharmonika", false), ("Notenschlüssel", false), ("Zirkus", false),
    ("Clown", false), ("Zauberer", false), ("Magier", false), ("Zauberstab", false), ("Ritter", false),
    ("Prinzessin", false), ("Königin", false), ("Burggraben", false), ("Zugbrücke", false), ("Schwert", false),
    ("Schild", false), ("Bogen", false), ("Pfeil", false), ("Fackel", false), ("Lagerfeuer", false),
    ("Hängematte", false), ("Schlafsack", false), ("Rucksack", false), ("Wanderstiefel", false),
    ("Gipfelkreuz", false), ("Skihütte", false), ("Schlitten", false), ("Schlittschuh", false), ("Snowboard", false),
    ("Eiszapfen", false), ("Iglu", false), ("Eisbär", false), ("Walross", false), ("Seehund", false),
    ("Delfin", false), ("Hai", false), ("Wal", false), ("Qualle", false), ("Seestern", false), ("Krebs", false),
    ("Hummer", false), ("Tintenfisch", false), ("Muschel", false), ("Seepferdchen", false), ("Korallenriff", false),
    ("Taucher", false), ("Schnorchel", false), ("Strandkorb", false), ("Sonnenschirm", false), ("Sandalen", false),
    ("Badehose", false), ("Wasserball", false), ("Rettungsring", false), ("Angelrute", false), ("Fischernetz", false),
    ("Hängebrücke", false), ("Hochhaus", false), ("Kirchturm", false), ("Moschee", false), ("Pyramide", false),
    ("Sphinx", false), ("Kolosseum", false), ("Eiffelturm", false), ("Brunnen", false), ("Denkmal", false),
    ("Laterne", false), ("Briefkasten", false), ("Parkbank", false), ("Spielplatz", false), ("Karussell", false),
    ("Riesenrad", false), ("Achterbahn", false), ("Zuckerwatte", false), ("Bratwurst", false), ("Brezel", false),
    ("Lebkuchen", false), ("Spaghetti", false), ("Hamburger", false), ("Pommes", false), ("Popcorn", false),
    ("Schokolade", false), ("Lutscher", false), ("Honigglas", false), ("Marmelade", false), ("Butter", false),
    ("Joghurt", false), ("Müsli", false), ("Pfannkuchen", false), ("Waffel", false), ("Sushi", false),
    ("Salat", false), ("Gurke", false), ("Paprika", false), ("Zwiebel", false), ("Knoblauch", false),
    ("Kartoffel", false), ("Brokkoli", false), ("Mais", false), ("Erdnuss", false), ("Walnuss", false),
    ("Kastanie", false), ("Eichel", false), ("Himbeere", false), ("Pfirsich", false), ("Melone", false),
    ("Kokosnuss", false), ("Kiwi", false), ("Mango", false), ("Pfeffermühle", false), ("Salzstreuer", false),
    ("Kochtopf", false), ("Pfanne", false), ("Reibe", false), ("Nudelholz", false), ("Schneebesen", false),
    ("Korkenzieher", false), ("Flaschenöffner", false), ("Gießkanne", false), ("Schubkarre", false),
    ("Spaten", false), ("Harke", false), ("Rasenmäher", false), ("Gartenzwerg", false), ("Vogelhaus", false),
    ("Vogelscheuche", false), ("Heuhaufen", false), ("Scheune", false), ("Bauernhof", false), ("Hühnerstall", false),
    ("Hahn", false), ("Truthahn", false), ("Pfau", false), ("Flamingo", false), ("Storch", false), ("Papagei", false),
    ("Adler", false), ("Fledermaus", false), ("Eichhörnchen", false), ("Fuchs", false), ("Wolf", false),
    ("Reh", false), ("Hirsch", false), ("Elch", false), ("Känguru", false), ("Koala", false), ("Panda", false),
    ("Nashorn", false), ("Kamel", false), ("Lama", false), ("Gorilla", false), ("Faultier", false),
    ("Stachelschwein", false), ("Maulwurf", false), ("Biber", false), ("Libelle", false), ("Ameise", false),
    ("Raupe", false), ("Käfer", false), ("Skorpion", false), ("Glühwürmchen", false), ("Heißluftballon", false),
    ("Raumschiff", false), ("Astronaut", false), ("Planet", false), ("Komet", false), ("Fernrohr", false),
    ("Satellit", false), ("Ufo", false), ("Außerirdischer", false), ("Mikroskop", false), ("Reagenzglas", false),
    ("Magnet", false), ("Glühbirne", false), ("Batterie", false), ("Steckdose", false), ("Zahnrad", false),
    ("Hammer", false), ("Säge", false), ("Zange", false), ("Schraubenzieher", false), ("Nagel", false),
    ("Schraube", false), ("Wasserhahn", false), ("Badewanne", false), ("Dusche", false), ("Toilette", false),
    ("Spiegel", false), ("Kleiderbügel", false), ("Bügeleisen", false), ("Nähmaschine", false),
    ("Stricknadel", false), ("Wollknäuel", false), ("Knopf", false), ("Reißverschluss", false), ("Krawatte", false),
    ("Fliege", false), ("Handtasche", false), ("Geldbeutel", false), ("Sparschwein", false), ("Münze", false),
    ("Schatzkarte", false), ("Ring", false), ("Halskette", false), ("Diamant", false), ("Zepter", false),
    ("Thron", false), ("Schachbrett", false), ("Würfel", false), ("Spielkarte", false), ("Puzzle", false),
    ("Dartscheibe", false), ("Bowlingkugel", false), ("Billardtisch", false), ("Fußballtor", false),
    ("Tennisschläger", false), ("Basketballkorb", false), ("Golfschläger", false), ("Boxhandschuh", false),
    ("Medaille", false), ("Pokal", false), ("Zielscheibe", false), ("Luftmatratze", false), ("Trampolin", false),
    ("Jonglierkeule", false), ("Seiltänzer", false), ("Stelzenläufer", false), ("Skelett", false), ("Mumie", false),
    ("Vampir", false), ("Zombie", false), ("Kürbislaterne", false), ("Weihnachtsbaum", false), ("Nikolaus", false),
    ("Rentier", false), ("Adventskranz", false), ("Osterei", false), ("Osterhase", false), ("Feuerwerk", false),
    ("Konfetti", false), ("Girlande", false), ("Partyhut", false),
];

/// Every kid word once, shuffled.
pub(crate) fn kids_deck(rng: &mut impl Rng) -> Vec<&'static str> {
    let mut words: Vec<&'static str> = WORDS.iter().filter(|(_, kid)| *kid).map(|(w, _)| *w).collect();
    words.shuffle(rng);
    words
}

/// One random topic and its words, shuffled: a normal-mode game draws only from it.
pub(crate) fn topic_deck(rng: &mut impl Rng) -> (&'static str, Vec<&'static str>) {
    let (topic, words) = TOPICS.choose(rng).expect("topics are never empty");
    let mut words = words.to_vec();
    words.shuffle(rng);
    (topic, words)
}

#[cfg(test)]
#[path = "kritzelei_words_tests.rs"]
mod tests;

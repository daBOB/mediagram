//! Normal-mode Kritzelei topics: one random topic per game, every word drawn from it.

/// Topic name and its drawable German nouns; each topic holds more words than any game has turns.
pub(crate) const TOPICS: &[(&str, &[&str])] = &[
    ("Tiere", &[
        "Hund", "Katze", "Maus", "Kuh", "Schwein", "Pferd", "Schaf", "Hase", "Elefant", "Giraffe", "Löwe", "Affe",
        "Bär", "Zebra", "Nilpferd", "Krokodil", "Schlange", "Frosch", "Schildkröte", "Känguru", "Koala", "Panda",
        "Nashorn", "Kamel", "Lama", "Gorilla", "Faultier", "Fuchs", "Wolf", "Reh", "Hirsch", "Elch", "Eichhörnchen",
        "Igel", "Stachelschwein", "Maulwurf", "Biber", "Fledermaus", "Hahn", "Esel", "Tiger", "Skorpion"
    ]),
    ("Vögel & Insekten", &[
        "Vogel", "Ente", "Eule", "Pinguin", "Truthahn", "Pfau", "Flamingo", "Storch", "Papagei", "Adler", "Biene",
        "Schmetterling", "Marienkäfer", "Spinne", "Schnecke", "Libelle", "Ameise", "Raupe", "Käfer", "Glühwürmchen",
        "Fliege", "Taube", "Rabe", "Möwe", "Schwan", "Huhn", "Gans", "Specht", "Hummel", "Grille", "Wespe", "Mücke",
        "Vogelhaus", "Vogelscheuche"
    ]),
    ("Meer & Strand", &[
        "Fisch", "Boot", "Eisbär", "Walross", "Seehund", "Delfin", "Hai", "Wal", "Qualle", "Seestern", "Krebs",
        "Hummer", "Tintenfisch", "Muschel", "Seepferdchen", "Korallenriff", "Taucher", "Schnorchel", "Strandkorb",
        "Sonnenschirm", "Sandalen", "Badehose", "Wasserball", "Rettungsring", "Angelrute", "Fischernetz", "Insel",
        "Palme", "Sandburg", "Eimer", "Segelboot", "Piratenschiff", "Anker", "Schatztruhe", "Schatzkarte", "Kokosnuss"
    ]),
    ("Obst & Gemüse", &[
        "Apfel", "Banane", "Birne", "Kirsche", "Erdbeere", "Traube", "Zitrone", "Ananas", "Himbeere", "Pfirsich",
        "Melone", "Kiwi", "Mango", "Kürbis", "Karotte", "Tomate", "Pilz", "Gurke", "Paprika", "Zwiebel", "Knoblauch",
        "Kartoffel", "Brokkoli", "Mais", "Salat", "Erdnuss", "Walnuss", "Kastanie", "Eichel", "Pflaume", "Orange",
        "Blumenkohl", "Radieschen", "Erbse", "Spargel", "Aubergine", "Zucchini"
    ]),
    ("Essen & Trinken", &[
        "Torte", "Eis", "Brot", "Ei", "Käse", "Wurst", "Pizza", "Kuchen", "Keks", "Milch", "Zuckerwatte", "Bratwurst",
        "Brezel", "Lebkuchen", "Spaghetti", "Hamburger", "Pommes", "Popcorn", "Schokolade", "Lutscher", "Honigglas",
        "Marmelade", "Butter", "Joghurt", "Müsli", "Pfannkuchen", "Waffel", "Sushi", "Tasse", "Flasche", "Brötchen",
        "Nudeln", "Suppe", "Kakao", "Limonade", "Donut", "Muffin", "Sandwich", "Croissant"
    ]),
    ("Küche & Zuhause", &[
        "Teller", "Löffel", "Gabel", "Messer", "Stuhl", "Tisch", "Bett", "Tür", "Fenster", "Lampe", "Uhr", "Sessel",
        "Kamm", "Seife", "Zahnbürste", "Kerze", "Telefon", "Fernseher", "Besen", "Staubsauger", "Waschmaschine",
        "Kühlschrank", "Toaster", "Pfeffermühle", "Salzstreuer", "Kochtopf", "Pfanne", "Reibe", "Nudelholz",
        "Schneebesen", "Korkenzieher", "Flaschenöffner", "Wasserhahn", "Badewanne", "Dusche", "Toilette", "Spiegel",
        "Kleiderbügel", "Bügeleisen", "Schlüssel", "Sofa", "Teppich", "Kissen", "Schrank", "Regal"
    ]),
    ("Kleidung & Körper", &[
        "Schuh", "Socke", "Hose", "Mütze", "Hut", "Brille", "Regenschirm", "Handschuh", "Schal", "Jacke", "Kleid",
        "Rock", "Krawatte", "Handtasche", "Geldbeutel", "Münze", "Sparschwein", "Halskette", "Ring", "Knopf",
        "Reißverschluss", "Nähmaschine", "Stricknadel", "Wollknäuel", "Nase", "Hand", "Fuß", "Auge", "Mund", "Ohr",
        "Zahn", "Stiefel", "Pullover", "Gürtel", "Bart", "Daumen", "Haar", "Zunge", "Bauch"
    ]),
    ("Fahrzeuge & Verkehr", &[
        "Auto", "Zug", "Bus", "Flugzeug", "Fahrrad", "Traktor", "Ampel", "Hubschrauber", "Fallschirm", "Skateboard",
        "Motorrad", "Wohnwagen", "Feuerwehr", "Krankenwagen", "Polizeiauto", "Bagger", "Kran", "Eisenbahn",
        "Heißluftballon", "Ballon", "Schubkarre", "Straßenbahn", "Lastwagen", "Roller", "Taxi", "Fähre", "Dreirad",
        "Verkehrsschild", "Tunnel", "Rettungshubschrauber", "Kutsche", "Gabelstapler", "Segelflugzeug", "U-Boot",
        "Tretboot", "Rollstuhl"
    ]),
    ("Orte & Bauwerke", &[
        "Haus", "Brücke", "Hängebrücke", "Baustelle", "Bahnhof", "Tankstelle", "Laterne", "Briefkasten", "Brunnen",
        "Denkmal", "Parkbank", "Hochhaus", "Kirchturm", "Moschee", "Pyramide", "Sphinx", "Kolosseum", "Eiffelturm",
        "Leuchtturm", "Windmühle", "Scheune", "Bauernhof", "Hühnerstall", "Spielplatz", "Karussell", "Riesenrad",
        "Achterbahn", "Zirkus", "Schule", "Krankenhaus", "Bibliothek", "Flughafen", "Supermarkt", "Hafen", "Stadion",
        "Bäckerei", "Gefängnis", "Wasserturm"
    ]),
    ("Weltraum", &[
        "Stern", "Mond", "Sonne", "Raumschiff", "Astronaut", "Planet", "Komet", "Fernrohr", "Satellit", "Ufo",
        "Außerirdischer", "Rakete", "Teleskop", "Sternschnuppe", "Saturn", "Galaxie", "Sternbild", "Raumanzug",
        "Marsrover", "Meteorit", "Raumstation", "Erde", "Mondkrater", "Sternenhimmel", "Mondsichel", "Kometenschweif",
        "Landefähre", "Raumfähre"
    ]),
    ("Technik & Geräte", &[
        "Mikroskop", "Reagenzglas", "Magnet", "Glühbirne", "Batterie", "Steckdose", "Zahnrad", "Fernglas", "Kompass",
        "Landkarte", "Sanduhr", "Taschenlampe", "Mikrofon", "Kamera", "Lautsprecher", "Kopfhörer", "Waage",
        "Thermometer", "Globus", "Computer", "Laser", "Wecker", "Radio", "Taschenrechner", "Drucker", "Tastatur",
        "Fernbedienung", "Kabel", "Stecker", "Ventilator", "Funkgerät", "Fotoapparat", "Videokamera", "Lupe",
        "Barometer", "Lötkolben", "Akku", "Antenne", "Roboter"
    ]),
    ("Werkstatt & Garten", &[
        "Hammer", "Säge", "Zange", "Schraubenzieher", "Nagel", "Schraube", "Leiter", "Gießkanne", "Spaten", "Harke",
        "Rasenmäher", "Gartenzwerg", "Zaun", "Pinsel", "Farbeimer", "Bohrmaschine", "Axt", "Schleifpapier", "Schaufel",
        "Blumentopf", "Gewächshaus", "Sonnenblume", "Tulpe", "Gänseblümchen", "Blume", "Baum", "Tannenzapfen", "Kaktus",
        "Rose", "Gartenschlauch", "Hacke", "Meterstab", "Heuhaufen", "Schraubstock", "Zollstock", "Wasserwaage"
    ]),
    ("Natur & Wetter", &[
        "Berg", "Wolke", "Regen", "Schnee", "Regenbogen", "Feuer", "Vulkan", "Wasserfall", "Wüste", "Eiszapfen", "Iglu",
        "Schneemann", "Gipfelkreuz", "Skihütte", "Snowboard", "Schlittschuh", "Schlitten", "Lagerfeuer", "Hängematte",
        "Schlafsack", "Rucksack", "Wanderstiefel", "Zelt", "Blitz", "Donner", "Nebel", "Sturm", "Tornado", "Fluss",
        "See", "Wald", "Höhle", "Hügel", "Tal", "Welle"
    ]),
    ("Märchen & Ritter", &[
        "Krone", "Schloss", "Drache", "Gespenst", "Hexe", "Prinzessin", "Königin", "Burggraben", "Zugbrücke", "Schwert",
        "Schild", "Bogen", "Pfeil", "Fackel", "Ritter", "Zauberer", "Magier", "Zauberstab", "Zepter", "Thron",
        "Diamant", "Skelett", "Mumie", "Vampir", "Zombie", "Einhorn", "Fee", "Zwerg", "Riese", "Prinz", "König",
        "Rüstung", "Hexenbesen", "Zauberhut", "Kristallkugel", "Giftapfel", "Schatz", "Zauberbuch", "Burg"
    ]),
    ("Sport & Spiel", &[
        "Ball", "Schachbrett", "Würfel", "Spielkarte", "Puzzle", "Dartscheibe", "Bowlingkugel", "Billardtisch",
        "Fußballtor", "Tennisschläger", "Basketballkorb", "Golfschläger", "Boxhandschuh", "Medaille", "Pokal",
        "Zielscheibe", "Luftmatratze", "Trampolin", "Fahne", "Schaukel", "Rutsche", "Schiedsrichter", "Pfeife", "Ski",
        "Hantel", "Springseil", "Kegel", "Tischtennisschläger", "Federball", "Rollschuh", "Angel", "Brettspiel",
        "Domino", "Kartenhaus", "Jojo"
    ]),
    ("Musik & Bühne", &[
        "Trommel", "Gitarre", "Klavier", "Geige", "Trompete", "Flöte", "Saxophon", "Akkordeon", "Mundharmonika",
        "Notenschlüssel", "Glocke", "Clown", "Jonglierkeule", "Seiltänzer", "Stelzenläufer", "Cello", "Harfe",
        "Posaune", "Xylophon", "Tamburin", "Dirigent", "Bühne", "Vorhang", "Zylinder", "Sänger", "Orgel", "Banjo",
        "Schlagzeug", "Triangel", "Dudelsack", "Kastagnetten", "Plattenspieler", "Notenblatt", "Taktstock"
    ]),
    ("Feste & Feiern", &[
        "Weihnachtsbaum", "Nikolaus", "Rentier", "Adventskranz", "Osterei", "Osterhase", "Kürbislaterne", "Herz",
        "Luftballon", "Geschenk", "Feuerwerk", "Konfetti", "Girlande", "Partyhut", "Geburtstagstorte", "Hochzeitstorte",
        "Lebkuchenhaus", "Weihnachtsstern", "Nussknacker", "Tannenbaum", "Lichterkette", "Kranz", "Krippe",
        "Schneeflocke", "Wunderkerze", "Sektglas", "Brautkleid", "Schleife", "Fotoalbum", "Geburtstagskerze",
        "Weihnachtsmann", "Osternest", "Festzelt", "Luftschlange"
    ]),
    ("Schule & Büro", &[
        "Buch", "Stift", "Schere", "Schultasche", "Tafel", "Lineal", "Radiergummi", "Heft", "Kreide", "Locher",
        "Büroklammer", "Schreibtisch", "Bleistift", "Spitzer", "Kleber", "Federmäppchen", "Zirkel", "Klassenzimmer",
        "Pult", "Aktenordner", "Tacker", "Briefumschlag", "Stempel", "Kalender", "Zettel", "Lexikon", "Brief",
        "Aktentasche", "Papierkorb", "Whiteboard", "Notizblock", "Textmarker", "Füller", "Schulbank"
    ]),
];

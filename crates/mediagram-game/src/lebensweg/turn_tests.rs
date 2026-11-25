use super::board::{Field, Kind, Stop};
use super::cards::CARDS;
use super::play::play;
use super::rules::{Invest, Rules};
use super::turn::{Game, Opt, Question};

const K: i64 = 1_000;

/// A game past the setup, every player on the Hochschule path (no career yet, 195,000 cash).
fn game(players: usize) -> Game {
    let mut g = Game::new(players, Rules::default(), 7);
    for _ in 0..players {
        pick(&mut g, Opt::Branch(0));
    }
    g
}

fn pick(g: &mut Game, opt: Opt) {
    let i = g.ask().unwrap().options.iter().position(|&o| o == opt).unwrap_or_else(|| panic!("{opt:?} not in {:?}", g.ask()));
    g.answer(i);
}

/// The turn's spin shows `n`; `then` are the spins that follow (a card's, a contest's, a sale's).
fn spin(g: &mut Game, n: u8, then: &[u8]) {
    g.table.queued.push_back(n);
    g.table.queued.extend(then);
    pick(g, Opt::Spin);
}

fn asked(g: &Game) -> Question {
    g.ask().unwrap().question
}

/// Who is asked what next.
fn next(g: &Game) -> (usize, Question) {
    let a = g.ask().unwrap();
    (a.player, a.question)
}

fn not_degree(skip: usize) -> usize {
    CARDS.careers.iter().enumerate().filter(|(_, c)| !c.degree).nth(skip).unwrap().0
}

/// Puts these career cards on top of the pile, in order.
fn on_top(g: &mut Game, cards: &[usize]) {
    g.table.careers.retain(|c| !cards.contains(c));
    for &c in cards.iter().rev() {
        g.table.careers.push_front(c);
    }
}

fn cash(g: &Game) -> Vec<i64> {
    g.table.seats.iter().map(|s| s.cash / K).collect()
}

/// Puts the turn's car one step before the first field `is` picks (from a field that is not a STOP).
fn before(g: &mut Game, is: impl Fn(&Field) -> bool) {
    let f = &g.table.board.fields;
    let pred = (0..f.len()).find(|&i| f[i].kind != Kind::Stop && f[i].next.len() == 1 && is(&f[f[i].next[0]])).unwrap();
    g.table.seats[g.turn].field = pred;
}

#[test]
fn each_player_picks_a_path_before_anyone_spins_and_the_exam_spin_comes_at_once() {
    let mut g = Game::new(2, Rules::default(), 7);
    assert_eq!(next(&g), (0, Question::Path));
    pick(&mut g, Opt::Branch(0));
    assert_eq!(g.table.seats[0].cash, 325 * K - 130 * K, "start money and tuition × 1.3");
    assert_eq!(next(&g), (1, Question::Path), "before anyone spins");
    pick(&mut g, Opt::Branch(1));
    let first = g.ask().unwrap().options[0];
    pick(&mut g, first);
    assert_eq!(next(&g), (0, Question::Turn));
    spin(&mut g, 10, &[]);
    assert_eq!(g.table.board.fields[g.table.seats[0].field].stop, Some(Stop::Exam));
    assert_eq!(next(&g), (0, Question::Turn), "the exam's spin comes in the same turn");
    spin(&mut g, 2, &[]);
    assert!(!g.table.seats[0].degree && g.table.seats[0].career.is_none());
    assert_eq!(next(&g), (1, Question::Turn), "failed: the turn ends");
    spin(&mut g, 1, &[]);
    assert_eq!(next(&g), (0, Question::Turn));
    spin(&mut g, 3, &[]);
    let cards = g.ask().unwrap().options.clone();
    assert_eq!((next(&g), cards.len()), ((0, Question::Career), 4));
    pick(&mut g, cards[0]);
    assert!(g.table.seats[0].degree && g.table.seats[0].career.is_some());
    assert_eq!(g.table.careers.len(), 18, "two careers taken, the three not taken went back");
    assert_eq!(next(&g), (1, Question::Turn), "passed: the turn ends");
}

#[test]
fn beruf_draws_two_careers_and_may_take_only_those_without_a_degree() {
    let (koch, other) = (not_degree(0), not_degree(1));
    // one of the two needs a degree: only the other can be taken
    let mut g = Game::new(1, Rules::default(), 7);
    on_top(&mut g, &[0, koch, other]);
    pick(&mut g, Opt::Branch(1));
    assert_eq!(g.ask().unwrap().options, vec![Opt::Card(koch)]);
    assert_eq!(g.table.careers.front(), Some(&other), "two drawn, no more");
    pick(&mut g, Opt::Card(koch));
    spin(&mut g, 1, &[]);
    assert_eq!(g.table.seats[0].cash, 325 * K + CARDS.careers[koch].bonus, "the first field is a Zahltag: the bonus salary");
    // both need a degree: draw on until one does not
    let mut g = Game::new(1, Rules::default(), 7);
    on_top(&mut g, &[0, 1, koch, other]);
    pick(&mut g, Opt::Branch(1));
    assert_eq!(g.ask().unwrap().options, vec![Opt::Card(koch)]);
    assert_eq!(g.table.careers.iter().rev().take(2).collect::<Vec<_>>(), [&1, &0], "the degree cards went under the pile");
}

#[test]
fn a_career_field_without_a_degree_keeps_the_old_career_when_a_degree_card_comes() {
    let mut g = game(1);
    let koch = not_degree(0);
    g.table.seats[0].career = Some(koch);
    before(&mut g, |f| f.kind == Kind::Career);
    let pred = g.table.seats[0].field;
    on_top(&mut g, &[0]);
    spin(&mut g, 1, &[]);
    assert_eq!((asked(&g), g.table.seats[0].career), (Question::Turn, Some(koch)), "no choice");
    assert_eq!(g.table.careers.back(), Some(&0));
    g.table.seats[0].degree = true;
    g.table.seats[0].field = pred;
    on_top(&mut g, &[0]);
    spin(&mut g, 1, &[]);
    assert_eq!(g.ask().unwrap().options, vec![Opt::Card(0), Opt::Keep]);
}

#[test]
fn passing_a_zahltag_pays_the_salary_and_landing_the_bonus() {
    let mut g = game(1);
    g.table.seats[0].career = Some(0);
    let (salary, bonus) = (CARDS.careers[0].salary, CARDS.careers[0].bonus);
    // a doubled Zahltag: the first passed, the second landed on
    let f = &g.table.board.fields;
    let payday = |i: usize| f[i].kind == Kind::Payday;
    let pred = (0..f.len()).find(|&i| f[i].kind != Kind::Stop && f[i].next.len() == 1 && payday(f[i].next[0]) && payday(f[f[i].next[0]].next[0])).unwrap();
    g.table.seats[0].field = pred;
    let was = g.table.seats[0].cash;
    spin(&mut g, 2, &[]);
    assert_eq!(g.table.seats[0].cash - was, salary + bonus);
}

#[test]
fn the_decision_stops_ask_then_spin_again_down_the_way_picked() {
    for (stop, q, fork) in [(Stop::Wedding, Question::Wedding, 1), (Stop::Family, Question::Family, 2), (Stop::RetireEarly, Question::RetireEarly, 4)] {
        for (answer, branch) in [(Opt::Yes, 0), (Opt::No, 1)] {
            let mut g = game(2);
            before(&mut g, |f| f.stop == Some(stop));
            spin(&mut g, 1, &[]);
            assert_eq!(asked(&g), q);
            let was = g.table.seats[0].clone();
            pick(&mut g, answer);
            let s = &g.table.seats[0];
            let paid = answer == Opt::Yes && stop != Stop::RetireEarly;
            assert_eq!(was.cash - s.cash, if paid { 65 * K } else { 0 }, "{stop:?} {answer:?}");
            assert_eq!(s.pegs() - was.pegs(), i64::from(paid));
            assert_eq!(next(&g), (0, Question::Turn), "spin again, same turn");
            spin(&mut g, 1, &[]);
            assert_eq!(g.table.seats[0].ways[fork], Some(branch), "{stop:?} {answer:?}");
        }
    }
}

#[test]
fn at_lebensmitte_red_takes_the_krise_and_black_the_freie_fahrt() {
    for (n, branch) in [(3, 1), (4, 0)] {
        let mut g = game(2);
        before(&mut g, |f| f.stop == Some(Stop::Midlife));
        spin(&mut g, 1, &[]);
        assert_eq!(next(&g), (0, Question::Turn), "spin at once, same turn");
        spin(&mut g, n, &[]);
        assert_eq!(g.table.seats[0].ways[3], Some(branch));
    }
}

#[test]
fn geldanlage_pays_ten_to_fifty_thousand_whoever_spins_its_number() {
    let mut g = game(2);
    before(&mut g, |f| f.kind == Kind::Invest);
    spin(&mut g, 1, &[]);
    assert_eq!(asked(&g), Question::Invest);
    assert_eq!(g.ask().unwrap().options, (1..=10).map(Opt::Number).chain([Opt::No]).collect::<Vec<_>>());
    let was = g.table.seats[0].cash;
    pick(&mut g, Opt::Number(7));
    assert_eq!(was - g.table.seats[0].cash, 65 * K, "50,000 × 1.3");
    assert!(!g.table.free_numbers().contains(&7), "one number per player");
    g.table.seats[0].retired = Some(0);
    for paid in [10, 20, 20, 30, 40, 50, 50] {
        let was = g.table.seats[0].cash;
        g.table.queued.push_back(7);
        g.spin_for(1);
        assert_eq!(g.table.seats[0].cash - was, paid * K, "retired, it still pays");
    }
}

#[test]
fn landing_on_geldanlage_again_moves_it_up_a_level_or_to_another_number() {
    let mut g = game(1);
    g.table.seats[0].invest = Some(Invest { number: 7, level: 0 });
    before(&mut g, |f| f.kind == Kind::Invest);
    let pred = g.table.seats[0].field;
    spin(&mut g, 1, &[]);
    assert_eq!((asked(&g), g.ask().unwrap().options.len()), (Question::InvestAgain, 10), "up a level, or one of nine free numbers");
    let was = g.table.seats[0].cash;
    pick(&mut g, Opt::Yes);
    assert_eq!((g.table.seats[0].cash - was, g.table.seats[0].invest), (10 * K, Some(Invest { number: 7, level: 1 })));
    g.table.seats[0].field = pred;
    spin(&mut g, 1, &[]);
    pick(&mut g, Opt::Number(3));
    assert_eq!(g.table.seats[0].invest, Some(Invest { number: 3, level: 0 }), "moved, it starts again at 10,000");
}

#[test]
fn a_house_is_bought_from_two_cards_and_sold_by_a_spin() {
    let mut g = game(1);
    g.table.seats[0].cash = 1_000 * K;
    before(&mut g, |f| f.kind == Kind::House);
    let pred = g.table.seats[0].field;
    spin(&mut g, 1, &[]);
    assert_eq!(g.ask().unwrap().options, vec![Opt::Buy, Opt::No]);
    pick(&mut g, Opt::Buy);
    let Opt::Card(h) = g.ask().unwrap().options[0] else { panic!("{:?}", g.ask()) };
    let was = g.table.seats[0].cash;
    pick(&mut g, Opt::Card(h));
    assert_eq!(was - g.table.seats[0].cash, g.table.rules.once(CARDS.houses[h].price));
    assert_eq!((g.table.seats[0].houses.clone(), g.table.houses.len()), (vec![h], 10));
    g.table.seats[0].field = pred;
    spin(&mut g, 1, &[]);
    let was = g.table.seats[0].cash;
    g.table.queued.push_back(3);
    pick(&mut g, Opt::Sell);
    assert_eq!(g.table.seats[0].cash - was, g.table.rules.once(CARDS.houses[h].red), "a 3 is red");
    assert!(g.table.seats[0].houses.is_empty());
}

/// Lands player 0 on an Aktion field with card `n` on top; returns everyone's change in thousands.
fn aktion(n: usize, picks: &[Opt], spins: &[u8], setup: impl Fn(&mut Game)) -> (Vec<i64>, Game) {
    let mut g = game(3);
    setup(&mut g);
    let was = cash(&g);
    before(&mut g, |f| f.kind == Kind::Action);
    g.table.actions.retain(|&c| c != n - 1);
    g.table.actions.push_front(n - 1);
    spin(&mut g, 1, spins);
    for &o in picks {
        pick(&mut g, o);
    }
    assert!(g.table.queued.is_empty(), "card {n}: spins left {:?}", g.table.queued);
    (cash(&g).iter().zip(&was).map(|(a, b)| a - b).collect(), g)
}

#[test]
fn every_kind_of_aktion_card_pays_and_costs_as_printed() {
    let none = |_: &mut Game| {};
    assert_eq!(aktion(9, &[], &[], none).0, [50, 0, 0], "from the bank");
    assert_eq!(aktion(1, &[Opt::Player(2)], &[], none).0, [30, 0, -30], "from one, picked");
    assert_eq!(aktion(17, &[Opt::Player(1)], &[], none).0, [-30, 30, 0], "to one");
    assert_eq!(aktion(5, &[], &[], none).0, [40, -20, -20], "from each");
    assert_eq!(aktion(19, &[], &[], none).0, [-40, 20, 20], "to each");
    assert_eq!(aktion(33, &[], &[7], none).0, [70, 0, 0], "spin × 10,000");
    assert_eq!(aktion(35, &[Opt::Player(1)], &[6], none).0, [60, -60, 0], "spin × 10,000 from one");
    assert_eq!(aktion(37, &[], &[4], none).0, [-30, 0, 0], "black");
    assert_eq!(aktion(39, &[], &[4], none).0, [50, 0, 0], "black");
    assert_eq!(aktion(37, &[], &[3], none).0, [30, 0, 0], "red");
    let (paid, g) = aktion(45, &[Opt::A], &[], none);
    assert_eq!((paid, g.table.seats[0].friends), (vec![0, 0, 0], 1), "A: ein Mitfahrer");
    assert_eq!(aktion(16, &[Opt::B], &[], none).0, [-60, 30, 30], "B: to each");
    assert_eq!(aktion(45, &[Opt::B, Opt::Player(1)], &[], none).0, [40, -40, 0], "B: from one, picked");
    let family = |g: &mut Game| (g.table.seats[0].partner, g.table.seats[0].children) = (true, 2);
    assert_eq!(aktion(14, &[], &[], family).0, [30, 0, 0], "per peg");
    assert_eq!(aktion(23, &[], &[], family).0, [-30, 0, 0], "per peg");
}

#[test]
fn when_all_spin_a_tie_spins_again_among_the_tied_only() {
    let none = |_: &mut Game| {};
    // 9, 4, 9: Mia and the third tie; they spin 3 and 8
    assert_eq!(aktion(41, &[], &[9, 4, 9, 3, 8], none).0, [-20, -20, 40]);
    assert_eq!(aktion(43, &[], &[2, 8, 5], none).0, [0, 50, 0], "from the bank");
    // the player and the one picked: 5, 5, then 2, 6
    assert_eq!(aktion(44, &[Opt::Player(1)], &[5, 5, 2, 6], none).0, [0, 50, 0]);
}

#[test]
fn ruhestand_pays_by_arrival_and_the_end_counts_houses_pegs_and_loans() {
    let mut g = game(4);
    let f = &g.table.board.fields;
    let last = (0..f.len()).find(|&i| f[i].next.len() == 1 && g.table.board.is_end(f[i].next[0])).unwrap();
    for s in &mut g.table.seats {
        s.field = last;
    }
    let s = &mut g.table.seats[0];
    (s.houses, s.loans, s.partner, s.children) = (vec![0], 1, true, 1);
    g.table.houses.retain(|&h| h != 0);
    let was = cash(&g);
    for p in 0..4 {
        assert_eq!(next(&g), (p, Question::Turn));
        spin(&mut g, 1, if p == 3 { &[4] } else { &[] });
    }
    assert!(g.over && g.ask().is_none());
    let sale = g.table.rules.once(CARDS.houses[0].black);
    let got: Vec<i64> = cash(&g).iter().zip(&was).map(|(a, b)| a - b).collect();
    assert_eq!(got, [200 + sale / K + 2 * 50 - 60, 100, 50, 10], "the bonus by arrival, not scaled; house, pegs, loan");
}

#[test]
fn a_loan_is_taken_in_whole_fifties() {
    let mut g = game(1);
    g.table.seats[0].cash = 10 * K;
    g.table.pay(0, 75 * K);
    assert_eq!((g.table.seats[0].cash, g.table.seats[0].loans), (35 * K, 2));
}

#[test]
fn geldanlage_pays_its_second_level_twice_on_the_longer_board_only() {
    for (more, ladder) in [(1.0, [10, 20, 30, 40, 50, 50, 50]), (1.3, [10, 20, 20, 30, 40, 50, 50])] {
        let mut g = Game::new(1, Rules { more, ..Rules::default() }, 7);
        g.table.seats[0].invest = Some(Invest { number: 7, level: 0 });
        let paid = ladder.map(|_| {
            let was = g.table.seats[0].cash;
            g.invest_pays(0);
            (g.table.seats[0].cash - was) / K
        });
        assert_eq!(paid, ladder, "more {more}");
    }
}

#[test]
fn seeded_bot_games_end_with_everyone_retired() {
    for players in 1..=6 {
        for seed in 0..10 {
            for more in [1.0, 1.3] {
                let r = play(seed, players, Rules { more, ..Rules::default() });
                assert_eq!(r.worth.len(), players);
                assert!(r.winner < players && r.turns > 0, "seed {seed}, {players} players");
            }
        }
    }
}

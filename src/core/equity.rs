//! Calcul d'equity par énumération exacte.
//!
//! Deux modes de calcul disponibles :
//! - `Classic` : évaluation algorithmique de chaque main ( Vec<Card> )
//! - `Lookup`  : table de lookup pré-calculée + bitmasks + parallélisation Rayon
//!
//! Les deux modes énumèrent tous les boards possibles (résultat exact).

use itertools::Itertools;
use rayon::prelude::*;

use super::card::Card;
use super::deck::{cards_to_mask, FULL_DECK_MASK};
use super::hand::evaluate_hand;
use super::lookup::{eval_7_ids, mask_to_ids_array};

/// Mode de calcul de l'equity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcMode {
    /// Évaluation algorithmique classique (référence).
    Classic,
    /// Table de lookup + bitmasks + Rayon (optimisé).
    Lookup,
}

impl CalcMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            CalcMode::Classic => "Classique",
            CalcMode::Lookup => "Table de lookup",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            CalcMode::Classic => "Évaluation algorithmique de chaque main",
            CalcMode::Lookup => "Table pré-calculée + calcul parallèle",
        }
    }
}

/// Résultat d'un calcul d'equity.
#[derive(Debug, Clone)]
pub struct EquityResult {
    /// Equity du joueur 1 (0.0 - 1.0).
    pub equity_player1: f64,
    /// Equity du joueur 2 (0.0 - 1.0).
    pub equity_player2: f64,
    /// Nombre de boards où le joueur 1 gagne.
    pub wins_player1: u64,
    /// Nombre de boards où le joueur 2 gagne.
    pub wins_player2: u64,
    /// Nombre de boards égalitaires (split pot).
    pub ties: u64,
    /// Nombre total de boards énumérés.
    pub total_boards: u64,
    /// Temps de calcul en millisecondes.
    pub duration_ms: u128,
}

impl EquityResult {
    pub fn equity_p1_pct(&self) -> f64 {
        self.equity_player1 * 100.0
    }

    pub fn equity_p2_pct(&self) -> f64 {
        self.equity_player2 * 100.0
    }
}

/// Streets du jeu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Street {
    Preflop,
    Flop,
    Turn,
    River,
}

impl Street {
    pub fn as_str(&self) -> &'static str {
        match self {
            Street::Preflop => "Pré-flop",
            Street::Flop => "Flop",
            Street::Turn => "Turn",
            Street::River => "River",
        }
    }

    /// Nombre de cartes de board à cette street.
    pub fn board_cards(&self) -> usize {
        match self {
            Street::Preflop => 0,
            Street::Flop => 3,
            Street::Turn => 4,
            Street::River => 5,
        }
    }

    /// Nombre de cartes de board restant à tirer.
    pub fn cards_to_come(&self) -> usize {
        5 - self.board_cards()
    }
}

// ============================================================================
// Mode Classic : évaluation algorithmique (référence)
// ============================================================================

/// Calculer l'equity heads-up par énumération exacte (mode classique).
pub fn calculate_equity_classic(
    hole_cards_p1: &[Card; 2],
    hole_cards_p2: &[Card; 2],
    board: &[Card],
) -> EquityResult {
    let start = std::time::Instant::now();

    assert!(board.len() <= 5, "Le board ne peut pas avoir plus de 5 cartes");

    let mut known_cards: Vec<Card> = Vec::with_capacity(4 + board.len());
    known_cards.extend_from_slice(hole_cards_p1);
    known_cards.extend_from_slice(hole_cards_p2);
    known_cards.extend_from_slice(board);

    let known_mask = cards_to_mask(&known_cards);
    assert_eq!(
        known_mask.count_ones() as usize,
        known_cards.len(),
        "Doublon détecté dans les cartes connues"
    );

    let remaining_mask = FULL_DECK_MASK & !known_mask;
    let remaining: Vec<Card> = (0..52u8)
        .filter(|id| remaining_mask & (1u64 << id) != 0)
        .map(Card::from_id)
        .collect();

    let cards_to_come = 5 - board.len();

    let mut wins_p1: u64 = 0;
    let mut wins_p2: u64 = 0;
    let mut ties: u64 = 0;
    let mut total: u64 = 0;

    if cards_to_come == 0 {
        total = 1;
        let mut full_p1: Vec<Card> = Vec::with_capacity(7);
        full_p1.extend_from_slice(hole_cards_p1);
        full_p1.extend_from_slice(board);
        let mut full_p2: Vec<Card> = Vec::with_capacity(7);
        full_p2.extend_from_slice(hole_cards_p2);
        full_p2.extend_from_slice(board);

        let v1 = evaluate_hand(&full_p1);
        let v2 = evaluate_hand(&full_p2);

        match v1.score.cmp(&v2.score) {
            std::cmp::Ordering::Greater => wins_p1 = 1,
            std::cmp::Ordering::Less => wins_p2 = 1,
            std::cmp::Ordering::Equal => ties = 1,
        }
    } else {
        for combo in remaining.iter().combinations(cards_to_come) {
            total += 1;

            let mut full_board: Vec<Card> = Vec::with_capacity(5);
            full_board.extend_from_slice(board);
            for &c in &combo {
                full_board.push(*c);
            }

            let mut hand_p1: Vec<Card> = Vec::with_capacity(7);
            hand_p1.extend_from_slice(hole_cards_p1);
            hand_p1.extend_from_slice(&full_board);

            let mut hand_p2: Vec<Card> = Vec::with_capacity(7);
            hand_p2.extend_from_slice(hole_cards_p2);
            hand_p2.extend_from_slice(&full_board);

            let v1 = evaluate_hand(&hand_p1);
            let v2 = evaluate_hand(&hand_p2);

            match v1.score.cmp(&v2.score) {
                std::cmp::Ordering::Greater => wins_p1 += 1,
                std::cmp::Ordering::Less => wins_p2 += 1,
                std::cmp::Ordering::Equal => ties += 1,
            }
        }
    }

    build_result(wins_p1, wins_p2, ties, total, start.elapsed().as_millis())
}

// ============================================================================
// Mode Lookup : table pré-calculée + bitmasks + Rayon
// ============================================================================

/// Calculer l'equity heads-up avec la table de lookup et Rayon.
///
/// Utilise des bitmasks u64 pour représenter les mains et la table de
/// lookup pour évaluer chaque main de 5 cartes en O(1).
/// La boucle d'énumération est parallélisée avec Rayon.
pub fn calculate_equity_lookup(
    hole_cards_p1: &[Card; 2],
    hole_cards_p2: &[Card; 2],
    board: &[Card],
) -> EquityResult {
    let start = std::time::Instant::now();

    assert!(board.len() <= 5, "Le board ne peut pas avoir plus de 5 cartes");

    // Convertir en bitmasks
    let p1_mask = cards_to_mask(hole_cards_p1);
    let p2_mask = cards_to_mask(hole_cards_p2);
    let board_mask = cards_to_mask(board);
    let known_mask = p1_mask | p2_mask | board_mask;

    assert_eq!(
        known_mask.count_ones() as usize,
        4 + board.len(),
        "Doublon détecté dans les cartes connues"
    );

    let remaining_mask = FULL_DECK_MASK & !known_mask;
    let cards_to_come = 5 - board.len();

    // Extraire les ids des cartes restantes
    let mut remaining_ids = [0u8; 52];
    let remaining_count = mask_to_ids_array(remaining_mask, &mut remaining_ids);
    let remaining: Vec<u8> = remaining_ids[..remaining_count].to_vec();

    // Ids des hole cards et du board
    let p1_ids_vec: Vec<u8> = hole_cards_p1.iter().map(|c| c.id()).collect();
    let p2_ids_vec: Vec<u8> = hole_cards_p2.iter().map(|c| c.id()).collect();
    let board_ids_vec: Vec<u8> = board.iter().map(|c| c.id()).collect();

    let (wins_p1, wins_p2, ties, total) = if cards_to_come == 0 {
        // River : une seule évaluation
        let mut ids_p1 = [0u8; 7];
        let mut ids_p2 = [0u8; 7];
        ids_p1[..2].copy_from_slice(&p1_ids_vec);
        ids_p1[2..].copy_from_slice(&board_ids_vec);
        ids_p2[..2].copy_from_slice(&p2_ids_vec);
        ids_p2[2..].copy_from_slice(&board_ids_vec);
        ids_p1.sort();
        ids_p2.sort();

        let v1 = eval_7_ids(&ids_p1);
        let v2 = eval_7_ids(&ids_p2);

        match v1.cmp(&v2) {
            std::cmp::Ordering::Greater => (1, 0, 0, 1),
            std::cmp::Ordering::Less => (0, 1, 0, 1),
            std::cmp::Ordering::Equal => (0, 0, 1, 1),
        }
    } else {
        // Énumération parallélisée avec Rayon
        let combos: Vec<Vec<u8>> = remaining
            .iter()
            .combinations(cards_to_come)
            .map(|c| c.into_iter().copied().collect())
            .collect();

        let total = combos.len() as u64;

        let (w1, w2, t) = combos
            .par_iter()
            .map(|combo| {
                // Construire les ids des mains complètes (7 cartes)
                let mut ids_p1 = [0u8; 7];
                let mut ids_p2 = [0u8; 7];

                ids_p1[..2].copy_from_slice(&p1_ids_vec);
                ids_p2[..2].copy_from_slice(&p2_ids_vec);

                let mut idx = 2;
                for &b in &board_ids_vec {
                    ids_p1[idx] = b;
                    ids_p2[idx] = b;
                    idx += 1;
                }
                for &c in combo {
                    ids_p1[idx] = c;
                    ids_p2[idx] = c;
                    idx += 1;
                }

                ids_p1[..idx].sort();
                ids_p2[..idx].sort();

                // Pruning : si le board seul est une quinte flush royale,
                // c'est un tie automatique (main maximale partagée)
                let v1 = eval_7_ids(&ids_p1);
                let v2 = eval_7_ids(&ids_p2);

                match v1.cmp(&v2) {
                    std::cmp::Ordering::Greater => (1u64, 0u64, 0u64),
                    std::cmp::Ordering::Less => (0u64, 1u64, 0u64),
                    std::cmp::Ordering::Equal => (0u64, 0u64, 1u64),
                }
            })
            .reduce(
                || (0u64, 0u64, 0u64),
                |(a1, a2, a3), (b1, b2, b3)| (a1 + b1, a2 + b2, a3 + b3),
            );

        (w1, w2, t, total)
    };

    build_result(wins_p1, wins_p2, ties, total, start.elapsed().as_millis())
}

// ============================================================================
// Dispatcher
// ============================================================================

/// Calculer l'equity avec le mode spécifié.
pub fn calculate_equity(
    hole_cards_p1: &[Card; 2],
    hole_cards_p2: &[Card; 2],
    board: &[Card],
    mode: CalcMode,
) -> EquityResult {
    match mode {
        CalcMode::Classic => calculate_equity_classic(hole_cards_p1, hole_cards_p2, board),
        CalcMode::Lookup => calculate_equity_lookup(hole_cards_p1, hole_cards_p2, board),
    }
}

/// Construire le résultat à partir des compteurs.
fn build_result(wins_p1: u64, wins_p2: u64, ties: u64, total: u64, duration_ms: u128) -> EquityResult {
    let total_f = total as f64;
    let equity_p1 = (wins_p1 as f64 + 0.5 * ties as f64) / total_f;
    let equity_p2 = (wins_p2 as f64 + 0.5 * ties as f64) / total_f;

    EquityResult {
        equity_player1: equity_p1,
        equity_player2: equity_p2,
        wins_player1: wins_p1,
        wins_player2: wins_p2,
        ties,
        total_boards: total,
        duration_ms,
    }
}

/// Déterminer la street actuelle à partir du board.
pub fn current_street(board: &[Card]) -> Street {
    match board.len() {
        0 => Street::Preflop,
        1..=3 => Street::Flop,
        4 => Street::Turn,
        5 => Street::River,
        _ => panic!("Board invalide"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::card::{Rank, Suit};

    fn c(rank: Rank, suit: Suit) -> Card {
        Card::new(rank, suit)
    }

    #[test]
    fn test_river_both_modes_agree() {
        let p1 = [c(Rank::Ace, Suit::Spades), c(Rank::Ace, Suit::Hearts)];
        let p2 = [c(Rank::King, Suit::Spades), c(Rank::King, Suit::Hearts)];
        let board = vec![
            c(Rank::Two, Suit::Clubs),
            c(Rank::Five, Suit::Diamonds),
            c(Rank::Eight, Suit::Hearts),
            c(Rank::Ten, Suit::Clubs),
            c(Rank::Three, Suit::Spades),
        ];
        let classic = calculate_equity_classic(&p1, &p2, &board);
        let lookup = calculate_equity_lookup(&p1, &p2, &board);
        assert_eq!(classic.wins_player1, lookup.wins_player1);
        assert_eq!(classic.wins_player2, lookup.wins_player2);
        assert_eq!(classic.ties, lookup.ties);
        assert_eq!(classic.total_boards, lookup.total_boards);
    }

    #[test]
    fn test_turn_both_modes_agree() {
        let p1 = [c(Rank::Ace, Suit::Spades), c(Rank::King, Suit::Spades)];
        let p2 = [c(Rank::Queen, Suit::Hearts), c(Rank::Jack, Suit::Hearts)];
        let board = vec![
            c(Rank::Ten, Suit::Spades),
            c(Rank::Two, Suit::Clubs),
            c(Rank::Five, Suit::Diamonds),
            c(Rank::Eight, Suit::Clubs),
        ];
        let classic = calculate_equity_classic(&p1, &p2, &board);
        let lookup = calculate_equity_lookup(&p1, &p2, &board);
        assert_eq!(classic.total_boards, 44);
        assert_eq!(lookup.total_boards, 44);
        assert_eq!(classic.wins_player1, lookup.wins_player1);
        assert_eq!(classic.wins_player2, lookup.wins_player2);
        assert_eq!(classic.ties, lookup.ties);
    }

    #[test]
    fn test_flop_both_modes_agree() {
        let p1 = [c(Rank::Ace, Suit::Spades), c(Rank::King, Suit::Spades)];
        let p2 = [c(Rank::Queen, Suit::Hearts), c(Rank::Jack, Suit::Hearts)];
        let board = vec![
            c(Rank::Ten, Suit::Spades),
            c(Rank::Two, Suit::Clubs),
            c(Rank::Five, Suit::Diamonds),
        ];
        let classic = calculate_equity_classic(&p1, &p2, &board);
        let lookup = calculate_equity_lookup(&p1, &p2, &board);
        assert_eq!(classic.total_boards, 990);
        assert_eq!(lookup.total_boards, 990);
        assert_eq!(classic.wins_player1, lookup.wins_player1);
        assert_eq!(classic.wins_player2, lookup.wins_player2);
        assert_eq!(classic.ties, lookup.ties);
        assert!((classic.equity_player1 - lookup.equity_player1).abs() < 1e-10);
    }

    #[test]
    fn test_preflop_both_modes_agree() {
        // AA vs KK pré-flop : les deux modes doivent donner le même résultat exact
        let p1 = [c(Rank::Ace, Suit::Spades), c(Rank::Ace, Suit::Hearts)];
        let p2 = [c(Rank::King, Suit::Spades), c(Rank::King, Suit::Hearts)];
        let board: Vec<Card> = vec![];

        let classic = calculate_equity_classic(&p1, &p2, &board);
        let lookup = calculate_equity_lookup(&p1, &p2, &board);

        assert_eq!(classic.total_boards, 1_712_304);
        assert_eq!(lookup.total_boards, 1_712_304);
        assert_eq!(classic.wins_player1, lookup.wins_player1);
        assert_eq!(classic.wins_player2, lookup.wins_player2);
        assert_eq!(classic.ties, lookup.ties);

        println!(
            "Classic: {:?} ms | Lookup: {:?} ms | Speedup: {:.1}x",
            classic.duration_ms,
            lookup.duration_ms,
            classic.duration_ms as f64 / lookup.duration_ms.max(1) as f64
        );
    }
}

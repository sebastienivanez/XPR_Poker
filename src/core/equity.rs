//! Calcul d'equity par énumération exacte.
//!
//! Énumère tous les boards possibles et calcule la proportion
//! de gains / égalités / défaites pour chaque joueur.

use itertools::Itertools;

use super::card::Card;
use super::deck::{cards_to_mask, FULL_DECK_MASK};
use super::hand::evaluate_hand;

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

/// Calculer l'equity heads-up par énumération exacte.
///
/// # Arguments
/// * `hole_cards_p1` - Les 2 cartes du joueur 1
/// * `hole_cards_p2` - Les 2 cartes du joueur 2
/// * `board` - Les cartes du board déjà connues (0 à 5)
///
/// # Returns
/// Le résultat de l'equity pour les deux joueurs.
pub fn calculate_equity(
    hole_cards_p1: &[Card; 2],
    hole_cards_p2: &[Card; 2],
    board: &[Card],
) -> EquityResult {
    assert!(board.len() <= 5, "Le board ne peut pas avoir plus de 5 cartes");

    // Cartes connues = hole cards + board
    let mut known_cards: Vec<Card> = Vec::with_capacity(4 + board.len());
    known_cards.extend_from_slice(hole_cards_p1);
    known_cards.extend_from_slice(hole_cards_p2);
    known_cards.extend_from_slice(board);

    // Vérifier les doublons
    let known_mask = cards_to_mask(&known_cards);
    assert_eq!(
        known_mask.count_ones() as usize,
        known_cards.len(),
        "Doublon détecté dans les cartes connues"
    );

    // Deck restant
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
        // River : tout est connu, une seule évaluation
        total = 1;
        let mut full_board_p1: Vec<Card> = Vec::with_capacity(7);
        full_board_p1.extend_from_slice(hole_cards_p1);
        full_board_p1.extend_from_slice(board);
        let mut full_board_p2: Vec<Card> = Vec::with_capacity(7);
        full_board_p2.extend_from_slice(hole_cards_p2);
        full_board_p2.extend_from_slice(board);

        let v1 = evaluate_hand(&full_board_p1);
        let v2 = evaluate_hand(&full_board_p2);

        match v1.score.cmp(&v2.score) {
            std::cmp::Ordering::Greater => wins_p1 = 1,
            std::cmp::Ordering::Less => wins_p2 = 1,
            std::cmp::Ordering::Equal => ties = 1,
        }
    } else {
        // Énumérer toutes les combinaisons de cartes à venir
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
    fn test_river_already_decided() {
        // Board complet, pas d'énumération nécessaire
        let p1 = [c(Rank::Ace, Suit::Spades), c(Rank::Ace, Suit::Hearts)];
        let p2 = [c(Rank::King, Suit::Spades), c(Rank::King, Suit::Hearts)];
        let board = vec![
            c(Rank::Two, Suit::Clubs),
            c(Rank::Five, Suit::Diamonds),
            c(Rank::Eight, Suit::Hearts),
            c(Rank::Ten, Suit::Clubs),
            c(Rank::Three, Suit::Spades),
        ];
        let result = calculate_equity(&p1, &p2, &board);
        assert_eq!(result.total_boards, 1);
        assert_eq!(result.wins_player1, 1); // Paire d'As > paire de Rois
        assert_eq!(result.equity_player1, 1.0);
    }

    #[test]
    fn test_turn_enumeration() {
        // Turn : 4 cartes board, 1 à venir = 44 possibilités
        let p1 = [c(Rank::Ace, Suit::Spades), c(Rank::King, Suit::Spades)];
        let p2 = [c(Rank::Queen, Suit::Hearts), c(Rank::Jack, Suit::Hearts)];
        let board = vec![
            c(Rank::Ten, Suit::Spades),
            c(Rank::Two, Suit::Clubs),
            c(Rank::Five, Suit::Diamonds),
            c(Rank::Eight, Suit::Clubs),
        ];
        let result = calculate_equity(&p1, &p2, &board);
        // 52 - 8 cartes connues = 44 cartes restantes
        assert_eq!(result.total_boards, 44);
        assert!(result.equity_player1 + result.equity_player2 - 1.0 < 0.0001);
    }

    #[test]
    fn test_flop_enumeration_count() {
        // Flop : 3 cartes board, 2 à venir = C(45,2) = 990
        let p1 = [c(Rank::Ace, Suit::Spades), c(Rank::King, Suit::Spades)];
        let p2 = [c(Rank::Queen, Suit::Hearts), c(Rank::Jack, Suit::Hearts)];
        let board = vec![
            c(Rank::Ten, Suit::Spades),
            c(Rank::Two, Suit::Clubs),
            c(Rank::Five, Suit::Diamonds),
        ];
        let result = calculate_equity(&p1, &p2, &board);
        assert_eq!(result.total_boards, 990);
    }

    #[test]
    fn test_aa_vs_kk_preflop() {
        // Classique : AA vs KK pré-flop
        // AA devrait être autour de 81-82%
        let p1 = [c(Rank::Ace, Suit::Spades), c(Rank::Ace, Suit::Hearts)];
        let p2 = [c(Rank::King, Suit::Spades), c(Rank::King, Suit::Hearts)];
        let board: Vec<Card> = vec![];
        let result = calculate_equity(&p1, &p2, &board);
        assert_eq!(result.total_boards, 1_712_304); // C(48,5)
        // AA vs KK : AA gagne environ 81.7% du temps
        assert!(result.equity_p1_pct() > 80.0 && result.equity_p1_pct() < 83.0);
    }
}

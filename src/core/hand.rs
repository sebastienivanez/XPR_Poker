//! Évaluateur de mains de poker Texas Hold'em.
//!
//! Évalue une main de 5 à 7 cartes et retourne un score comparable.
//! Plus le score est élevé, plus la main est forte.

use itertools::Itertools;

use super::card::{Card, Rank, Suit};

/// Catégorie de main (par force croissante).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum HandCategory {
    HighCard = 0,
    Pair = 1,
    TwoPair = 2,
    ThreeOfAKind = 3,
    Straight = 4,
    Flush = 5,
    FullHouse = 6,
    FourOfAKind = 7,
    StraightFlush = 8,
}

impl HandCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            HandCategory::HighCard => "Carte haute",
            HandCategory::Pair => "Paire",
            HandCategory::TwoPair => "Double paire",
            HandCategory::ThreeOfAKind => "Brelan",
            HandCategory::Straight => "Quinte",
            HandCategory::Flush => "Couleur",
            HandCategory::FullHouse => "Full",
            HandCategory::FourOfAKind => "Carré",
            HandCategory::StraightFlush => "Quinte flush",
        }
    }
}

/// Résultat de l'évaluation d'une main.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandValue {
    /// Score comparable : plus c'est grand, plus c'est fort.
    pub score: u64,
    /// Catégorie de la main.
    pub category: HandCategory,
    /// Les 5 cartes qui forment la meilleure main.
    pub best_cards: [Card; 5],
}

impl HandValue {
    /// Encoder un score à partir de la catégorie et des ranks.
    /// Format : [category:4bits][rank1:4bits][rank2:4bits]...[rank5:4bits]
    fn encode(category: HandCategory, ranks: &[u8]) -> u64 {
        let mut score = (category as u64) << 60;
        for (i, &r) in ranks.iter().enumerate() {
            score |= (r as u64) << (56 - i * 4);
        }
        score
    }
}

/// Compter les occurrences de chaque rang dans une main.
fn count_ranks(cards: &[Card]) -> [u8; 15] {
    let mut counts = [0u8; 15];
    for card in cards {
        counts[card.rank.value() as usize] += 1;
    }
    counts
}

/// Vérifier si les rangs forment une quinte. Retourne le rang le plus haut de la quinte.
/// Gère le cas particulier A-2-3-4-5 (wheel) où l'As compte comme 1.
fn find_straight(ranks_present: &[bool; 15]) -> Option<u8> {
    // Quinte normale : 5 rangs consécutifs
    for high in (5..=14).rev() {
        if ranks_present[high as usize]
            && ranks_present[(high - 1) as usize]
            && ranks_present[(high - 2) as usize]
            && ranks_present[(high - 3) as usize]
            && ranks_present[(high - 4) as usize]
        {
            return Some(high as u8);
        }
    }
    // Wheel : A-2-3-4-5 (As = 1)
    if ranks_present[14]  // As
        && ranks_present[2]
        && ranks_present[3]
        && ranks_present[4]
        && ranks_present[5]
    {
        return Some(5); // Quinte haute par le 5
    }
    None
}

/// Évaluer exactement 5 cartes.
pub fn evaluate_5(cards: &[Card; 5]) -> HandValue {
    let counts = count_ranks(cards);

    // Présence de chaque rang
    let mut ranks_present = [false; 15];
    for r in 2..=14usize {
        ranks_present[r] = counts[r] > 0;
    }

    // Vérifier la couleur (flush)
    let first_suit = cards[0].suit;
    let is_flush = cards.iter().all(|c| c.suit == first_suit);

    // Vérifier la quinte
    let straight_high = find_straight(&ranks_present);

    // Quinte flush
    if is_flush {
        if let Some(high) = straight_high {
            let score = HandValue::encode(HandCategory::StraightFlush, &[high]);
            return HandValue {
                score,
                category: HandCategory::StraightFlush,
                best_cards: *cards,
            };
        }
    }

    // Grouper les rangs par nombre d'occurrences
    let mut quads: Vec<u8> = Vec::new();
    let mut trips: Vec<u8> = Vec::new();
    let mut pairs: Vec<u8> = Vec::new();
    let mut singles: Vec<u8> = Vec::new();

    for r in (2..=14u8).rev() {
        match counts[r as usize] {
            4 => quads.push(r),
            3 => trips.push(r),
            2 => pairs.push(r),
            1 => singles.push(r),
            _ => {}
        }
    }

    // Carré
    if !quads.is_empty() {
        let q = quads[0];
        let kicker = singles.first().copied().unwrap_or(0);
        let score = HandValue::encode(HandCategory::FourOfAKind, &[q, kicker]);
        return HandValue {
            score,
            category: HandCategory::FourOfAKind,
            best_cards: *cards,
        };
    }

    // Full house (brelan + paire)
    if !trips.is_empty() && !pairs.is_empty() {
        let t = trips[0];
        let p = pairs[0];
        let score = HandValue::encode(HandCategory::FullHouse, &[t, p]);
        return HandValue {
            score,
            category: HandCategory::FullHouse,
            best_cards: *cards,
        };
    }

    // Couleur (flush)
    if is_flush {
        let ranks: Vec<u8> = cards.iter().map(|c| c.rank.value()).collect();
        let mut sorted = ranks;
        sorted.sort_by(|a, b| b.cmp(a));
        let score = HandValue::encode(HandCategory::Flush, &sorted);
        return HandValue {
            score,
            category: HandCategory::Flush,
            best_cards: *cards,
        };
    }

    // Quinte
    if let Some(high) = straight_high {
        let score = HandValue::encode(HandCategory::Straight, &[high]);
        return HandValue {
            score,
            category: HandCategory::Straight,
            best_cards: *cards,
        };
    }

    // Brelan
    if !trips.is_empty() {
        let t = trips[0];
        let kickers: Vec<u8> = singles.iter().take(2).copied().collect();
        let mut ranks = vec![t];
        ranks.extend(kickers);
        let score = HandValue::encode(HandCategory::ThreeOfAKind, &ranks);
        return HandValue {
            score,
            category: HandCategory::ThreeOfAKind,
            best_cards: *cards,
        };
    }

    // Double paire
    if pairs.len() >= 2 {
        let p1 = pairs[0];
        let p2 = pairs[1];
        let kicker = singles.first().copied().unwrap_or(0);
        let score = HandValue::encode(HandCategory::TwoPair, &[p1, p2, kicker]);
        return HandValue {
            score,
            category: HandCategory::TwoPair,
            best_cards: *cards,
        };
    }

    // Paire
    if !pairs.is_empty() {
        let p = pairs[0];
        let kickers: Vec<u8> = singles.iter().take(3).copied().collect();
        let mut ranks = vec![p];
        ranks.extend(kickers);
        let score = HandValue::encode(HandCategory::Pair, &ranks);
        return HandValue {
            score,
            category: HandCategory::Pair,
            best_cards: *cards,
        };
    }

    // Carte haute
    let mut ranks: Vec<u8> = cards.iter().map(|c| c.rank.value()).collect();
    ranks.sort_by(|a, b| b.cmp(a));
    let score = HandValue::encode(HandCategory::HighCard, &ranks);
    HandValue {
        score,
        category: HandCategory::HighCard,
        best_cards: *cards,
    }
}

/// Évaluer une main de 5 à 7 cartes.
/// Retourne la meilleure combinaison de 5 cartes.
pub fn evaluate_hand(cards: &[Card]) -> HandValue {
    assert!(cards.len() >= 5, "Il faut au moins 5 cartes");
    assert!(cards.len() <= 7, "Maximum 7 cartes");

    if cards.len() == 5 {
        let arr: &[Card; 5] = cards.try_into().unwrap();
        return evaluate_5(arr);
    }

    // Pour 6 ou 7 cartes, tester toutes les combinaisons de 5
    cards
        .iter()
        .combinations(5)
        .map(|combo| {
            let arr: [Card; 5] = [
                *combo[0],
                *combo[1],
                *combo[2],
                *combo[3],
                *combo[4],
            ];
            evaluate_5(&arr)
        })
        .max_by_key(|hv| hv.score)
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(rank: Rank, suit: Suit) -> Card {
        Card::new(rank, suit)
    }

    #[test]
    fn test_high_card() {
        let hand = vec![
            c(Rank::Ace, Suit::Spades),
            c(Rank::King, Suit::Hearts),
            c(Rank::Queen, Suit::Clubs),
            c(Rank::Jack, Suit::Diamonds),
            c(Rank::Nine, Suit::Spades),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::HighCard);
    }

    #[test]
    fn test_pair() {
        let hand = vec![
            c(Rank::Ace, Suit::Spades),
            c(Rank::Ace, Suit::Hearts),
            c(Rank::King, Suit::Clubs),
            c(Rank::Queen, Suit::Diamonds),
            c(Rank::Jack, Suit::Spades),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::Pair);
    }

    #[test]
    fn test_two_pair() {
        let hand = vec![
            c(Rank::Ace, Suit::Spades),
            c(Rank::Ace, Suit::Hearts),
            c(Rank::King, Suit::Clubs),
            c(Rank::King, Suit::Diamonds),
            c(Rank::Queen, Suit::Spades),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::TwoPair);
    }

    #[test]
    fn test_three_of_a_kind() {
        let hand = vec![
            c(Rank::Ace, Suit::Spades),
            c(Rank::Ace, Suit::Hearts),
            c(Rank::Ace, Suit::Clubs),
            c(Rank::King, Suit::Diamonds),
            c(Rank::Queen, Suit::Spades),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::ThreeOfAKind);
    }

    #[test]
    fn test_straight() {
        let hand = vec![
            c(Rank::Ten, Suit::Spades),
            c(Rank::Jack, Suit::Hearts),
            c(Rank::Queen, Suit::Clubs),
            c(Rank::King, Suit::Diamonds),
            c(Rank::Ace, Suit::Spades),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::Straight);
    }

    #[test]
    fn test_wheel_straight() {
        // A-2-3-4-5 = quinte (wheel)
        let hand = vec![
            c(Rank::Ace, Suit::Spades),
            c(Rank::Two, Suit::Hearts),
            c(Rank::Three, Suit::Clubs),
            c(Rank::Four, Suit::Diamonds),
            c(Rank::Five, Suit::Spades),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::Straight);
    }

    #[test]
    fn test_flush() {
        let hand = vec![
            c(Rank::Ace, Suit::Spades),
            c(Rank::Jack, Suit::Spades),
            c(Rank::Eight, Suit::Spades),
            c(Rank::Five, Suit::Spades),
            c(Rank::Two, Suit::Spades),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::Flush);
    }

    #[test]
    fn test_full_house() {
        let hand = vec![
            c(Rank::Ace, Suit::Spades),
            c(Rank::Ace, Suit::Hearts),
            c(Rank::Ace, Suit::Clubs),
            c(Rank::King, Suit::Diamonds),
            c(Rank::King, Suit::Spades),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::FullHouse);
    }

    #[test]
    fn test_four_of_a_kind() {
        let hand = vec![
            c(Rank::Ace, Suit::Spades),
            c(Rank::Ace, Suit::Hearts),
            c(Rank::Ace, Suit::Clubs),
            c(Rank::Ace, Suit::Diamonds),
            c(Rank::King, Suit::Spades),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::FourOfAKind);
    }

    #[test]
    fn test_straight_flush() {
        let hand = vec![
            c(Rank::Ten, Suit::Spades),
            c(Rank::Jack, Suit::Spades),
            c(Rank::Queen, Suit::Spades),
            c(Rank::King, Suit::Spades),
            c(Rank::Ace, Suit::Spades),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::StraightFlush);
    }

    #[test]
    fn test_seven_cards_picks_best() {
        // 7 cartes : devrait trouver la paire d'As
        let hand = vec![
            c(Rank::Ace, Suit::Spades),
            c(Rank::Ace, Suit::Hearts),
            c(Rank::King, Suit::Clubs),
            c(Rank::Queen, Suit::Diamonds),
            c(Rank::Jack, Suit::Spades),
            c(Rank::Nine, Suit::Hearts),
            c(Rank::Two, Suit::Clubs),
        ];
        let hv = evaluate_hand(&hand);
        assert_eq!(hv.category, HandCategory::Pair);
    }

    #[test]
    fn test_comparing_hands() {
        let pair_aces = vec![
            c(Rank::Ace, Suit::Spades),
            c(Rank::Ace, Suit::Hearts),
            c(Rank::King, Suit::Clubs),
            c(Rank::Queen, Suit::Diamonds),
            c(Rank::Jack, Suit::Spades),
        ];
        let pair_kings = vec![
            c(Rank::King, Suit::Spades),
            c(Rank::King, Suit::Hearts),
            c(Rank::Ace, Suit::Clubs),
            c(Rank::Queen, Suit::Diamonds),
            c(Rank::Jack, Suit::Spades),
        ];
        let hv1 = evaluate_hand(&pair_aces);
        let hv2 = evaluate_hand(&pair_kings);
        assert!(hv1.score > hv2.score);
    }
}

//! Gestion du deck de 52 cartes.

use rand::seq::SliceRandom;
use rand::thread_rng;

use super::card::{Card, Rank, Suit};

/// Un deck de 52 cartes.
#[derive(Debug, Clone)]
pub struct Deck {
    pub cards: Vec<Card>,
}

impl Deck {
    /// Créer un deck complet et ordonné.
    pub fn new() -> Self {
        let mut cards = Vec::with_capacity(52);
        for suit in Suit::ALL {
            for rank in Rank::ALL {
                cards.push(Card::new(rank, suit));
            }
        }
        Deck { cards }
    }

    /// Créer un deck à partir d'un bitmask u64 (52 bits utilisés).
    /// Bit i à 1 = carte d'id i présente dans le deck.
    pub fn from_mask(mask: u64) -> Self {
        let mut cards = Vec::new();
        for id in 0..52u8 {
            if mask & (1u64 << id) != 0 {
                cards.push(Card::from_id(id));
            }
        }
        Deck { cards }
    }

    /// Convertir le deck en bitmask u64.
    pub fn to_mask(&self) -> u64 {
        self.cards.iter().fold(0u64, |acc, c| acc | (1u64 << c.id()))
    }

    /// Mélanger le deck.
    pub fn shuffle(&mut self) {
        self.cards.shuffle(&mut thread_rng());
    }

    /// Retirer les cartes données du deck.
    pub fn remove_cards(&mut self, cards: &[Card]) {
        self.cards.retain(|c| !cards.contains(c));
    }

    /// Nombre de cartes restantes.
    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }
}

impl Default for Deck {
    fn default() -> Self {
        Self::new()
    }
}

/// Masque de toutes les cartes (52 bits à 1).
pub const FULL_DECK_MASK: u64 = (1u64 << 52) - 1;

/// Convertir un slice de cartes en bitmask.
pub fn cards_to_mask(cards: &[Card]) -> u64 {
    cards.iter().fold(0u64, |acc, c| acc | (1u64 << c.id()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deck_new() {
        let deck = Deck::new();
        assert_eq!(deck.len(), 52);
    }

    #[test]
    fn test_mask_roundtrip() {
        let deck = Deck::new();
        let mask = deck.to_mask();
        assert_eq!(mask, FULL_DECK_MASK);
        let deck2 = Deck::from_mask(mask);
        assert_eq!(deck2.len(), 52);
    }

    #[test]
    fn test_remove_cards() {
        let mut deck = Deck::new();
        let card = Card::new(Rank::Ace, Suit::Spades);
        deck.remove_cards(&[card]);
        assert_eq!(deck.len(), 51);
        assert!(!deck.cards.contains(&card));
    }
}

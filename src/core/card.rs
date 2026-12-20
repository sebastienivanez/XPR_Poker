//! Représentation des cartes de poker.

use std::fmt;

/// Couleur (suit) d'une carte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suit {
    Clubs = 0,
    Diamonds = 1,
    Hearts = 2,
    Spades = 3,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];

    pub fn as_char(&self) -> char {
        match self {
            Suit::Clubs => 'c',
            Suit::Diamonds => 'd',
            Suit::Hearts => 'h',
            Suit::Spades => 's',
        }
    }

    pub fn as_symbol(&self) -> &'static str {
        match self {
            Suit::Clubs => "♣",
            Suit::Diamonds => "♦",
            Suit::Hearts => "♥",
            Suit::Spades => "♠",
        }
    }

    pub fn color(&self) -> CardColor {
        match self {
            Suit::Clubs | Suit::Spades => CardColor::Black,
            Suit::Diamonds | Suit::Hearts => CardColor::Red,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardColor {
    Red,
    Black,
}

/// Rang d'une carte (2 à As).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rank {
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    Seven = 7,
    Eight = 8,
    Nine = 9,
    Ten = 10,
    Jack = 11,
    Queen = 12,
    King = 13,
    Ace = 14,
}

impl Rank {
    pub const ALL: [Rank; 13] = [
        Rank::Two, Rank::Three, Rank::Four, Rank::Five, Rank::Six, Rank::Seven,
        Rank::Eight, Rank::Nine, Rank::Ten, Rank::Jack, Rank::Queen, Rank::King, Rank::Ace,
    ];

    pub fn as_char(&self) -> char {
        match self {
            Rank::Two => '2',
            Rank::Three => '3',
            Rank::Four => '4',
            Rank::Five => '5',
            Rank::Six => '6',
            Rank::Seven => '7',
            Rank::Eight => '8',
            Rank::Nine => '9',
            Rank::Ten => 'T',
            Rank::Jack => 'J',
            Rank::Queen => 'Q',
            Rank::King => 'K',
            Rank::Ace => 'A',
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Rank::Two => "2",
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "10",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
        }
    }

    /// Valeur numérique pour les comparaisons (2-14).
    pub fn value(&self) -> u8 {
        *self as u8
    }
}

/// Une carte = rang + couleur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}

impl Card {
    pub const fn new(rank: Rank, suit: Suit) -> Self {
        Card { rank, suit }
    }

    /// Identifiant unique 0-51 pour indexation rapide.
    pub fn id(&self) -> u8 {
        (self.suit as u8) * 13 + (self.rank.value() - 2)
    }

    /// Reconstruire une carte depuis son id (0-51).
    pub fn from_id(id: u8) -> Self {
        let suit = Suit::ALL[(id / 13) as usize];
        let rank = Rank::ALL[(id % 13) as usize];
        Card { rank, suit }
    }

    /// Parser une chaîne comme "As", "Td", "2c", "Kh".
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.len() < 2 {
            return None;
        }
        let (rank_str, suit_str) = s.split_at(s.len() - 1);
        let rank = match rank_str.to_ascii_lowercase().as_str() {
            "2" => Rank::Two,
            "3" => Rank::Three,
            "4" => Rank::Four,
            "5" => Rank::Five,
            "6" => Rank::Six,
            "7" => Rank::Seven,
            "8" => Rank::Eight,
            "9" => Rank::Nine,
            "t" | "10" => Rank::Ten,
            "j" => Rank::Jack,
            "q" => Rank::Queen,
            "k" => Rank::King,
            "a" => Rank::Ace,
            _ => return None,
        };
        let suit = match suit_str.to_ascii_lowercase().as_str() {
            "c" | "♣" => Suit::Clubs,
            "d" | "♦" => Suit::Diamonds,
            "h" | "♥" => Suit::Hearts,
            "s" | "♠" => Suit::Spades,
            _ => return None,
        };
        Some(Card { rank, suit })
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.rank.as_char(), self.suit.as_char())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_card_id_roundtrip() {
        for id in 0..52u8 {
            let card = Card::from_id(id);
            assert_eq!(card.id(), id);
        }
    }

    #[test]
    fn test_parse() {
        assert_eq!(Card::parse("As"), Some(Card::new(Rank::Ace, Suit::Spades)));
        assert_eq!(Card::parse("Td"), Some(Card::new(Rank::Ten, Suit::Diamonds)));
        assert_eq!(Card::parse("2c"), Some(Card::new(Rank::Two, Suit::Clubs)));
        assert_eq!(Card::parse("Kh"), Some(Card::new(Rank::King, Suit::Hearts)));
        assert_eq!(Card::parse("XX"), None);
    }
}

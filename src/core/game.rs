//! État du jeu : joueurs, board, street.

use super::card::Card;
use super::equity::{calculate_equity, current_street, CalcMode, EquityResult, Street};

/// Un joueur avec ses 2 cartes (peuvent être saisies séparément).
#[derive(Debug, Clone)]
pub struct Player {
    pub name: String,
    pub hole_cards: [Option<Card>; 2],
}

impl Player {
    pub fn new(name: &str) -> Self {
        Player {
            name: name.to_string(),
            hole_cards: [None, None],
        }
    }

    pub fn set_card(&mut self, index: usize, card: Card) {
        if index < 2 {
            self.hole_cards[index] = Some(card);
        }
    }

    pub fn clear_cards(&mut self) {
        self.hole_cards = [None, None];
    }

    /// Retourne les 2 cartes si les deux sont saisies.
    pub fn cards(&self) -> Option<[Card; 2]> {
        match (&self.hole_cards[0], &self.hole_cards[1]) {
            (Some(c1), Some(c2)) => Some([*c1, *c2]),
            _ => None,
        }
    }

    pub fn has_all_cards(&self) -> bool {
        self.hole_cards[0].is_some() && self.hole_cards[1].is_some()
    }

    pub fn has_any_card(&self) -> bool {
        self.hole_cards[0].is_some() || self.hole_cards[1].is_some()
    }
}

/// État complet d'une main de poker heads-up.
#[derive(Debug, Clone)]
pub struct GameState {
    pub player1: Player,
    pub player2: Player,
    pub board: Vec<Card>,
    pub calc_mode: CalcMode,
}

impl GameState {
    pub fn new() -> Self {
        GameState {
            player1: Player::new("Joueur 1"),
            player2: Player::new("Joueur 2"),
            board: Vec::with_capacity(5),
            calc_mode: CalcMode::Classic,
        }
    }

    /// Street actuelle basée sur le board.
    pub fn street(&self) -> Street {
        current_street(&self.board)
    }

    /// Ajouter une carte au board (max 5).
    pub fn add_board_card(&mut self, card: Card) -> Result<(), String> {
        if self.board.len() >= 5 {
            return Err("Le board est déjà complet (5 cartes)".to_string());
        }
        if self.is_card_used(card) {
            return Err(format!("La carte {} est déjà utilisée", card));
        }
        self.board.push(card);
        Ok(())
    }

    /// Remplacer une carte du board à un index donné.
    pub fn set_board_card(&mut self, index: usize, card: Card) -> Result<(), String> {
        if index >= 5 {
            return Err("Index de board invalide".to_string());
        }
        if self.is_card_used_except(card, Some(index)) {
            return Err(format!("La carte {} est déjà utilisée", card));
        }
        if index < self.board.len() {
            self.board[index] = card;
        } else if index == self.board.len() {
            self.board.push(card);
        } else {
            return Err("Remplissez les cartes du board dans l'ordre".to_string());
        }
        Ok(())
    }

    /// Retirer la dernière carte du board.
    pub fn undo_board_card(&mut self) -> Option<Card> {
        self.board.pop()
    }

    /// Réinitialiser le board.
    pub fn clear_board(&mut self) {
        self.board.clear();
    }

    /// Vérifier si une carte est déjà utilisée (hole cards ou board).
    pub fn is_card_used(&self, card: Card) -> bool {
        self.is_card_used_except(card, None)
    }

    /// Vérifier si une carte est utilisée, en excluant un index de board.
    fn is_card_used_except(&self, card: Card, except_board_idx: Option<usize>) -> bool {
        for (i, c) in self.player1.hole_cards.iter().enumerate() {
            if let Some(hc) = c {
                if *hc == card {
                    return true;
                }
            }
            let _ = i;
        }
        for c in self.player2.hole_cards.iter() {
            if let Some(hc) = c {
                if *hc == card {
                    return true;
                }
            }
        }
        for (i, c) in self.board.iter().enumerate() {
            if Some(i) != except_board_idx && *c == card {
                return true;
            }
        }
        false
    }

    /// Vérifier si le calcul d'equity est possible.
    pub fn can_calculate(&self) -> bool {
        self.player1.has_all_cards() && self.player2.has_all_cards()
    }

    /// Calculer l'equity actuelle avec le mode configuré.
    pub fn calculate_equity(&self) -> Option<EquityResult> {
        if !self.can_calculate() {
            return None;
        }
        let p1 = self.player1.cards()?;
        let p2 = self.player2.cards()?;
        Some(calculate_equity(&p1, &p2, &self.board, self.calc_mode))
    }

    /// Réinitialiser complètement la main.
    pub fn reset(&mut self) {
        self.player1.clear_cards();
        self.player2.clear_cards();
        self.board.clear();
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

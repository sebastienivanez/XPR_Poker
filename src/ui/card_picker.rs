//! Widget de sélection de carte.

use egui::{Color32, RichText, Ui};

use crate::core::card::{Card, CardColor, Rank, Suit};

/// Couleur de fond d'une carte selon sa couleur (rouge/noir).
fn card_bg_color(card: &Card) -> Color32 {
    match card.suit.color() {
        CardColor::Red => Color32::from_rgb(200, 50, 50),
        CardColor::Black => Color32::from_rgb(40, 40, 40),
    }
}

/// Afficher une carte sous forme de bouton cliquable.
/// Retourne true si la carte a été cliquée.
pub fn card_button(ui: &mut Ui, card: &Card, enabled: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(38.0, 50.0),
        egui::Sense::click(),
    );

    if ui.is_rect_visible(rect) {
        let bg = if enabled {
            card_bg_color(card)
        } else {
            Color32::from_rgb(80, 80, 80)
        };
        let text_color = if enabled {
            Color32::WHITE
        } else {
            Color32::from_rgb(120, 120, 120)
        };

        // Fond de la carte
        ui.painter().rect_filled(rect, 4.0, bg);

        // Rang en haut
        ui.painter().text(
            rect.left_top() + egui::vec2(4.0, 2.0),
            egui::Align2::LEFT_TOP,
            card.rank.as_str(),
            egui::FontId::proportional(13.0),
            text_color,
        );

        // Symbole de couleur au centre
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            card.suit.as_symbol(),
            egui::FontId::proportional(18.0),
            text_color,
        );
    }

    let response = response.on_hover_text(format!("{}", card));
    if !enabled {
        response.clone().on_hover_text("Carte déjà utilisée");
    }

    response.clicked() && enabled
}

/// Grille de sélection de cartes compactée sur 2 colonnes (13 rangs).
/// Colonne gauche : A K Q J 10 9 8 — Colonne droite : 7 6 5 4 3 2.
/// Retourne la carte sélectionnée si l'utilisateur clique.
pub fn card_grid(ui: &mut Ui, is_card_disabled: &dyn Fn(&Card) -> bool) -> Option<Card> {
    let mut selected = None;

    // Rangs du plus haut au plus bas : A, K, Q, J, 10, 9, 8, 7, 6, 5, 4, 3, 2
    let ranks: Vec<Rank> = Rank::ALL.iter().rev().copied().collect();
    let (left_ranks, right_ranks) = ranks.split_at(7);

    ui.horizontal(|ui| {
        // Colonne gauche : A → 8
        ui.vertical(|ui| {
            for rank in left_ranks {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(rank.as_str()).monospace().size(12.0));
                    for suit in Suit::ALL {
                        let card = Card::new(*rank, suit);
                        let disabled = is_card_disabled(&card);
                        if card_button(ui, &card, !disabled) {
                            selected = Some(card);
                        }
                    }
                });
            }
        });

        ui.add_space(24.0);

        // Colonne droite : 7 → 2
        ui.vertical(|ui| {
            for rank in right_ranks {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(rank.as_str()).monospace().size(12.0));
                    for suit in Suit::ALL {
                        let card = Card::new(*rank, suit);
                        let disabled = is_card_disabled(&card);
                        if card_button(ui, &card, !disabled) {
                            selected = Some(card);
                        }
                    }
                });
            }
        });
    });

    selected
}

/// Afficher une petite carte (pour l'affichage des mains).
pub fn small_card(ui: &mut Ui, card: &Card) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(30.0, 42.0),
        egui::Sense::hover(),
    );

    if ui.is_rect_visible(rect) {
        let bg = card_bg_color(card);
        ui.painter().rect_filled(rect, 3.0, bg);

        ui.painter().text(
            rect.left_top() + egui::vec2(3.0, 1.0),
            egui::Align2::LEFT_TOP,
            card.rank.as_str(),
            egui::FontId::proportional(11.0),
            Color32::WHITE,
        );

        ui.painter().text(
            rect.center() + egui::vec2(0.0, 4.0),
            egui::Align2::CENTER_CENTER,
            card.suit.as_symbol(),
            egui::FontId::proportional(14.0),
            Color32::WHITE,
        );
    }
}

/// Emplacement de carte vide (placeholder).
pub fn empty_card_slot(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(30.0, 42.0),
        egui::Sense::hover(),
    );

    if ui.is_rect_visible(rect) {
        ui.painter().rect_stroke(
            rect,
            3.0,
            egui::Stroke::new(1.0, Color32::from_rgb(100, 100, 100)),
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "?",
            egui::FontId::proportional(16.0),
            Color32::from_rgb(100, 100, 100),
        );
    }
}

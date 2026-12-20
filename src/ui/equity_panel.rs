//! Panneau d'affichage de l'equity.

use egui::{Color32, RichText, Ui};

use crate::core::equity::EquityResult;

/// Barre de progression colorée pour l'equity.
fn equity_bar(ui: &mut Ui, equity: f64, color: Color32, label: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(14.0));
        let bar_width = 200.0;
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(bar_width, 20.0),
            egui::Sense::hover(),
        );

        if ui.is_rect_visible(rect) {
            // Fond
            ui.painter().rect_filled(rect, 3.0, Color32::from_rgb(60, 60, 60));
            // Barre de progression
            let fill_width = bar_width * equity as f32;
            let fill_rect = egui::Rect::from_min_size(rect.min, egui::vec2(fill_width, rect.height()));
            ui.painter().rect_filled(fill_rect, 3.0, color);
            // Texte du pourcentage
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("{:.1}%", equity * 100.0),
                egui::FontId::proportional(12.0),
                Color32::WHITE,
            );
        }
    });
}

/// Afficher le panneau d'equity complet.
pub fn equity_panel(ui: &mut Ui, result: &EquityResult) {
    ui.group(|ui| {
        ui.vertical_centered(|ui| {
            ui.heading("ÉQUITY");
        });

        ui.add_space(8.0);

        // Barres d'equity
        equity_bar(ui, result.equity_player1, Color32::from_rgb(50, 150, 250), "Joueur 1");
        ui.add_space(4.0);
        equity_bar(ui, result.equity_player2, Color32::from_rgb(250, 150, 50), "Joueur 2");

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        // Détails
        ui.horizontal(|ui| {
            ui.label("Gains J1:");
            ui.label(RichText::new(format!("{}", result.wins_player1)).monospace());
        });
        ui.horizontal(|ui| {
            ui.label("Gains J2:");
            ui.label(RichText::new(format!("{}", result.wins_player2)).monospace());
        });
        ui.horizontal(|ui| {
            ui.label("Égalités:");
            ui.label(RichText::new(format!("{}", result.ties)).monospace());
        });
        ui.horizontal(|ui| {
            ui.label("Total boards:");
            ui.label(RichText::new(format!("{}", result.total_boards)).monospace());
        });
        ui.horizontal(|ui| {
            ui.label("Temps de calcul:");
            let time_str = if result.duration_ms >= 1000 {
                format!("{:.1} s", result.duration_ms as f64 / 1000.0)
            } else {
                format!("{} ms", result.duration_ms)
            };
            ui.label(RichText::new(time_str).monospace().color(Color32::YELLOW));
        });
    });
}

/// Message d'aide quand le calcul n'est pas possible.
pub fn equity_placeholder(ui: &mut Ui, message: &str) {
    ui.group(|ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(20.0);
            ui.label(RichText::new(message).italics().color(Color32::GRAY));
            ui.add_space(20.0);
        });
    });
}

//! XPR Poker — Calculateur d'equity Texas Hold'em.
//!
//! Application desktop de calcul d'equity par énumération exacte.

mod core;
mod ui;

use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

use eframe::egui::{self, Color32, RichText};

use core::card::Card;
use core::equity::{CalcMode, EquityResult};
use core::game::GameState;
use ui::card_picker::{card_grid, empty_card_slot, small_card};
use ui::equity_panel::{equity_panel, equity_placeholder};

/// Message envoyé du thread de calcul vers l'UI.
enum CalcMessage {
    Result(EquityResult),
}

/// Emplacement actuellement sélectionné pour la saisie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SelectionTarget {
    Player1Card1,
    Player1Card2,
    Player2Card1,
    Player2Card2,
    BoardCard(usize),
}

struct PokerApp {
    game: GameState,
    selection_target: Option<SelectionTarget>,
    equity_result: Option<EquityResult>,
    status_message: String,
    calculating: bool,
    calc_tx: Sender<CalcMessage>,
    calc_rx: Receiver<CalcMessage>,
    first_frame: bool,
}

impl PokerApp {
    fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            game: GameState::new(),
            selection_target: None,
            equity_result: None,
            status_message: String::new(),
            calculating: false,
            calc_tx: tx,
            calc_rx: rx,
            first_frame: true,
        }
    }

    fn set_card_at_target(&mut self, card: Card) {
        if self.game.is_card_used(card) {
            self.status_message = format!("La carte {} est déjà utilisée", card);
            return;
        }

        match self.selection_target {
            Some(SelectionTarget::Player1Card1) => {
                self.game.player1.set_card(0, card);
            }
            Some(SelectionTarget::Player1Card2) => {
                self.game.player1.set_card(1, card);
            }
            Some(SelectionTarget::Player2Card1) => {
                self.game.player2.set_card(0, card);
            }
            Some(SelectionTarget::Player2Card2) => {
                self.game.player2.set_card(1, card);
            }
            Some(SelectionTarget::BoardCard(idx)) => {
                if let Err(e) = self.game.set_board_card(idx, card) {
                    self.status_message = e;
                    return;
                }
            }
            None => {
                self.status_message = "Sélectionnez d'abord un emplacement".to_string();
                return;
            }
        }

        // Vérifier que les deux cartes d'un joueur ne sont pas identiques
        if let Some(target) = self.selection_target {
            let player = match target {
                SelectionTarget::Player1Card1 | SelectionTarget::Player1Card2 => &self.game.player1,
                SelectionTarget::Player2Card1 | SelectionTarget::Player2Card2 => &self.game.player2,
                _ => {
                    self.status_message = String::new();
                    self.selection_target = None;
                    self.recalculate();
                    return;
                }
            };
            if let (Some(c1), Some(c2)) = (&player.hole_cards[0], &player.hole_cards[1]) {
                if c1 == c2 {
                    self.status_message = "Les deux cartes doivent être différentes".to_string();
                    return;
                }
            }
        }

        self.status_message = String::new();
        self.selection_target = None;
        self.recalculate();
    }

    /// Lancer le calcul d'equity dans un thread séparé.
    fn recalculate(&mut self) {
        if !self.game.can_calculate() {
            self.equity_result = None;
            self.calculating = false;
            return;
        }

        let p1 = self.game.player1.cards().unwrap();
        let p2 = self.game.player2.cards().unwrap();
        let board: Vec<Card> = self.game.board.clone();
        let mode = self.game.calc_mode;
        let tx = self.calc_tx.clone();

        self.calculating = true;
        self.equity_result = None;

        thread::spawn(move || {
            let result = core::equity::calculate_equity(&p1, &p2, &board, mode);
            let _ = tx.send(CalcMessage::Result(result));
        });
    }

    /// Vérifier si un résultat de calcul est arrivé.
    fn poll_calc_result(&mut self) {
        if let Ok(CalcMessage::Result(result)) = self.calc_rx.try_recv() {
            self.equity_result = Some(result);
            self.calculating = false;
        }
    }

    /// Dessiner un emplacement de carte cliquable.
    fn card_slot(
        &mut self,
        ui: &mut egui::Ui,
        target: SelectionTarget,
        card: Option<Card>,
        label: &str,
    ) {
        ui.vertical(|ui| {
            ui.label(RichText::new(label).size(11.0));
            let is_selected = self.selection_target == Some(target);

            ui.horizontal(|ui| {
                if let Some(c) = card {
                    small_card(ui, &c);
                } else {
                    empty_card_slot(ui);
                }

                let btn_text = if is_selected { "●" } else { " " };
                let response = ui.add(
                    egui::Button::new(btn_text)
                        .fill(if is_selected {
                            Color32::from_rgb(80, 80, 160)
                        } else {
                            Color32::from_rgb(50, 50, 50)
                        })
                        .min_size(egui::vec2(20.0, 42.0)),
                );
                if response.clicked() {
                    self.selection_target = Some(target);
                    self.status_message = String::new();
                }
            });
        });
    }
}

impl eframe::App for PokerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Forcer la maximisation au premier frame (with_maximized du builder
        // est écrasé par inner_size dans certains environnements DPI).
        if self.first_frame {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            self.first_frame = false;
        }

        // Vérifier les résultats de calcul en arrière-plan
        self.poll_calc_result();

        // Repaint continu si un calcul est en cours
        if self.calculating {
            ctx.request_repaint();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // Titre
            ui.vertical_centered(|ui| {
                ui.heading(RichText::new("XPR POKER").size(24.0));
                ui.label(RichText::new("Calculateur d'Equity Texas Hold'em").italics());
            });
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            ui.columns(3, |columns| {
                // === Colonne 1 : Joueurs ===
                columns[0].group(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("JOUEURS");
                    });
                    ui.add_space(8.0);

                    // Joueur 1
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Joueur 1").strong());
                            if ui.small_button("✕").clicked() {
                                self.game.player1.clear_cards();
                                self.recalculate();
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let c1 = self.game.player1.hole_cards[0];
                            let c2 = self.game.player1.hole_cards[1];
                            self.card_slot(ui, SelectionTarget::Player1Card1, c1, "Carte 1");
                            ui.add_space(4.0);
                            self.card_slot(ui, SelectionTarget::Player1Card2, c2, "Carte 2");
                        });
                    });

                    ui.add_space(8.0);

                    // Joueur 2
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Joueur 2").strong());
                            if ui.small_button("✕").clicked() {
                                self.game.player2.clear_cards();
                                self.recalculate();
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let c1 = self.game.player2.hole_cards[0];
                            let c2 = self.game.player2.hole_cards[1];
                            self.card_slot(ui, SelectionTarget::Player2Card1, c1, "Carte 1");
                            ui.add_space(4.0);
                            self.card_slot(ui, SelectionTarget::Player2Card2, c2, "Carte 2");
                        });
                    });
                });

                // === Colonne 2 : Board ===
                columns[1].group(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("BOARD");
                    });
                    ui.add_space(8.0);

                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(format!("Street: {}", self.game.street().as_str()))
                                .italics(),
                        );
                    });
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        for i in 0..5 {
                            let card = self.game.board.get(i).copied();
                            let label = match i {
                                0..=2 => format!("Flop {}", i + 1),
                                3 => "Turn".to_string(),
                                4 => "River".to_string(),
                                _ => unreachable!(),
                            };
                            self.card_slot(ui, SelectionTarget::BoardCard(i), card, &label);
                            if i < 4 {
                                ui.add_space(2.0);
                            }
                        }
                    });

                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        if ui.button("↶ Undo").clicked() {
                            self.game.undo_board_card();
                            self.recalculate();
                        }
                        if ui.button("Effacer board").clicked() {
                            self.game.clear_board();
                            self.recalculate();
                        }
                    });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);

                    // === Mode de calcul ===
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("Mode de calcul").strong());
                    });
                    ui.add_space(4.0);

                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(
                                self.game.calc_mode == CalcMode::Classic,
                                "Classique",
                            )
                            .clicked()
                        {
                            self.game.calc_mode = CalcMode::Classic;
                            self.recalculate();
                        }
                        if ui
                            .selectable_label(
                                self.game.calc_mode == CalcMode::Lookup,
                                "⚡ Lookup",
                            )
                            .clicked()
                        {
                            self.game.calc_mode = CalcMode::Lookup;
                            self.recalculate();
                        }
                    });
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(self.game.calc_mode.description())
                                .size(10.0)
                                .italics()
                                .color(Color32::GRAY),
                        );
                    });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);

                    ui.vertical_centered(|ui| {
                        if ui
                            .button(RichText::new("🔄 Nouvelle main").size(16.0))
                            .clicked()
                        {
                            self.game.reset();
                            self.equity_result = None;
                            self.selection_target = None;
                            self.status_message = String::new();
                            self.calculating = false;
                        }
                    });
                });

                // === Colonne 3 : Equity ===
                columns[2].group(|ui| {
                    if self.calculating {
                        ui.vertical_centered(|ui| {
                            ui.add_space(30.0);
                            ui.spinner();
                            ui.add_space(10.0);
                            ui.label(RichText::new("Calcul en cours...").italics());
                            ui.label(
                                RichText::new("(pré-flop: ~20 sec)")
                                    .size(11.0)
                                    .color(Color32::GRAY),
                            );
                        });
                    } else if let Some(result) = &self.equity_result {
                        equity_panel(ui, result);
                    } else {
                        let msg = if !self.game.player1.has_all_cards()
                            || !self.game.player2.has_all_cards()
                        {
                            "Sélectionnez les cartes\ndes deux joueurs"
                        } else {
                            "En attente..."
                        };
                        equity_placeholder(ui, msg);
                    }
                });
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            // === Grille de sélection de cartes ===
            if self.selection_target.is_some() {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Sélectionnez une carte:").strong());
                        if ui.small_button("Annuler").clicked() {
                            self.selection_target = None;
                        }
                    });
                    ui.add_space(4.0);

                    let game = &self.game;
                    let selected = card_grid(ui, &|card| game.is_card_used(*card));
                    if let Some(card) = selected {
                        self.set_card_at_target(card);
                    }
                });
            } else {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(
                            "👆 Cliquez sur un emplacement ci-dessus pour choisir une carte",
                        )
                        .italics()
                        .color(Color32::GRAY),
                    );
                });
            }

            if !self.status_message.is_empty() {
                ui.add_space(8.0);
                ui.colored_label(Color32::RED, &self.status_message);
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_maximized(true)
            .with_title("XPR Poker — Calculateur d'Equity"),
        ..Default::default()
    };

    eframe::run_native(
        "XPR Poker",
        options,
        Box::new(|_cc| Box::new(PokerApp::new())),
    )
}

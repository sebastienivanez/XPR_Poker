# XPR Poker

Calculateur d'equity Texas Hold'em par **énumération exacte**.

![Language: Rust](https://img.shields.io/badge/Language-Rust-orange.svg)
![GUI: egui](https://img.shields.io/badge/GUI-egui-blue.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)

## Fonctionnalités

- **Heads-up** (2 joueurs) — extensible à plus d'adversaires
- **Énumération exacte** : parcourt tous les boards possibles, pas de simulation Monte Carlo
- **Toutes les streets** : pré-flop, flop, turn, river
- **Calcul en arrière-plan** : l'interface ne freeze pas pendant les calculs
- **Interface graphique native** (egui) — un seul `.exe`, zéro dépendance

## Performance

Deux modes de calcul sélectionnables dans l'interface :

| Street | Combinaisons | Classique | ⚡ Lookup + Rayon |
|--------|-------------|-----------|-------------------|
| Pré-flop | C(48,5) = 1 712 304 | ~19 sec | **~0,8 sec** (×24) |
| Flop | C(45,2) = 990 | instantané | instantané |
| Turn | C(44,1) = 44 | instantané | instantané |
| River | 1 | instantané | instantané |

### Mode « Classique »
Évaluation algorithmique de chaque main (7 cartes → 21 combinaisons de 5 évaluées une par une).

### Mode « ⚡ Lookup »
- **Table de lookup** : les C(52,5) = 2 598 960 mains de 5 cartes sont pré-calculées au premier lancement (~10 Mo en mémoire), indexées par *combination ranking* (combinadic) → évaluation en O(1)
- **Bitmasks** : les mains sont représentées en `u64` (52 bits)
- **Rayon** : énumération des boards parallélisée sur tous les cœurs CPU

Les deux modes énumèrent tous les boards possibles → résultats **strictement identiques** (vérifié par tests).

## Utilisation

1. Lance `xpr_poker.exe`
2. Clique sur un emplacement (carte joueur 1, joueur 2, ou board)
3. Choisis une carte dans la grille
4. L'equity se calcule automatiquement dès que les 4 hole cards sont saisies
5. Ajoute le flop, la turn, la river pour affiner le calcul

### Raccourcis

- `✕` : effacer les cartes d'un joueur
- `↶ Undo` : retirer la dernière carte du board
- `Effacer board` : réinitialiser le board
- `🔄 Nouvelle main` : tout réinitialiser

## Build

```bash
# Prérequis : Rust + MSVC Build Tools
cargo build --release
# L'exe est dans target/release/xpr_poker.exe
```

## Tests

```bash
cargo test              # Tests rapides
cargo test --release    # Inclut le test pré-flop complet (~20 sec)
```

## Structure

```
src/
├── main.rs              # Point d'entrée + UI egui
├── core/
│   ├── card.rs          # Card, Rank, Suit
│   ├── deck.rs          # Deck, bitmasks
│   ├── hand.rs          # Évaluateur de mains (5-7 cartes)
│   ├── lookup.rs        # Table de lookup + combination ranking
│   ├── equity.rs        # Calcul d'equity (2 modes : classic / lookup)
│   └── game.rs          # État du jeu
└── ui/
    ├── card_picker.rs   # Widget de sélection de cartes
    └── equity_panel.rs  # Affichage des résultats
```

## Algorithme

### Évaluateur de mains

Le score d'une main est encodé dans un `u64` :
```
[category:4bits][rank1:4bits][rank2:4bits]...[rank5:4bits]
```

Catégories (par force croissante) : carte haute < paire < double paire < brelan < quinte < couleur < full < carré < quinte flush.

Pour une main de 7 cartes, on évalue les C(7,5) = 21 combinaisons de 5 cartes et on garde la meilleure.

### Calcul d'equity

```
equity = (gains + 0.5 × égalités) / total_boards
```

Énumération exhaustive de tous les boards possibles avec `itertools::combinations`.

## Licence

MIT

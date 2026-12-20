//! Table de lookup pour l'évaluation rapide des mains.
//!
//! Utilise le "combination ranking" (combinadic) pour mapper chaque
//! combinaison de 5 cartes vers un index unique dans [0, C(52,5)).
//! Une table pré-calculée permet une évaluation en O(1).

use once_cell::sync::Lazy;

use super::card::{Card, Rank, Suit};
use super::hand::{evaluate_5, HandCategory};

/// C(52,5) = 2 598 960 combinaisons possibles de 5 cartes.
pub const NUM_5_CARD_HANDS: usize = 2_598_960;

// ============================================================================
// Coefficients binomiaux pré-calculés : C(n, k) pour n = 0..=52, k = 0..=5
// ============================================================================

const fn compute_binomials() -> [[u32; 6]; 53] {
    let mut table = [[0u32; 6]; 53];
    let mut n = 0;
    while n <= 52 {
        table[n][0] = 1;
        let mut k = 1;
        while k <= 5 && k <= n {
            table[n][k] = table[n - 1][k - 1] + table[n - 1][k];
            k += 1;
        }
        n += 1;
    }
    table
}

static BINOMIAL: [[u32; 6]; 53] = compute_binomials();

// ============================================================================
// Combination ranking (combinadic)
// ============================================================================

/// Calculer le rang unique d'une combinaison de 5 cartes.
/// Les ids doivent être triés par ordre croissant (c0 < c1 < c2 < c3 < c4).
///
/// Formule : rank = C(c0,1) + C(c1,2) + C(c2,3) + C(c3,4) + C(c4,5)
#[inline]
pub fn rank_5(c: [u8; 5]) -> usize {
    (BINOMIAL[c[0] as usize][1]
        + BINOMIAL[c[1] as usize][2]
        + BINOMIAL[c[2] as usize][3]
        + BINOMIAL[c[3] as usize][4]
        + BINOMIAL[c[4] as usize][5]) as usize
}

/// Calculer le rang unique d'une combinaison de 2 cartes (c0 < c1).
#[inline]
pub fn rank_2(c: [u8; 2]) -> usize {
    (BINOMIAL[c[0] as usize][1] + BINOMIAL[c[1] as usize][2]) as usize
}

/// Calculer le rang unique d'une combinaison de 3 cartes (c0 < c1 < c2).
#[inline]
pub fn rank_3(c: [u8; 3]) -> usize {
    (BINOMIAL[c[0] as usize][1]
        + BINOMIAL[c[1] as usize][2]
        + BINOMIAL[c[2] as usize][3]) as usize
}

/// Calculer le rang unique d'une combinaison de 4 cartes.
#[inline]
pub fn rank_4(c: [u8; 4]) -> usize {
    (BINOMIAL[c[0] as usize][1]
        + BINOMIAL[c[1] as usize][2]
        + BINOMIAL[c[2] as usize][3]
        + BINOMIAL[c[3] as usize][4]) as usize
}

// ============================================================================
// Score compact sur u32
// ============================================================================

/// Encoder un score sur 32 bits :
/// [category:4][r1:4][r2:4][r3:4][r4:4][r5:4] (24 bits utilisés)
#[inline]
pub fn encode_score_u32(category: HandCategory, ranks: &[u8]) -> u32 {
    let mut score = (category as u32) << 20;
    for (i, &r) in ranks.iter().take(5).enumerate() {
        score |= (r as u32) << (16 - i * 4);
    }
    score
}

/// Décoder la catégorie depuis un score u32.
#[inline]
pub fn decode_category(score: u32) -> HandCategory {
    match (score >> 20) & 0xF {
        0 => HandCategory::HighCard,
        1 => HandCategory::Pair,
        2 => HandCategory::TwoPair,
        3 => HandCategory::ThreeOfAKind,
        4 => HandCategory::Straight,
        5 => HandCategory::Flush,
        6 => HandCategory::FullHouse,
        7 => HandCategory::FourOfAKind,
        8 => HandCategory::StraightFlush,
        _ => HandCategory::HighCard,
    }
}

// ============================================================================
// Conversion u64 (ancien format) <-> u32 (nouveau format compact)
// ============================================================================

/// Convertir un ancien score u64 vers le nouveau format u32.
pub fn compact_score(score: u64) -> u32 {
    let category = ((score >> 60) & 0xF) as u8;
    let mut ranks = [0u8; 5];
    for i in 0..5 {
        ranks[i] = ((score >> (56 - i * 4)) & 0xF) as u8;
    }
    let cat = match category {
        0 => HandCategory::HighCard,
        1 => HandCategory::Pair,
        2 => HandCategory::TwoPair,
        3 => HandCategory::ThreeOfAKind,
        4 => HandCategory::Straight,
        5 => HandCategory::Flush,
        6 => HandCategory::FullHouse,
        7 => HandCategory::FourOfAKind,
        8 => HandCategory::StraightFlush,
        _ => HandCategory::HighCard,
    };
    encode_score_u32(cat, &ranks)
}

// ============================================================================
// Table de lookup globale (initialisée au premier accès)
// ============================================================================

/// Magic bytes identifiant le fichier de cache (et sa version de format).
const CACHE_MAGIC: &[u8; 8] = b"XPRLKUP1";

/// Taille attendue du fichier de cache : magic + C(52,5) u32 little-endian.
const CACHE_FILE_SIZE: usize = 8 + NUM_5_CARD_HANDS * 4;

/// Chemin du fichier de cache, à côté de l'exécutable.
fn cache_file_path() -> std::path::PathBuf {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    exe_dir.join("lookup_table.bin")
}

/// Essayer de charger la table depuis le fichier de cache.
/// Retourne None si le fichier est absent, invalide ou corrompu.
fn load_table_from_disk() -> Option<Vec<u32>> {
    let path = cache_file_path();
    let bytes = std::fs::read(&path).ok()?;

    if bytes.len() != CACHE_FILE_SIZE {
        return None;
    }
    if &bytes[..8] != CACHE_MAGIC {
        return None;
    }

    let mut table = Vec::with_capacity(NUM_5_CARD_HANDS);
    for chunk in bytes[8..].chunks_exact(4) {
        table.push(u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    Some(table)
}

/// Sauvegarder la table dans le fichier de cache.
fn save_table_to_disk(table: &[u32]) {
    let path = cache_file_path();
    let mut bytes = Vec::with_capacity(CACHE_FILE_SIZE);
    bytes.extend_from_slice(CACHE_MAGIC);
    for score in table {
        bytes.extend_from_slice(&score.to_le_bytes());
    }
    let _ = std::fs::write(&path, bytes);
}

/// Construire la table en énumérant toutes les combinaisons de 5 cartes.
fn build_table() -> Vec<u32> {
    let mut table = vec![0u32; NUM_5_CARD_HANDS];

    // Énumérer toutes les combinaisons de 5 cartes parmi 52
    // en 5 boucles imbriquées (plus rapide que itertools ici)
    for c0 in 0..48u8 {
        for c1 in (c0 + 1)..49u8 {
            for c2 in (c1 + 1)..50u8 {
                for c3 in (c2 + 1)..51u8 {
                    for c4 in (c3 + 1)..52u8 {
                        let ids = [c0, c1, c2, c3, c4];
                        let rank = rank_5(ids);

                        // Convertir les ids en cartes pour l'évaluation
                        let cards: [Card; 5] = [
                            Card::from_id(c0),
                            Card::from_id(c1),
                            Card::from_id(c2),
                            Card::from_id(c3),
                            Card::from_id(c4),
                        ];

                        let hv = evaluate_5(&cards);
                        table[rank] = compact_score(hv.score);
                    }
                }
            }
        }
    }

    table
}

/// Table de lookup : rang de combinaison de 5 cartes → score u32.
///
/// Chargée depuis le fichier `lookup_table.bin` (à côté de l'exe) si présent,
/// sinon construite puis sauvegardée (~2-5 sec, une seule fois).
/// Taille en mémoire : 2 598 960 entrées × 4 octets ≈ 10 Mo.
pub static LOOKUP_TABLE: Lazy<Vec<u32>> = Lazy::new(|| {
    if let Some(table) = load_table_from_disk() {
        return table;
    }
    let table = build_table();
    save_table_to_disk(&table);
    table
});

// ============================================================================
// Évaluation rapide via la table de lookup
// ============================================================================

/// Évaluer une main de 5 cartes (ids triés) en O(1) via la table.
#[inline]
pub fn eval_5_fast(ids: [u8; 5]) -> u32 {
    LOOKUP_TABLE[rank_5(ids)]
}

/// Évaluer une main de 6 cartes (bitmask u64) en testant les 6 combinaisons de 5.
#[inline]
pub fn eval_6_fast(mask: u64) -> u32 {
    let ids = mask_to_ids(mask);
    debug_assert_eq!(ids.len(), 6);

    let mut best = 0u32;
    // 6 combinaisons : on retire chaque carte tour à tour
    for skip in 0..6 {
        let mut combo = [0u8; 5];
        let mut idx = 0;
        for (i, &id) in ids.iter().enumerate() {
            if i != skip {
                combo[idx] = id;
                idx += 1;
            }
        }
        let score = eval_5_fast(combo);
        if score > best {
            best = score;
        }
    }
    best
}

/// Évaluer une main de 7 cartes (bitmask u64) en testant les 21 combinaisons de 5.
#[inline]
pub fn eval_7_fast(mask: u64) -> u32 {
    let ids = mask_to_ids(mask);
    debug_assert_eq!(ids.len(), 7);

    let mut best = 0u32;
    // 21 combinaisons de 5 parmi 7
    for a in 0..3 {
        for b in (a + 1)..4 {
            for c in (b + 1)..5 {
                for d in (c + 1)..6 {
                    for e in (d + 1)..7 {
                        let combo = [ids[a], ids[b], ids[c], ids[d], ids[e]];
                        let score = eval_5_fast(combo);
                        if score > best {
                            best = score;
                        }
                    }
                }
            }
        }
    }
    best
}

/// Extraire les ids de cartes (triés) depuis un bitmask.
#[inline]
pub fn mask_to_ids(mask: u64) -> Vec<u8> {
    let mut ids = Vec::with_capacity(7);
    for id in 0..52u8 {
        if mask & (1u64 << id) != 0 {
            ids.push(id);
        }
    }
    ids
}

/// Extraire les ids de cartes dans un slice (triés).
/// Retourne le nombre de cartes trouvées.
#[inline]
pub fn mask_to_ids_array(mask: u64, out: &mut [u8]) -> usize {
    let mut count = 0;
    for id in 0..52u8 {
        if mask & (1u64 << id) != 0 {
            if count < out.len() {
                out[count] = id;
            }
            count += 1;
        }
    }
    count
}

/// Évaluer une main de 7 cartes directement depuis les ids (sans allocation).
#[inline]
pub fn eval_7_ids(ids: &[u8; 7]) -> u32 {
    let mut best = 0u32;
    for a in 0..3 {
        for b in (a + 1)..4 {
            for c in (b + 1)..5 {
                for d in (c + 1)..6 {
                    for e in (d + 1)..7 {
                        let combo = [ids[a], ids[b], ids[c], ids[d], ids[e]];
                        let score = eval_5_fast(combo);
                        if score > best {
                            best = score;
                        }
                    }
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binomial() {
        assert_eq!(BINOMIAL[52][5], 2_598_960);
        assert_eq!(BINOMIAL[48][5], 1_712_304);
        assert_eq!(BINOMIAL[45][2], 990);
        assert_eq!(BINOMIAL[44][1], 44);
    }

    #[test]
    fn test_rank_5_unique() {
        // Deux combinaisons différentes doivent avoir des rangs différents
        let r1 = rank_5([0, 1, 2, 3, 4]);
        let r2 = rank_5([0, 1, 2, 3, 5]);
        let r3 = rank_5([47, 48, 49, 50, 51]);
        assert_ne!(r1, r2);
        assert_ne!(r2, r3);
        assert!(r3 < NUM_5_CARD_HANDS);
    }

    #[test]
    fn test_rank_5_bounds() {
        // Première combinaison
        assert_eq!(rank_5([0, 1, 2, 3, 4]), 0);
        // Dernière combinaison
        let last = rank_5([47, 48, 49, 50, 51]);
        assert_eq!(last, NUM_5_CARD_HANDS - 1);
    }

    #[test]
    fn test_lookup_table_consistency() {
        // Vérifier que la table donne le même résultat que l'évaluation directe
        let cards = [
            Card::new(Rank::Ace, Suit::Spades),
            Card::new(Rank::Ace, Suit::Hearts),
            Card::new(Rank::King, Suit::Spades),
            Card::new(Rank::King, Suit::Hearts),
            Card::new(Rank::Queen, Suit::Spades),
        ];
        let ids: Vec<u8> = cards.iter().map(|c| c.id()).collect();
        let mut sorted_ids = [0u8; 5];
        sorted_ids.copy_from_slice(&ids);
        sorted_ids.sort();

        let direct = evaluate_5(&cards);
        let via_table = eval_5_fast(sorted_ids);

        assert_eq!(compact_score(direct.score), via_table);
    }

    #[test]
    fn test_eval_7_fast() {
        // Paire d'As avec 3 kickers
        let cards = [
            Card::new(Rank::Ace, Suit::Spades),
            Card::new(Rank::Ace, Suit::Hearts),
            Card::new(Rank::King, Suit::Clubs),
            Card::new(Rank::Queen, Suit::Diamonds),
            Card::new(Rank::Jack, Suit::Spades),
            Card::new(Rank::Nine, Suit::Hearts),
            Card::new(Rank::Two, Suit::Clubs),
        ];
        let mask: u64 = cards.iter().fold(0, |acc, c| acc | (1u64 << c.id()));
        let score = eval_7_fast(mask);
        let category = decode_category(score);
        assert_eq!(category, HandCategory::Pair);
    }
}

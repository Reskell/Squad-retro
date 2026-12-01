//! Le carnet de progression d'un jeu coop : « on en est au temple du vent ».
//! Chaque note est un petit fichier à part, rangé dans le dossier partagé de
//! la bande (celui de la synchronisation) : deux notes écrites en même temps
//! sur deux PC ne s'écrasent jamais, la synchronisation les réunit.

use crate::bibliotheque::simplifier;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub quand_ms: u64,
    pub auteur: String,
    pub texte: String,
}

/// Le dossier du carnet d'un jeu dans le dossier partagé.
pub fn dossier(partage: &Path, titre: &str) -> PathBuf {
    let cle: String = simplifier(titre)
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    partage.join("carnets").join(cle.trim_matches('-'))
}

/// Ajoute une note.
pub fn ecrire(partage: &Path, titre: &str, note: &Note) -> Result<(), String> {
    let texte = note.texte.trim();
    if texte.is_empty() || texte.chars().count() > 500 {
        return Err("Une note fait entre 1 et 500 caractères.".into());
    }
    let d = dossier(partage, titre);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let auteur: String = note
        .auteur
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(24)
        .collect();
    let nom = format!(
        "{}-{}.json",
        note.quand_ms,
        if auteur.is_empty() {
            "anonyme".into()
        } else {
            auteur
        }
    );
    let n = Note {
        texte: texte.to_string(),
        ..note.clone()
    };
    fs::write(d.join(nom), serde_json::to_vec(&n).unwrap_or_default()).map_err(|e| e.to_string())
}

/// Toutes les notes d'un jeu, la plus récente d'abord.
pub fn lire(partage: &Path, titre: &str) -> Vec<Note> {
    let mut l: Vec<Note> = fs::read_dir(dossier(partage, titre))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| serde_json::from_slice(&fs::read(e.path()).ok()?).ok())
        .collect();
    l.sort_by_key(|n| std::cmp::Reverse(n.quand_ms));
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deux_notes_ne_s_ecrasent_pas() {
        let d = tempfile::tempdir().unwrap();
        let n = |q, a: &str, t: &str| Note {
            quand_ms: q,
            auteur: a.into(),
            texte: t.into(),
        };
        ecrire(
            d.path(),
            "Zelda: The Wind Waker",
            &n(1, "Jerem", "Tour du dieu"),
        )
        .unwrap();
        ecrire(
            d.path(),
            "zelda the wind waker",
            &n(2, "Flo", "Temple du vent"),
        )
        .unwrap();
        let l = lire(d.path(), "Zelda: The Wind Waker");
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].texte, "Temple du vent");
        assert!(ecrire(d.path(), "x", &n(3, "a", "  ")).is_err());
    }
}

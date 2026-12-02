//! Les points de reprise : les sauvegardes d'état de RetroArch (« save
//! states »), avec la capture d'écran prise au même moment.
//!
//! RetroArch range, dans le dossier des sauvegardes, pour une ROM
//! `Zelda.sfc` :
//! - `Zelda.state` (emplacement 0), `Zelda.state1` … `Zelda.state9`,
//! - `Zelda.state.auto` (écrit en quittant, rechargé tout seul au lancement),
//! - et pour chacun, la capture `….png` à côté (savestate_thumbnail_enable).
//!
//! Reprendre depuis un emplacement : l'option `-e N` de RetroArch.

use crate::consoles::{Console, Moteur};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Un point de reprise trouvé sur le disque.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PointDeReprise {
    /// L'emplacement (0 à 9), ou None pour la reprise automatique.
    pub emplacement: Option<u8>,
    pub fichier: PathBuf,
    /// La capture d'écran, si RetroArch l'a écrite.
    pub image: Option<PathBuf>,
    /// Dernière écriture, en millisecondes depuis 1970.
    pub quand_ms: u64,
}

/// Les consoles dont on sait lister les points de reprise.
pub fn possible(console: Console) -> bool {
    matches!(console.moteur(), Moteur::Retroarch { .. })
}

/// Ce que le suffixe après le nom de la ROM dit de l'emplacement.
fn emplacement(suffixe: &str) -> Option<Option<u8>> {
    match suffixe {
        ".state" => Some(Some(0)),
        ".state.auto" => Some(None),
        _ => {
            let n = suffixe.strip_prefix(".state")?;
            match n.parse::<u8>() {
                Ok(n) if (1..=9).contains(&n) => Some(Some(n)),
                _ => None,
            }
        }
    }
}

/// Les points de reprise d'une ROM, du plus récent au plus ancien.
pub fn lister(dossier_sauvegardes: &Path, rom: &Path) -> Vec<PointDeReprise> {
    let Some(base) = rom.file_stem().and_then(|s| s.to_str()) else { return Vec::new() };
    let Ok(entrees) = std::fs::read_dir(dossier_sauvegardes) else { return Vec::new() };
    let mut points: Vec<PointDeReprise> = entrees
        .flatten()
        .filter_map(|e| {
            let nom = e.file_name().into_string().ok()?;
            let suffixe = nom.strip_prefix(base)?;
            let emplacement = emplacement(suffixe)?;
            let meta = e.metadata().ok().filter(|m| m.is_file())?;
            let quand_ms = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64;
            let image = dossier_sauvegardes.join(format!("{nom}.png"));
            Some(PointDeReprise { emplacement, fichier: e.path(), image: image.is_file().then_some(image), quand_ms })
        })
        .collect();
    points.sort_by_key(|p| std::cmp::Reverse(p.quand_ms));
    points
}

/// Les arguments à ajouter à RetroArch pour démarrer sur un emplacement.
pub fn arguments(emplacement: u8) -> Vec<String> {
    vec!["-e".into(), emplacement.min(9).to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suffixes_reconnus() {
        assert_eq!(emplacement(".state"), Some(Some(0)));
        assert_eq!(emplacement(".state3"), Some(Some(3)));
        assert_eq!(emplacement(".state.auto"), Some(None));
        assert_eq!(emplacement(".state10"), None);
        assert_eq!(emplacement(".state.png"), None);
        assert_eq!(emplacement(".srm"), None);
    }

    #[test]
    fn liste_avec_captures_sans_confondre_les_jeux() {
        let d = tempfile::tempdir().unwrap();
        let ecrire = |n: &str| std::fs::write(d.path().join(n), b"x").unwrap();
        ecrire("Zelda.state");
        ecrire("Zelda.state.png");
        ecrire("Zelda.state2");
        ecrire("Zelda.state.auto");
        ecrire("Zelda.state.auto.png");
        ecrire("Zelda.srm");
        ecrire("Zelda 2.state");
        let l = lister(d.path(), Path::new("/jeux/snes/Zelda.sfc"));
        assert_eq!(l.len(), 3);
        let auto = l.iter().find(|p| p.emplacement.is_none()).unwrap();
        assert!(auto.image.is_some());
        let deux = l.iter().find(|p| p.emplacement == Some(2)).unwrap();
        assert!(deux.image.is_none());
        assert!(lister(Path::new("/nulle/part"), Path::new("Zelda.sfc")).is_empty());
    }

    #[test]
    fn arguments_retroarch() {
        assert_eq!(arguments(3), ["-e", "3"]);
        assert_eq!(arguments(42), ["-e", "9"]);
    }
}

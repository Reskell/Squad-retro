//! La sauvegarde voyageuse (option « partage de sauvegarde ») : la
//! sauvegarde d'un jeu coop passe d'un hôte à l'autre par le dossier
//! partagé de la bande. On reprend chez Flo ce qu'on a commencé chez soi.
//! Avant de lancer, on récupère la plus récente ; après la partie, on dépose
//! la sienne. Le plus récent gagne, rien n'est supprimé.

use crate::bibliotheque::simplifier;
use crate::consoles::{Console, Moteur};
use crate::emplacements::Emplacements;
use crate::synchro;
use std::fs;
use std::path::{Path, PathBuf};

/// Ce qui compose la sauvegarde d'un jeu, chez soi. Vide quand la console
/// range toutes ses sauvegardes ensemble (carte mémoire GameCube, Cemu).
pub fn elements(
    console: Console,
    rom: &Path,
    ou: &Emplacements,
    id_disque: Option<&str>,
) -> Vec<PathBuf> {
    let stem = rom
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    match console.moteur() {
        Moteur::Retroarch { .. } => {
            let dossier = ou.sauvegardes().join(console.dossier());
            fs::read_dir(&dossier)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.file_stem().is_some_and(|s| s.to_string_lossy() == stem))
                .chain(std::iter::once(dossier.join(format!("{stem}.srm"))))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect()
        }
        Moteur::Dolphin if console == Console::Wii => match id_disque {
            Some(id) if id.len() >= 4 => {
                let hex: String = id.bytes().take(4).map(|o| format!("{o:02x}")).collect();
                vec![ou
                    .dossier_dolphin()
                    .join("Wii/title/00010000")
                    .join(hex)
                    .join("data")]
            }
            _ => Vec::new(),
        },
        Moteur::MelonDs => vec![rom.with_extension("sav")],
        _ => Vec::new(),
    }
}

/// Synchronise la sauvegarde d'un jeu avec le dossier partagé.
pub fn synchroniser(
    titre: &str,
    elements: &[PathBuf],
    partage: &Path,
) -> Result<synchro::Bilan, String> {
    if elements.is_empty() {
        return Err(
            "Pour cette console, les sauvegardes ne se partagent pas encore jeu par jeu.".into(),
        );
    }
    let cle: String = simplifier(titre)
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    let distant = partage.join("voyage").join(cle.trim_matches('-'));
    let mut bilan = synchro::Bilan::default();
    for e in elements {
        let nom = e.file_name().ok_or("Nom invalide.")?;
        let d = distant.join(nom);
        if e.is_dir() || d.is_dir() {
            let b = synchro::synchroniser(e, &d).map_err(|x| x.to_string())?;
            bilan.envoyes += b.envoyes;
            bilan.recus += b.recus;
            continue;
        }
        let date = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
        let plus = |x: std::time::SystemTime, y: std::time::SystemTime| {
            x.duration_since(y)
                .map(|d| d.as_secs() > 2)
                .unwrap_or(false)
        };
        match (date(e), date(&d)) {
            (Some(_), None) => {
                synchro::copier_fichier(e, &d).map_err(|x| x.to_string())?;
                bilan.envoyes += 1;
            }
            (None, Some(_)) => {
                synchro::copier_fichier(&d, e).map_err(|x| x.to_string())?;
                bilan.recus += 1;
            }
            (Some(a), Some(b)) if plus(a, b) => {
                synchro::copier_fichier(e, &d).map_err(|x| x.to_string())?;
                bilan.envoyes += 1;
            }
            (Some(a), Some(b)) if plus(b, a) => {
                synchro::copier_fichier(&d, e).map_err(|x| x.to_string())?;
                bilan.recus += 1;
            }
            _ => {}
        }
    }
    Ok(bilan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_sauvegarde_passe_d_un_pc_a_l_autre() {
        let d = tempfile::tempdir().unwrap();
        let partage = d.path().join("nas");
        let (moi, flo) = (
            Emplacements::geres(&d.path().join("moi")),
            Emplacements::geres(&d.path().join("flo")),
        );
        let rom = Path::new("/jeux/snes/Secret of Mana.sfc");
        let mes = elements(Console::Snes, rom, &moi, None);
        fs::create_dir_all(moi.sauvegardes().join("snes")).unwrap();
        fs::write(
            moi.sauvegardes().join("snes/Secret of Mana.srm"),
            b"chapitre 3",
        )
        .unwrap();
        assert_eq!(
            synchroniser("Secret of Mana", &mes, &partage)
                .unwrap()
                .envoyes,
            1
        );
        let siennes = elements(Console::Snes, rom, &flo, None);
        assert_eq!(
            synchroniser("Secret of Mana", &siennes, &partage)
                .unwrap()
                .recus,
            1
        );
        assert_eq!(
            fs::read(flo.sauvegardes().join("snes/Secret of Mana.srm")).unwrap(),
            b"chapitre 3"
        );
        assert!(synchroniser("x", &[], &partage).is_err());
    }
}

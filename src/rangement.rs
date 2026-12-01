//! Le rangement automatique : on glisse des fichiers de jeux n'importe où,
//! le moteur reconnaît la console (extension, puis en-tête du fichier quand
//! l'extension est partagée, comme .iso ou .rvz) et les range dans le bon
//! sous-dossier de la bibliothèque. Les fichiers liés suivent : les pistes
//! d'un .cue ou d'un .gdi partent avec lui.

use crate::consoles::Console;
use serde::Serialize;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Ce que le moteur pense d'un fichier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reconnu {
    pub chemin: PathBuf,
    /// La console reconnue ; None si le fichier n'est pas un jeu connu.
    pub console: Option<Console>,
    /// Les consoles possibles quand on ne peut pas trancher (un .chd).
    pub possibles: Vec<Console>,
}

fn lire(chemin: &Path, debut: u64, taille: usize) -> Option<Vec<u8>> {
    let mut f = File::open(chemin).ok()?;
    f.seek(SeekFrom::Start(debut)).ok()?;
    let mut b = vec![0; taille];
    f.read_exact(&mut b).ok()?;
    Some(b)
}

const MAGIE_GC: [u8; 4] = [0xC2, 0x33, 0x9F, 0x3D];
const MAGIE_WII: [u8; 4] = [0x5D, 0x1C, 0x9E, 0xA3];

/// GameCube ou Wii d'après l'en-tête de disque situé à `debut`.
fn gc_ou_wii(chemin: &Path, debut: u64) -> Option<Console> {
    let e = lire(chemin, debut, 0x20)?;
    if e[0x18..0x1C] == MAGIE_WII {
        Some(Console::Wii)
    } else if e[0x1C..0x20] == MAGIE_GC {
        Some(Console::Gamecube)
    } else {
        None
    }
}

/// Une image .iso : GameCube, Wii, PSP ou PS2.
fn iso(chemin: &Path) -> Option<Console> {
    if let Some(c) = gc_ou_wii(chemin, 0) {
        return Some(c);
    }
    // Image ISO 9660 : l'identifiant du système est dans le descripteur.
    let d = lire(chemin, 0x8000, 0x28)?;
    if &d[1..6] != b"CD001" {
        return None;
    }
    let systeme = String::from_utf8_lossy(&d[8..40]);
    if systeme.contains("PSP GAME") {
        Some(Console::Psp)
    } else if systeme.contains("PLAYSTATION") {
        Some(Console::Ps2)
    } else {
        None
    }
}

/// Les fichiers référencés par un .cue (FILE "piste.bin" BINARY).
pub fn pistes_cue(cue: &Path) -> Vec<PathBuf> {
    let Ok(texte) = fs::read_to_string(cue) else {
        return Vec::new();
    };
    let dossier = cue.parent().unwrap_or(Path::new("."));
    texte
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            if !l.to_ascii_uppercase().starts_with("FILE") {
                return None;
            }
            let debut = l.find('"')? + 1;
            let fin = l[debut..].find('"')? + debut;
            Some(dossier.join(&l[debut..fin]))
        })
        .collect()
}

/// Les pistes d'un .gdi (Dreamcast) : « 1 0 4 2352 track01.bin 0 ».
pub fn pistes_gdi(gdi: &Path) -> Vec<PathBuf> {
    let Ok(texte) = fs::read_to_string(gdi) else {
        return Vec::new();
    };
    let dossier = gdi.parent().unwrap_or(Path::new("."));
    texte
        .lines()
        .skip(1)
        .filter_map(|l| {
            let champs: Vec<&str> = l.split_whitespace().collect();
            let nom = champs.get(4)?.trim_matches('"');
            Some(dossier.join(nom))
        })
        .collect()
}

/// Reconnaît la console d'un fichier.
pub fn reconnaitre(chemin: &Path) -> Reconnu {
    let ext = chemin
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let possibles: Vec<Console> = Console::TOUTES
        .iter()
        .copied()
        .filter(|c| c.extensions().contains(&ext.as_str()))
        .collect();
    let console = match possibles.len() {
        0 => None,
        1 => Some(possibles[0]),
        _ => match ext.as_str() {
            "iso" => iso(chemin),
            // L'en-tête du disque est recopié à 0x58 dans un .rvz.
            "rvz" => gc_ou_wii(chemin, 0x58),
            "cue" => {
                let saturne = pistes_cue(chemin)
                    .first()
                    .and_then(|p| lire(p, 0, 0x20))
                    .map(|b| b.windows(15).any(|w| w == b"SEGA SEGASATURN"))
                    .unwrap_or(false);
                Some(if saturne {
                    Console::Saturn
                } else {
                    Console::Ps1
                })
            }
            _ => None,
        },
    };
    Reconnu {
        chemin: chemin.to_path_buf(),
        console,
        possibles: if console.is_some() {
            Vec::new()
        } else {
            possibles
        },
    }
}

/// Le fichier et ceux qui vont avec (pistes d'un .cue ou d'un .gdi).
pub fn fichiers_lies(chemin: &Path) -> Vec<PathBuf> {
    let ext = chemin
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let mut l = vec![chemin.to_path_buf()];
    match ext.as_str() {
        "cue" => l.extend(pistes_cue(chemin)),
        "gdi" => l.extend(pistes_gdi(chemin)),
        _ => {}
    }
    l
}

/// Déplace un fichier, même d'un disque à l'autre.
fn deplacer(de: &Path, vers: &Path) -> io::Result<()> {
    if fs::rename(de, vers).is_ok() {
        return Ok(());
    }
    fs::copy(de, vers)?;
    fs::remove_file(de)
}

/// Range un jeu dans `racine/<console>/` et retourne son nouveau chemin.
/// Rien n'est écrasé : un fichier déjà présent arrête tout, avant le moindre
/// déplacement.
pub fn ranger(chemin: &Path, console: Console, racine: &Path) -> Result<PathBuf, String> {
    let dossier = racine.join(console.dossier());
    fs::create_dir_all(&dossier).map_err(|e| e.to_string())?;
    let lies = fichiers_lies(chemin);
    for f in &lies {
        let nom = f.file_name().ok_or("Nom de fichier invalide.")?;
        if !f.is_file() {
            return Err(format!("Il manque {} à côté du jeu.", f.display()));
        }
        if dossier.join(nom).exists() {
            return Err(format!(
                "{} est déjà dans ta bibliothèque.",
                nom.to_string_lossy()
            ));
        }
    }
    for f in &lies {
        let nom = f.file_name().ok_or("Nom de fichier invalide.")?;
        deplacer(f, &dossier.join(nom)).map_err(|e| e.to_string())?;
    }
    Ok(dossier.join(chemin.file_name().unwrap_or_default()))
}

/// Tous les jeux reconnaissables d'un dossier (et de ses sous-dossiers),
/// sans les pistes qui accompagnent un .cue ou un .gdi.
pub fn explorer(dossier: &Path) -> Vec<Reconnu> {
    let mut fichiers = Vec::new();
    let mut pile = vec![dossier.to_path_buf()];
    while let Some(d) = pile.pop() {
        let Ok(entrees) = fs::read_dir(&d) else {
            continue;
        };
        for e in entrees.flatten() {
            let p = e.path();
            if p.is_dir() {
                pile.push(p);
            } else {
                fichiers.push(p);
            }
        }
    }
    let pistes: Vec<PathBuf> = fichiers
        .iter()
        .filter(|f| {
            matches!(
                f.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_lowercase())
                    .as_deref(),
                Some("cue") | Some("gdi")
            )
        })
        .flat_map(|f| fichiers_lies(f).into_iter().skip(1))
        .collect();
    fichiers.sort();
    fichiers
        .iter()
        .filter(|f| !pistes.contains(f))
        .map(|f| reconnaitre(f))
        .filter(|r| r.console.is_some() || !r.possibles.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disque(dir: &Path, nom: &str, a: usize, magie: [u8; 4]) -> PathBuf {
        let mut b = vec![0u8; 0x100];
        b[a..a + 4].copy_from_slice(&magie);
        let p = dir.join(nom);
        fs::write(&p, b).unwrap();
        p
    }

    #[test]
    fn reconnait_gamecube_et_wii() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(
            reconnaitre(&disque(d.path(), "a.iso", 0x1C, MAGIE_GC)).console,
            Some(Console::Gamecube)
        );
        assert_eq!(
            reconnaitre(&disque(d.path(), "b.iso", 0x18, MAGIE_WII)).console,
            Some(Console::Wii)
        );
        assert_eq!(
            reconnaitre(&disque(d.path(), "c.rvz", 0x58 + 0x1C, MAGIE_GC)).console,
            Some(Console::Gamecube)
        );
        assert_eq!(
            reconnaitre(&d.path().join("x.wbfs")).console,
            Some(Console::Wii)
        );
        assert_eq!(
            reconnaitre(&d.path().join("x.gba")).console,
            Some(Console::Gba)
        );
        assert_eq!(reconnaitre(&d.path().join("x.txt")).console, None);
    }

    #[test]
    fn chd_reste_a_trancher() {
        let r = reconnaitre(Path::new("jeu.chd"));
        assert_eq!(r.console, None);
        assert!(r.possibles.contains(&Console::Ps1) && r.possibles.contains(&Console::Ps2));
    }

    #[test]
    fn range_un_cue_avec_ses_pistes() {
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("telechargements");
        fs::create_dir_all(&depot).unwrap();
        fs::write(depot.join("Jeu (Track 1).bin"), b"PS").unwrap();
        fs::write(
            depot.join("Jeu.cue"),
            "FILE \"Jeu (Track 1).bin\" BINARY\n  TRACK 01 MODE2/2352\n",
        )
        .unwrap();
        let r = reconnaitre(&depot.join("Jeu.cue"));
        assert_eq!(r.console, Some(Console::Ps1));
        assert_eq!(
            explorer(&depot).len(),
            1,
            "la piste ne compte pas comme un jeu"
        );
        let racine = d.path().join("jeux");
        let n = ranger(&depot.join("Jeu.cue"), Console::Ps1, &racine).unwrap();
        assert!(n.is_file());
        assert!(racine.join("ps1/Jeu (Track 1).bin").is_file());
        assert!(!depot.join("Jeu.cue").exists());
        // Deuxième fois : déjà là, rien ne bouge.
        fs::write(depot.join("Jeu.cue"), "x").unwrap();
        assert!(ranger(&depot.join("Jeu.cue"), Console::Ps1, &racine).is_err());
        assert!(depot.join("Jeu.cue").exists());
    }
}

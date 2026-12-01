//! L'import en un clic depuis ce que la personne utilisait avant :
//! RetroArch, Dolphin, EmuDeck. On retrouve ses jeux (sans les déplacer :
//! leurs dossiers s'ajoutent à la bibliothèque) et on recopie ses
//! sauvegardes là où SQUAD//RETRO les lit. Rien n'est supprimé ni écrasé
//! par plus ancien.
//!
//! Aussi : les sauvegardes des vraies consoles (carte mémoire GameCube
//! copiée par Swiss ou GCMM, sauvegarde Wii extraite par SaveGame Manager).

use crate::consoles::Console;
use crate::emplacements::Emplacements;
use crate::rangement;
use crate::synchro;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// D'où viennent les données.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Retroarch,
    Dolphin,
    Emudeck,
}

/// Un dossier de jeux d'une console.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DossierJeux {
    pub console: Console,
    pub chemin: PathBuf,
    pub jeux: usize,
}

/// Des sauvegardes à récupérer, et où elles iront.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sauvegardes {
    pub de: PathBuf,
    pub vers: PathBuf,
    pub fichiers: usize,
    /// Sauvegardes RetroArch : rangées une à une dans le dossier de la
    /// console du jeu qui porte le même nom (sinon dans `vers`).
    #[serde(default)]
    pub par_jeu: bool,
}

/// Ce que l'import a trouvé, avant de toucher à quoi que ce soit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trouvaille {
    pub source: Source,
    pub racine: PathBuf,
    pub dossiers: Vec<DossierJeux>,
    pub sauvegardes: Vec<Sauvegardes>,
}

fn compter(dossier: &Path) -> usize {
    let mut n = 0;
    let mut pile = vec![dossier.to_path_buf()];
    while let Some(d) = pile.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            if e.path().is_dir() {
                pile.push(e.path());
            } else {
                n += 1;
            }
        }
    }
    n
}

/// Regroupe des fichiers de jeux par (console, dossier parent).
fn grouper(jeux: impl IntoIterator<Item = PathBuf>) -> Vec<DossierJeux> {
    let mut g: BTreeMap<(String, PathBuf), (Console, usize)> = BTreeMap::new();
    for j in jeux {
        if let (Some(c), Some(parent)) = (rangement::reconnaitre(&j).console, j.parent()) {
            g.entry((c.dossier().to_string(), parent.to_path_buf()))
                .or_insert((c, 0))
                .1 += 1;
        }
    }
    g.into_iter()
        .map(|((_, chemin), (console, jeux))| DossierJeux {
            console,
            chemin,
            jeux,
        })
        .collect()
}

fn ajouter_sauvegardes(l: &mut Vec<Sauvegardes>, de: PathBuf, vers: PathBuf) {
    if de.is_dir() {
        let fichiers = compter(&de);
        if fichiers > 0 {
            let par_jeu = vers.ends_with(IMPORTEES);
            l.push(Sauvegardes {
                de,
                vers,
                fichiers,
                par_jeu,
            });
        }
    }
}

/// Où vont les sauvegardes RetroArch dont on ne retrouve pas le jeu.
const IMPORTEES: &str = "importees-retroarch";

/// Lit une valeur de retroarch.cfg (`cle = "valeur"`).
fn valeur_cfg(texte: &str, cle: &str) -> Option<String> {
    texte.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == cle).then(|| v.trim().trim_matches('"').to_string())
    })
}

/// RetroArch : `cfg` est son retroarch.cfg. Un chemin qui commence par « : »
/// est relatif au dossier de RetroArch.
pub fn retroarch(cfg: &Path, ou: &Emplacements) -> Option<Trouvaille> {
    let texte = fs::read_to_string(cfg).ok()?;
    let dossier = cfg.parent()?.to_path_buf();
    let resoudre = |v: String| -> Option<PathBuf> {
        if v.is_empty() || v == "default" {
            None
        } else if let Some(r) = v.strip_prefix(':') {
            Some(dossier.join(r.trim_start_matches(['/', '\\'])))
        } else {
            Some(PathBuf::from(v))
        }
    };
    let listes = valeur_cfg(&texte, "playlist_directory")
        .and_then(resoudre)
        .unwrap_or(dossier.join("playlists"));
    let mut jeux = Vec::new();
    for e in fs::read_dir(&listes).into_iter().flatten().flatten() {
        if e.path().extension().is_some_and(|x| x == "lpl") {
            let Ok(t) = fs::read_to_string(e.path()) else {
                continue;
            };
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) else {
                continue;
            };
            for item in v["items"].as_array().into_iter().flatten() {
                if let Some(p) = item["path"].as_str() {
                    // « jeu.zip#jeu.nes » : seul l'archive existe sur le disque.
                    let p = PathBuf::from(p.split('#').next().unwrap_or(p));
                    if p.is_file() {
                        jeux.push(p);
                    }
                }
            }
        }
    }
    let mut sauvegardes = Vec::new();
    let saves = valeur_cfg(&texte, "savefile_directory")
        .and_then(resoudre)
        .unwrap_or(dossier.join("saves"));
    ajouter_sauvegardes(
        &mut sauvegardes,
        saves.clone(),
        ou.sauvegardes().join(IMPORTEES),
    );
    let etats = valeur_cfg(&texte, "savestate_directory")
        .and_then(resoudre)
        .unwrap_or(dossier.join("states"));
    if etats != saves {
        ajouter_sauvegardes(&mut sauvegardes, etats, ou.sauvegardes().join(IMPORTEES));
    }
    Some(Trouvaille {
        source: Source::Retroarch,
        racine: dossier,
        dossiers: grouper(jeux),
        sauvegardes,
    })
}

/// Dolphin : `user` est son dossier User (Documents/Dolphin Emulator…).
pub fn dolphin(user: &Path, ou: &Emplacements) -> Option<Trouvaille> {
    let ini = fs::read_to_string(user.join("Config").join("Dolphin.ini")).ok()?;
    let mut jeux = Vec::new();
    for l in ini.lines() {
        let Some((k, v)) = l.split_once('=') else {
            continue;
        };
        let k = k.trim();
        if k.starts_with("ISOPath") && k != "ISOPaths" {
            for e in fs::read_dir(v.trim()).into_iter().flatten().flatten() {
                jeux.push(e.path());
            }
        }
    }
    let mut sauvegardes = Vec::new();
    ajouter_sauvegardes(
        &mut sauvegardes,
        user.join("GC"),
        ou.dossier_dolphin().join("GC"),
    );
    ajouter_sauvegardes(
        &mut sauvegardes,
        user.join("Wii").join("title"),
        ou.dossier_dolphin().join("Wii").join("title"),
    );
    Some(Trouvaille {
        source: Source::Dolphin,
        racine: user.to_path_buf(),
        dossiers: grouper(jeux),
        sauvegardes,
    })
}

/// Les noms de dossiers d'EmuDeck (ES-DE) vers nos consoles.
fn console_emudeck(nom: &str) -> Option<Console> {
    Some(match nom {
        "nes" | "famicom" => Console::Nes,
        "snes" | "sfc" => Console::Snes,
        "n64" => Console::N64,
        "psx" => Console::Ps1,
        "gc" | "gamecube" => Console::Gamecube,
        "wii" => Console::Wii,
        "wiiu" => Console::WiiU,
        "switch" => Console::Switch,
        "gb" | "gbc" => Console::Gb,
        "gba" => Console::Gba,
        "nds" => Console::Nds,
        "mastersystem" => Console::Mastersystem,
        "genesis" | "megadrive" => Console::Megadrive,
        "pcengine" | "tg16" => Console::Pcengine,
        "saturn" => Console::Saturn,
        "dreamcast" => Console::Dreamcast,
        "psp" => Console::Psp,
        "ps2" => Console::Ps2,
        "arcade" | "mame" | "fbneo" => Console::Arcade,
        _ => return None,
    })
}

/// EmuDeck : `emulation` est son dossier Emulation (roms, saves…).
pub fn emudeck(emulation: &Path, ou: &Emplacements) -> Option<Trouvaille> {
    let roms = emulation.join("roms");
    if !roms.is_dir() {
        return None;
    }
    let mut dossiers = Vec::new();
    for e in fs::read_dir(&roms).ok()?.flatten() {
        let nom = e.file_name().to_string_lossy().to_ascii_lowercase();
        if let Some(console) = console_emudeck(&nom) {
            let jeux = fs::read_dir(e.path())
                .into_iter()
                .flatten()
                .flatten()
                .filter(|f| {
                    console.accepte(&f.path()) || f.path().is_dir() && console == Console::WiiU
                })
                .count();
            if jeux > 0 {
                dossiers.push(DossierJeux {
                    console,
                    chemin: e.path(),
                    jeux,
                });
            }
        }
    }
    dossiers.sort_by(|a, b| a.chemin.cmp(&b.chemin));
    let saves = emulation.join("saves");
    let mut sauvegardes = Vec::new();
    ajouter_sauvegardes(
        &mut sauvegardes,
        saves.join("retroarch").join("saves"),
        ou.sauvegardes().join(IMPORTEES),
    );
    ajouter_sauvegardes(
        &mut sauvegardes,
        saves.join("retroarch").join("states"),
        ou.sauvegardes().join(IMPORTEES),
    );
    ajouter_sauvegardes(
        &mut sauvegardes,
        saves.join("dolphin").join("GC"),
        ou.dossier_dolphin().join("GC"),
    );
    ajouter_sauvegardes(
        &mut sauvegardes,
        saves.join("dolphin").join("Wii"),
        ou.dossier_dolphin().join("Wii"),
    );
    Some(Trouvaille {
        source: Source::Emudeck,
        racine: emulation.to_path_buf(),
        dossiers,
        sauvegardes,
    })
}

/// Les endroits habituels, à partir du dossier personnel.
pub fn chercher(maison: &Path, ou: &Emplacements) -> Vec<Trouvaille> {
    let appdata = maison.join("AppData").join("Roaming");
    let mut l = Vec::new();
    for cfg in [
        appdata.join("RetroArch").join("retroarch.cfg"),
        PathBuf::from(r"C:\RetroArch-Win64\retroarch.cfg"),
        maison
            .join(".config")
            .join("retroarch")
            .join("retroarch.cfg"),
    ] {
        if let Some(t) = retroarch(&cfg, ou) {
            l.push(t);
            break;
        }
    }
    for user in [
        maison.join("Documents").join("Dolphin Emulator"),
        appdata.join("Dolphin Emulator"),
        maison.join(".local").join("share").join("dolphin-emu"),
    ] {
        if let Some(t) = dolphin(&user, ou) {
            l.push(t);
            break;
        }
    }
    for em in [
        maison.join("Emulation"),
        PathBuf::from(r"C:\Emulation"),
        PathBuf::from(r"D:\Emulation"),
    ] {
        if let Some(t) = emudeck(&em, ou) {
            l.push(t);
            break;
        }
    }
    l
}

/// Recopie les sauvegardes trouvées. Retourne le nombre de fichiers copiés.
pub fn importer_sauvegardes(t: &Trouvaille) -> Result<usize, String> {
    // Nom de jeu (sans extension) → sa console, d'après les dossiers trouvés.
    let mut consoles: BTreeMap<String, Console> = BTreeMap::new();
    for d in &t.dossiers {
        for e in fs::read_dir(&d.chemin).into_iter().flatten().flatten() {
            if let Some(stem) = e.path().file_stem() {
                consoles.insert(stem.to_string_lossy().into_owned(), d.console);
            }
        }
    }
    let mut n = 0;
    for s in &t.sauvegardes {
        if !s.par_jeu {
            n += synchro::recevoir(&s.de, &s.vers).map_err(|e| e.to_string())?;
            continue;
        }
        let mut pile = vec![s.de.clone()];
        while let Some(d) = pile.pop() {
            for e in fs::read_dir(&d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    pile.push(p);
                    continue;
                }
                let Some(nom) = p.file_name() else { continue };
                // « Jeu.state1 », « Jeu.srm » : le nom du jeu est avant le premier point final.
                let stem = p
                    .file_stem()
                    .map(|x| x.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let dossier = match consoles.get(&stem) {
                    Some(c) => s.vers.parent().unwrap_or(&s.vers).join(c.dossier()),
                    None => s.vers.clone(),
                };
                let cible = dossier.join(nom);
                if !cible.exists() {
                    synchro::copier_fichier(&p, &cible).map_err(|e| e.to_string())?;
                    n += 1;
                }
            }
        }
    }
    Ok(n)
}

/// La région d'une carte mémoire GameCube, telle que Dolphin la nomme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
pub enum RegionCarte {
    EUR,
    USA,
    JAP,
}

/// Importe une sauvegarde d'une vraie console. Retourne ce qui a été fait.
/// - .raw / .mcp (carte entière, Swiss ou GCMM) : devient la carte A de
///   Dolphin ; l'ancienne est gardée à côté en .avant-import.
/// - .gci (une seule sauvegarde) : déposé dans le dossier des cartes de
///   Dolphin, à importer depuis son gestionnaire de cartes.
/// - dossier avec banner.bin (SaveGame Manager GX) : sauvegarde Wii, posée
///   dans la mémoire interne de Dolphin.
pub fn sauvegarde_console(
    chemin: &Path,
    region: RegionCarte,
    ou: &Emplacements,
) -> Result<String, String> {
    let gc = ou.dossier_dolphin().join("GC");
    let ext = chemin
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if chemin.is_dir() {
        if !chemin.join("banner.bin").is_file() {
            return Err(
                "Ce dossier n'est pas une sauvegarde Wii extraite (banner.bin manquant).".into(),
            );
        }
        let id = chemin.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if id.len() != 4 || !id.bytes().all(|o| o.is_ascii_alphanumeric()) {
            return Err(
                "Le dossier doit porter l'identifiant du jeu sur 4 caractères (ex. RMGP).".into(),
            );
        }
        let hex: String = id.bytes().map(|o| format!("{o:02x}")).collect();
        let vers = ou
            .dossier_dolphin()
            .join("Wii")
            .join("title")
            .join("00010000")
            .join(&hex)
            .join("data");
        let n = synchro::recevoir(chemin, &vers).map_err(|e| e.to_string())?;
        return Ok(format!("Sauvegarde Wii {id} importée ({n} fichiers)."));
    }
    match ext.as_str() {
        "raw" | "mcp" => {
            let taille = fs::metadata(chemin).map(|m| m.len()).unwrap_or(0);
            // Les cartes font de 59 à 2043 blocs de 8 Ko, plus 5 blocs système.
            if taille < 64 * 8192 || !taille.is_multiple_of(8192) {
                return Err("Ce fichier n'a pas la taille d'une carte mémoire GameCube.".into());
            }
            fs::create_dir_all(&gc).map_err(|e| e.to_string())?;
            let carte = gc.join(format!("MemoryCardA.{region:?}.raw"));
            if carte.exists() {
                fs::rename(&carte, carte.with_extension("raw.avant-import"))
                    .map_err(|e| e.to_string())?;
            }
            synchro::copier_fichier(chemin, &carte).map_err(|e| e.to_string())?;
            Ok("Carte mémoire importée : c'est maintenant la carte A de Dolphin (l'ancienne est gardée à côté).".into())
        }
        "gci" => {
            let dossier = gc.join(format!("{region:?}")).join("Card A");
            fs::create_dir_all(&dossier).map_err(|e| e.to_string())?;
            let nom = chemin.file_name().ok_or("Nom invalide.")?;
            synchro::copier_fichier(chemin, &dossier.join(nom)).map_err(|e| e.to_string())?;
            Ok("Sauvegarde déposée. Dans Dolphin : Outils > Gestionnaire de cartes mémoire > Importer, pour la mettre sur la carte A.".into())
        }
        _ => Err("Format non reconnu : .raw, .mcp, .gci, ou un dossier de sauvegarde Wii.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouve_retroarch_et_ses_sauvegardes() {
        let d = tempfile::tempdir().unwrap();
        let ra = d.path().join("RetroArch");
        fs::create_dir_all(ra.join("playlists")).unwrap();
        fs::create_dir_all(ra.join("saves")).unwrap();
        let jeux = d.path().join("roms");
        fs::create_dir_all(&jeux).unwrap();
        fs::write(jeux.join("Zelda.sfc"), b"x").unwrap();
        fs::write(ra.join("saves").join("Zelda.srm"), b"s").unwrap();
        fs::write(
            ra.join("retroarch.cfg"),
            "savefile_directory = \":\\saves\"\nplaylist_directory = \"default\"\n",
        )
        .unwrap();
        let liste =
            serde_json::json!({"items":[{"path": jeux.join("Zelda.sfc").to_string_lossy()}]});
        fs::write(ra.join("playlists").join("snes.lpl"), liste.to_string()).unwrap();
        let ou = Emplacements::geres(&d.path().join("squad"));
        let t = retroarch(&ra.join("retroarch.cfg"), &ou).unwrap();
        assert_eq!(
            t.dossiers,
            vec![DossierJeux {
                console: Console::Snes,
                chemin: jeux,
                jeux: 1
            }]
        );
        assert_eq!(t.sauvegardes.len(), 1);
        assert_eq!(importer_sauvegardes(&t).unwrap(), 1);
        assert!(
            ou.sauvegardes().join("snes/Zelda.srm").is_file(),
            "rangée avec la console du jeu"
        );
        assert_eq!(importer_sauvegardes(&t).unwrap(), 0, "déjà à jour");
    }

    #[test]
    fn trouve_emudeck() {
        let d = tempfile::tempdir().unwrap();
        let roms = d.path().join("Emulation/roms");
        fs::create_dir_all(roms.join("gba")).unwrap();
        fs::create_dir_all(roms.join("psx")).unwrap();
        fs::write(roms.join("gba/Jeu.gba"), b"x").unwrap();
        let ou = Emplacements::geres(&d.path().join("squad"));
        let t = emudeck(&d.path().join("Emulation"), &ou).unwrap();
        assert_eq!(t.dossiers.len(), 1, "le dossier psx vide est ignoré");
        assert_eq!(t.dossiers[0].console, Console::Gba);
    }

    #[test]
    fn carte_memoire_et_sauvegarde_wii() {
        let d = tempfile::tempdir().unwrap();
        let ou = Emplacements::geres(&d.path().join("squad"));
        let carte = d.path().join("carte.raw");
        fs::write(&carte, vec![0u8; 8192 * 64]).unwrap();
        sauvegarde_console(&carte, RegionCarte::EUR, &ou).unwrap();
        assert!(ou
            .dossier_dolphin()
            .join("GC/MemoryCardA.EUR.raw")
            .is_file());
        fs::write(d.path().join("petit.raw"), b"x").unwrap();
        assert!(sauvegarde_console(&d.path().join("petit.raw"), RegionCarte::EUR, &ou).is_err());

        let wii = d.path().join("RMGP");
        fs::create_dir_all(&wii).unwrap();
        fs::write(wii.join("banner.bin"), b"b").unwrap();
        fs::write(wii.join("save.bin"), b"s").unwrap();
        sauvegarde_console(&wii, RegionCarte::EUR, &ou).unwrap();
        assert!(ou
            .dossier_dolphin()
            .join("Wii/title/00010000/524d4750/data/save.bin")
            .is_file());
    }
}

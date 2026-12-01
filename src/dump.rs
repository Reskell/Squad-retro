//! L'assistant de dump : récupérer ses propres jeux depuis ses consoles, pas
//! à pas, puis vérifier le fichier à l'arrivée. La vérification relit les
//! sommes de contrôle que les consoles elles-mêmes inscrivent dans l'en-tête
//! (DS, GBA, Game Boy), les signatures et les tailles exactes des disques.
//! Un fichier reconnu par une base No-Intro ou Redump est, lui, certain.

use crate::consoles::Console;
use serde::Serialize;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

/// Le verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Statut {
    /// Les contrôles passent.
    Bon,
    /// Rien d'anormal, mais rien à contrôler non plus, ou un fichier allégé.
    Incertain,
    /// Un contrôle échoue : le dump est abîmé ou ce n'est pas le bon fichier.
    Abime,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Verification {
    pub statut: Statut,
    pub details: Vec<String>,
}

fn debut(chemin: &Path, taille: usize) -> Vec<u8> {
    let mut b = Vec::new();
    if let Ok(f) = File::open(chemin) {
        let _ = f.take(taille as u64).read_to_end(&mut b);
    }
    b
}

/// CRC-16 de l'en-tête DS (polynôme 0xA001, départ 0xFFFF).
fn crc16_ds(octets: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &o in octets {
        crc ^= o as u16;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xA001
            } else {
                crc >> 1
            };
        }
    }
    crc
}

/// Taille exacte d'un disque complet, en octets.
const GC_COMPLET: u64 = 1_459_978_240;
const WII_SIMPLE: u64 = 4_699_979_776;
const WII_DOUBLE: u64 = 8_511_160_320;
const WIIU_COMPLET: u64 = 25_025_314_816;

/// Vérifie un fichier de jeu pour une console.
pub fn verifier(chemin: &Path, console: Console) -> Verification {
    let taille = fs::metadata(chemin).map(|m| m.len()).unwrap_or(0);
    let mut details = Vec::new();
    if taille == 0 {
        return Verification {
            statut: Statut::Abime,
            details: vec!["Le fichier est vide ou illisible.".into()],
        };
    }
    let ext = chemin
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let e = debut(chemin, 0x200);
    let statut = match console {
        Console::Nds if e.len() >= 0x160 => {
            let attendu = u16::from_le_bytes([e[0x15E], e[0x15F]]);
            if crc16_ds(&e[..0x15E]) == attendu {
                details.push("Somme de contrôle de l'en-tête DS correcte.".into());
                Statut::Bon
            } else {
                details.push("La somme de contrôle de l'en-tête DS ne correspond pas.".into());
                Statut::Abime
            }
        }
        Console::Gba if e.len() >= 0xC0 => {
            let somme = e[0xA0..=0xBC].iter().fold(0u8, |s, &o| s.wrapping_sub(o));
            let attendu = somme.wrapping_sub(0x19);
            if e[0xBD] == attendu && e[0xB2] == 0x96 {
                details.push("En-tête GBA valide.".into());
                Statut::Bon
            } else {
                details.push("L'en-tête GBA est incohérent.".into());
                Statut::Abime
            }
        }
        Console::Gb if e.len() >= 0x150 => {
            let somme = e[0x134..=0x14C]
                .iter()
                .fold(0u8, |x, &o| x.wrapping_sub(o).wrapping_sub(1));
            if e[0x14D] == somme {
                details.push("Somme de contrôle Game Boy correcte.".into());
                Statut::Bon
            } else {
                details.push("La somme de contrôle Game Boy ne correspond pas.".into());
                Statut::Abime
            }
        }
        Console::Nes if e.len() >= 4 => {
            if &e[..4] == b"NES\x1A" {
                details.push("En-tête NES présent.".into());
                Statut::Bon
            } else {
                details.push(
                    "Pas d'en-tête iNES : ce fichier n'est pas une cartouche NES lisible.".into(),
                );
                Statut::Abime
            }
        }
        Console::N64 if e.len() >= 4 => {
            if [
                [0x80, 0x37, 0x12, 0x40],
                [0x37, 0x80, 0x40, 0x12],
                [0x40, 0x12, 0x37, 0x80],
            ]
            .contains(&[e[0], e[1], e[2], e[3]])
            {
                details.push("Signature N64 reconnue.".into());
                Statut::Bon
            } else {
                details.push("La signature N64 est absente.".into());
                Statut::Abime
            }
        }
        Console::Gamecube | Console::Wii if ext == "iso" || ext == "gcm" => {
            let gc = e.len() >= 0x20 && e[0x1C..0x20] == [0xC2, 0x33, 0x9F, 0x3D];
            let wii = e.len() >= 0x20 && e[0x18..0x1C] == [0x5D, 0x1C, 0x9E, 0xA3];
            match (console, gc, wii) {
                (Console::Gamecube, true, _) if taille == GC_COMPLET => {
                    details.push("Disque GameCube complet.".into());
                    Statut::Bon
                }
                (Console::Wii, _, true) if taille == WII_SIMPLE || taille == WII_DOUBLE => {
                    details.push("Disque Wii complet.".into());
                    Statut::Bon
                }
                (Console::Gamecube, true, _) | (Console::Wii, _, true) => {
                    details.push("Le disque est reconnu mais sa taille n'est pas celle d'un disque complet (copie allégée ou coupée).".into());
                    Statut::Incertain
                }
                _ => {
                    details.push("La signature du disque est absente.".into());
                    Statut::Abime
                }
            }
        }
        Console::Switch if ext == "nsp" && e.len() >= 4 => {
            if &e[..4] == b"PFS0" {
                details.push("Paquet NSP reconnu.".into());
                Statut::Bon
            } else {
                details.push("Ce fichier n'a pas l'en-tête d'un NSP.".into());
                Statut::Abime
            }
        }
        Console::Switch if ext == "xci" && e.len() >= 0x104 => {
            if &e[0x100..0x104] == b"HEAD" {
                details.push("Cartouche XCI reconnue.".into());
                Statut::Bon
            } else {
                details.push("Ce fichier n'a pas l'en-tête d'une cartouche XCI.".into());
                Statut::Abime
            }
        }
        Console::WiiU if ext == "wud" => {
            if taille == WIIU_COMPLET {
                details.push("Disque Wii U complet.".into());
                Statut::Bon
            } else {
                details.push("Un .wud complet pèse 25 Go : celui-ci est coupé.".into());
                Statut::Abime
            }
        }
        _ => {
            details.push("Pas de contrôle intégré pour ce format : la base No-Intro/Redump tranchera si elle est installée.".into());
            Statut::Incertain
        }
    };
    Verification { statut, details }
}

/// Une étape de l'assistant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Etape {
    pub titre: String,
    pub texte: String,
}

fn e(titre: &str, texte: &str) -> Etape {
    Etape {
        titre: titre.into(),
        texte: texte.into(),
    }
}

/// Les étapes pour récupérer ses jeux d'une console. Liste vide quand il
/// faut du matériel spécialisé (lecteur de cartouches) : l'appli le dit.
pub fn guide(console: Console) -> Vec<Etape> {
    match console {
        Console::Gamecube | Console::Wii => vec![
            e("Ce qu'il faut", "Une Wii avec la chaîne Homebrew, une carte SD (ou une clé USB) d'au moins 8 Go et le logiciel CleanRip."),
            e("Installer CleanRip", "Copie le dossier apps/CleanRip sur la carte SD, puis lance-le depuis la chaîne Homebrew."),
            e("Copier le disque", "Insère le disque, choisis la carte SD et accepte de télécharger les bases Redump : CleanRip vérifiera la copie lui-même."),
            e("Ramener le fichier", "Mets la carte SD dans le PC et glisse le fichier .iso dans SQUAD//RETRO : il est vérifié puis rangé."),
        ],
        Console::WiiU => vec![
            e("Ce qu'il faut", "Une Wii U avec Aroma, une carte SD de 32 Go et le module dumpling."),
            e("Lancer dumpling", "Ouvre dumpling depuis le menu Aroma."),
            e("Choisir le jeu", "Choisis « Dump a game », le disque ou le jeu installé, puis la carte SD."),
            e("Ramener le dossier", "Copie le dossier du jeu (avec code, content, meta) dans ton dossier wiiu : Cemu le lit tel quel."),
        ],
        Console::Switch => vec![
            e("Ce qu'il faut", "Une Switch avec un firmware personnalisé (Atmosphère), sa carte SD et le homebrew nxdumptool."),
            e("Copier le jeu", "Dans nxdumptool, choisis la cartouche (« Dump gamecard content ») ou le jeu installé, au format NSP ou XCI."),
            e("Copier les clés et le firmware", "Avec Lockpick_RCM, récupère prod.keys ; avec TegraExplorer, le firmware. Ils viennent de TA console."),
            e("Ramener les fichiers", "Glisse le .nsp ou le .xci dans SQUAD//RETRO, puis donne tes clés dans Réglages > Émulateurs."),
        ],
        Console::Nds => vec![
            e("Ce qu'il faut", "Une DSi ou une 3DS avec un homebrew, et la cartouche."),
            e("Lancer GodMode9i (DSi) ou GodMode9 (3DS)", "Insère la cartouche et ouvre le lecteur de cartouche dans le logiciel."),
            e("Copier le jeu", "Choisis « Dump NDS cart » : le fichier .nds part sur la carte SD."),
            e("Ramener le fichier", "Glisse le .nds dans SQUAD//RETRO : la somme de contrôle de son en-tête est vérifiée."),
        ],
        Console::Gba | Console::Gb => vec![
            e("Ce qu'il faut", "Une 3DS avec GodMode9 (cartouches GBA impossibles) ou un lecteur de cartouches USB (GBxCart RW)."),
            e("Copier la cartouche", "Avec le lecteur USB, son logiciel lit la cartouche et sa sauvegarde en un clic."),
            e("Ramener le fichier", "Glisse le fichier dans SQUAD//RETRO : l'en-tête est contrôlé."),
        ],
        Console::Ps1 | Console::Ps2 | Console::Saturn | Console::Dreamcast => vec![
            e("Ce qu'il faut", "Un lecteur CD/DVD sur le PC et le logiciel gratuit ImgBurn ou redumper."),
            e("Copier le disque", "Choisis « Créer une image depuis le disque » ; pour un CD, garde le format .bin/.cue."),
            e("Ramener le fichier", "Glisse le .cue (ou le .iso) dans SQUAD//RETRO : les pistes suivent."),
        ],
        Console::Psp => vec![
            e("Ce qu'il faut", "Une PSP avec un firmware personnalisé et le câble USB."),
            e("Copier l'UMD", "Dans le menu VSH, règle « USB device » sur « UMD Disc », puis branche la PSP."),
            e("Ramener le fichier", "Copie le .iso qui apparaît et glisse-le dans SQUAD//RETRO."),
        ],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nds_somme_controle() {
        let d = tempfile::tempdir().unwrap();
        let mut b = vec![0x41u8; 0x200];
        let c = crc16_ds(&b[..0x15E]).to_le_bytes();
        b[0x15E] = c[0];
        b[0x15F] = c[1];
        let p = d.path().join("j.nds");
        fs::write(&p, &b).unwrap();
        assert_eq!(verifier(&p, Console::Nds).statut, Statut::Bon);
        b[0x20] ^= 1;
        fs::write(&p, &b).unwrap();
        assert_eq!(verifier(&p, Console::Nds).statut, Statut::Abime);
    }

    #[test]
    fn gba_et_gb() {
        let d = tempfile::tempdir().unwrap();
        let mut b = vec![0u8; 0x200];
        b[0xB2] = 0x96;
        b[0xA0..0xAC].copy_from_slice(b"POKEMON EMER");
        let s = b[0xA0..=0xBC]
            .iter()
            .fold(0u8, |s, &o| s.wrapping_sub(o))
            .wrapping_sub(0x19);
        b[0xBD] = s;
        let p = d.path().join("j.gba");
        fs::write(&p, &b).unwrap();
        assert_eq!(verifier(&p, Console::Gba).statut, Statut::Bon);

        let mut g = vec![0u8; 0x200];
        g[0x134..0x13A].copy_from_slice(b"TETRIS");
        g[0x14D] = g[0x134..=0x14C]
            .iter()
            .fold(0u8, |x, &o| x.wrapping_sub(o).wrapping_sub(1));
        let p = d.path().join("j.gb");
        fs::write(&p, &g).unwrap();
        assert_eq!(verifier(&p, Console::Gb).statut, Statut::Bon);
    }

    #[test]
    fn switch_nsp_et_xci() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("j.nsp");
        fs::write(&p, b"PFS0\x02\x00\x00\x00").unwrap();
        assert_eq!(verifier(&p, Console::Switch).statut, Statut::Bon);
        let mut x = vec![0u8; 0x200];
        x[0x100..0x104].copy_from_slice(b"HEAD");
        let p = d.path().join("j.xci");
        fs::write(&p, &x).unwrap();
        assert_eq!(verifier(&p, Console::Switch).statut, Statut::Bon);
        x[0x100] = 0;
        fs::write(&p, &x).unwrap();
        assert_eq!(verifier(&p, Console::Switch).statut, Statut::Abime);
    }

    #[test]
    fn disque_gamecube_allege() {
        let d = tempfile::tempdir().unwrap();
        let mut b = vec![0u8; 0x400];
        b[0x1C..0x20].copy_from_slice(&[0xC2, 0x33, 0x9F, 0x3D]);
        let p = d.path().join("j.iso");
        fs::write(&p, &b).unwrap();
        assert_eq!(verifier(&p, Console::Gamecube).statut, Statut::Incertain);
        assert!(!guide(Console::Gamecube).is_empty());
    }
}

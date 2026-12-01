//! Les émulateurs autonomes en plus de RetroArch et Dolphin :
//! - Cemu pour la Wii U (mode portable : tout reste dans son dossier) ;
//! - melonDS pour la DS (multijoueur local entre plusieurs fenêtres et en
//!   réseau local, que le core RetroArch ne sait pas faire).
//!
//! Comme pour Dolphin, SQUAD n'écrit que dans les dossiers qu'il gère.

use crate::consoles::Console;
use crate::emplacements::Emplacements;
use crate::manettes::{BoutonPad, Mapping};
use crate::profil::Profil;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- Cemu ----

/// Le dossier portable de Cemu : s'il existe à côté de Cemu.exe, Cemu y range
/// réglages, sauvegardes (mlc01) et caches au lieu de %APPDATA%.
pub fn dossier_cemu(ou: &Emplacements) -> PathBuf {
    ou.cemu.parent().unwrap_or(Path::new(".")).join("portable")
}

/// settings.xml de Cemu : plein écran, pas de vérification de mise à jour
/// (c'est SQUAD qui choisit la version), volume du profil.
pub fn cemu_settings(profil: &Profil) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<content>\n\
         \t<check_update>false</check_update>\n\
         \t<fullscreen>true</fullscreen>\n\
         \t<fullscreen_menubar>false</fullscreen_menubar>\n\
         \t<Audio>\n\t\t<TVVolume>{v}</TVVolume>\n\t\t<PadVolume>{v}</PadVolume>\n\t</Audio>\n\
         \t<Graphic>\n\t\t<VSync>1</VSync>\n\t\t<AsyncCompile>true</AsyncCompile>\n\t</Graphic>\n\
         </content>\n",
        v = profil.volume.min(100)
    )
}

/// Prépare Cemu : dossier portable et réglages. Les réglages déjà présents
/// (choisis par la personne dans Cemu) sont gardés : on n'écrit settings.xml
/// qu'au premier lancement.
pub fn preparer_cemu(ou: &Emplacements, profil: &Profil) -> io::Result<()> {
    let dossier = dossier_cemu(ou);
    fs::create_dir_all(dossier.join("controllerProfiles"))?;
    let reglages = dossier.join("settings.xml");
    if !reglages.is_file() {
        fs::write(reglages, cemu_settings(profil))?;
    }
    Ok(())
}

pub fn arguments_cemu(rom: &Path) -> Vec<String> {
    vec!["-f".into(), "-g".into(), rom.to_string_lossy().into_owned()]
}

/// Les images chiffrées (.wud, .wux) demandent les clés de sa propre console
/// dans keys.txt, à côté de Cemu.
pub fn cles_cemu(ou: &Emplacements) -> PathBuf {
    ou.cemu.parent().unwrap_or(Path::new(".")).join("keys.txt")
}

// ------------------------------------------------------------ Nextendo ----
//
// Nextendo est Ryujinx (Switch) avec le réseau en ligne Nextendo intégré.
// Un dossier « portable » à côté de l'exécutable garde tout chez nous :
// clés, firmware, sauvegardes, réglages et compte Nextendo.

pub fn dossier_nextendo(ou: &Emplacements) -> PathBuf {
    ou.emulateurs().join("nextendo")
}

/// L'exécutable (le nom dépend des versions : Nextendo ou Ryujinx).
pub fn exe_nextendo(ou: &Emplacements) -> PathBuf {
    let d = dossier_nextendo(ou);
    let nom = |n: &str| {
        if cfg!(windows) {
            format!("{n}.exe")
        } else {
            n.to_string()
        }
    };
    ["Nextendo", "Ryujinx"]
        .iter()
        .map(|n| d.join(nom(n)))
        .find(|p| p.is_file())
        .unwrap_or_else(|| d.join(nom("Nextendo")))
}

pub fn portable_nextendo(ou: &Emplacements) -> PathBuf {
    dossier_nextendo(ou).join("portable")
}

/// Les clés de sa propre Switch (prod.keys), indispensables.
pub fn cles_switch(ou: &Emplacements) -> PathBuf {
    portable_nextendo(ou).join("system").join("prod.keys")
}

/// Le firmware est-il installé (dans le menu Outils de Nextendo) ?
pub fn firmware_switch(ou: &Emplacements) -> bool {
    fs::read_dir(portable_nextendo(ou).join("bis/system/Contents/registered"))
        .map(|mut d| d.next().is_some())
        .unwrap_or(false)
}

/// Le dossier portable existe avant le premier lancement : sans lui,
/// Nextendo rangerait tout dans le profil Windows.
pub fn preparer_nextendo(ou: &Emplacements) -> io::Result<()> {
    fs::create_dir_all(portable_nextendo(ou).join("system"))
}

pub fn arguments_nextendo(rom: &Path) -> Vec<String> {
    vec!["--fullscreen".into(), rom.to_string_lossy().into_owned()]
}

/// Copie les clés de la personne au bon endroit (prod.keys, et title.keys
/// s'il est à côté).
pub fn installer_cles_switch(ou: &Emplacements, prod: &Path) -> Result<(), String> {
    let texte = fs::read_to_string(prod).map_err(|_| "Ce fichier est illisible.".to_string())?;
    if !texte
        .lines()
        .any(|l| l.trim_start().starts_with("header_key") || l.contains("master_key_"))
    {
        return Err(
            "Ce n'est pas un fichier prod.keys (il doit contenir header_key, master_key_00…)."
                .into(),
        );
    }
    let dest = cles_switch(ou);
    fs::create_dir_all(dest.parent().unwrap_or(Path::new("."))).map_err(|e| e.to_string())?;
    fs::copy(prod, &dest).map_err(|e| e.to_string())?;
    let titres = prod.with_file_name("title.keys");
    if titres.is_file() {
        let _ = fs::copy(titres, dest.with_file_name("title.keys"));
    }
    Ok(())
}

// ------------------------------------------------------------- melonDS ----

/// L'index SDL d'un bouton de manette XInput (comme melonDS les enregistre),
/// la croix étant le chapeau n° 0 : 0x100 | direction.
fn sdl_melonds(b: BoutonPad) -> Option<i32> {
    Some(match b {
        BoutonPad::Sud => 0,
        BoutonPad::Est => 1,
        BoutonPad::Ouest => 2,
        BoutonPad::Nord => 3,
        BoutonPad::L1 => 4,
        BoutonPad::R1 => 5,
        BoutonPad::Select => 6,
        BoutonPad::Start => 7,
        BoutonPad::L3 => 8,
        BoutonPad::R3 => 9,
        BoutonPad::Haut => 0x101,
        BoutonPad::Droite => 0x102,
        BoutonPad::Bas => 0x104,
        BoutonPad::Gauche => 0x108,
        // Les gâchettes sont des axes : pas de bouton à leur donner.
        BoutonPad::L2 | BoutonPad::R2 => return None,
    })
}

/// melonDS.toml (melonDS 1.x) : BIOS libres intégrés (aucun BIOS demandé),
/// manette selon le mapping de l'assistant, plein écran, volume.
pub fn melonds_toml(mapping: &Mapping, profil: &Profil) -> String {
    let c = Console::Nds;
    let bouton = |id: &str, defaut: BoutonPad| {
        let p = mapping.physique(c, id).unwrap_or(defaut);
        sdl_melonds(p).unwrap_or(-1)
    };
    let volume =
        (profil.volume.min(100) as u32 * 256 / 100).max(if profil.volume > 0 { 1 } else { 0 });
    format!(
        "[Emu]\nExternalBIOSEnable = false\n\n\
         [Audio]\nVolume = {volume}\n\n\
         [Instance0.Window0]\nFullscreen = true\n\n\
         [Instance0.Joystick]\n\
         A = {}\nB = {}\nSelect = {}\nStart = {}\nRight = {}\nLeft = {}\nUp = {}\nDown = {}\n\
         R = {}\nL = {}\nX = {}\nY = {}\n\n\
         [Instance0]\nJoystickID = 0\n",
        bouton("a", BoutonPad::Est),
        bouton("b", BoutonPad::Sud),
        bouton("select", BoutonPad::Select),
        bouton("start", BoutonPad::Start),
        sdl_melonds(BoutonPad::Droite).unwrap_or(-1),
        sdl_melonds(BoutonPad::Gauche).unwrap_or(-1),
        sdl_melonds(BoutonPad::Haut).unwrap_or(-1),
        sdl_melonds(BoutonPad::Bas).unwrap_or(-1),
        bouton("r", BoutonPad::R1),
        bouton("l", BoutonPad::L1),
        bouton("x", BoutonPad::Nord),
        bouton("y", BoutonPad::Ouest),
    )
}

/// Le fichier de config de melonDS : à côté de l'exécutable, il passe en
/// mode portable.
pub fn config_melonds(ou: &Emplacements) -> PathBuf {
    ou.melonds
        .parent()
        .unwrap_or(Path::new("."))
        .join("melonDS.toml")
}

pub fn preparer_melonds(ou: &Emplacements, mapping: &Mapping, profil: &Profil) -> io::Result<()> {
    let f = config_melonds(ou);
    if let Some(d) = f.parent() {
        fs::create_dir_all(d)?;
    }
    fs::write(f, melonds_toml(mapping, profil))
}

pub fn arguments_melonds(rom: &Path) -> Vec<String> {
    vec!["-f".into(), rom.to_string_lossy().into_owned()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nextendo_cles_et_lancement() {
        let d = tempfile::tempdir().unwrap();
        let ou = Emplacements::geres(d.path());
        preparer_nextendo(&ou).unwrap();
        assert!(portable_nextendo(&ou).is_dir());
        assert!(exe_nextendo(&ou).ends_with(if cfg!(windows) {
            "Nextendo.exe"
        } else {
            "Nextendo"
        }));
        let mauvais = d.path().join("x.keys");
        fs::write(&mauvais, "bonjour").unwrap();
        assert!(installer_cles_switch(&ou, &mauvais).is_err());
        let prod = d.path().join("prod.keys");
        fs::write(&prod, "header_key = 00\nmaster_key_00 = 11\n").unwrap();
        fs::write(d.path().join("title.keys"), "0100 = 22\n").unwrap();
        installer_cles_switch(&ou, &prod).unwrap();
        assert!(
            cles_switch(&ou).is_file() && cles_switch(&ou).with_file_name("title.keys").is_file()
        );
        assert!(!firmware_switch(&ou));
        assert_eq!(
            arguments_nextendo(Path::new("jeu.nsp")),
            ["--fullscreen", "jeu.nsp"]
        );
    }

    #[test]
    fn cemu_portable_et_reglages_gardes() {
        let dir = tempfile::tempdir().unwrap();
        let ou = Emplacements::geres(dir.path());
        let profil = Profil::par_defaut(Console::WiiU);
        preparer_cemu(&ou, &profil).unwrap();
        let reglages = dossier_cemu(&ou).join("settings.xml");
        assert!(fs::read_to_string(&reglages)
            .unwrap()
            .contains("<fullscreen>true</fullscreen>"));
        fs::write(&reglages, "mes réglages").unwrap();
        preparer_cemu(&ou, &profil).unwrap();
        assert_eq!(fs::read_to_string(&reglages).unwrap(), "mes réglages");
        assert_eq!(
            arguments_cemu(Path::new("/j/zelda.wua")),
            vec!["-f", "-g", "/j/zelda.wua"]
        );
    }

    #[test]
    fn melonds_manette_et_bios_libres() {
        let mut m = Mapping::par_defaut(Console::Nds);
        let mut profil = Profil::par_defaut(Console::Nds);
        profil.volume = 50;
        let t = melonds_toml(&m, &profil);
        assert!(t.contains("ExternalBIOSEnable = false"));
        assert!(t.contains("A = 1\nB = 0\n"));
        assert!(t.contains("Up = 257"));
        assert!(t.contains("Volume = 128"));
        m.0.insert("a".into(), BoutonPad::Sud);
        assert!(melonds_toml(&m, &profil).contains("A = 0\n"));
    }
}

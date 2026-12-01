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

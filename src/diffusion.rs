//! Le coop à distance pour les consoles sans netplay (Wii U, DS) : l'hôte
//! lance le jeu chez lui et diffuse son écran avec Sunshine ; les potes le
//! reçoivent avec Moonlight, et leurs manettes arrivent chez l'hôte comme
//! si elles étaient branchées. Latence faible, image de l'hôte.
//!
//! Il faut que l'hôte soit joignable (même réseau, ports de Sunshine
//! ouverts, ou un réseau privé type Tailscale).

use crate::emplacements::Emplacements;
use std::path::PathBuf;

/// Le port de l'interface web de Sunshine (pour y entrer le code d'appairage).
pub const PORT_WEB_SUNSHINE: u16 = 47_990;
/// Le nom de l'application diffusée : le bureau entier.
pub const APPLI: &str = "Desktop";

pub fn sunshine(ou: &Emplacements) -> PathBuf {
    ou.emulateurs().join("sunshine").join(if cfg!(windows) {
        "sunshine.exe"
    } else {
        "sunshine"
    })
}

pub fn moonlight(ou: &Emplacements) -> PathBuf {
    ou.emulateurs().join("moonlight").join(if cfg!(windows) {
        "Moonlight.exe"
    } else {
        "moonlight"
    })
}

/// Arguments de Sunshine pour fixer l'identifiant de son interface web.
pub fn arguments_identifiants(utilisateur: &str, mot_de_passe: &str) -> Vec<String> {
    vec!["--creds".into(), utilisateur.into(), mot_de_passe.into()]
}

/// Arguments de Moonlight pour s'appairer avec l'hôte (code à 4 chiffres).
pub fn arguments_appairage(hote: &str, code: &str) -> Vec<String> {
    vec!["pair".into(), hote.into(), "--pin".into(), code.into()]
}

/// Arguments de Moonlight pour recevoir la partie, en plein écran.
pub fn arguments_reception(hote: &str) -> Vec<String> {
    vec![
        "stream".into(),
        hote.into(),
        APPLI.into(),
        "--display-mode".into(),
        "fullscreen".into(),
    ]
}

/// Un code d'appairage à 4 chiffres, tiré d'une graine (l'heure).
pub fn code_appairage(graine: u64) -> String {
    let x = graine
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    format!("{:04}", (x >> 33) % 10_000)
}

/// Le corps JSON envoyé à Sunshine pour accepter un pote.
pub fn corps_code(code: &str, nom: &str) -> String {
    serde_json::json!({ "pin": code, "name": nom }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commandes() {
        assert_eq!(
            arguments_appairage("1.2.3.4", "0042"),
            ["pair", "1.2.3.4", "--pin", "0042"]
        );
        assert_eq!(arguments_reception("pc-de-flo")[2], "Desktop");
        assert_eq!(code_appairage(7).len(), 4);
        assert!(corps_code("1234", "Flo").contains("\"pin\":\"1234\""));
    }
}

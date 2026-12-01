//! RetroAchievements : la personne se connecte une fois avec son compte ; on
//! ne garde que le jeton rendu par le site (jamais le mot de passe), et on le
//! donne à RetroArch et à Dolphin, qui gèrent eux-mêmes les succès.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompteRa {
    pub utilisateur: String,
    pub jeton: String,
    /// Mode difficile : pas de sauvegarde instantanée ni de rembobinage,
    /// mais les succès comptent double.
    #[serde(default)]
    pub hardcore: bool,
}

/// L'adresse de connexion (requête POST, corps en x-www-form-urlencoded).
pub const URL_CONNEXION: &str = "https://retroachievements.org/dorequest.php";

fn encoder(t: &str) -> String {
    t.bytes()
        .map(|o| {
            if o.is_ascii_alphanumeric() || b"-._~".contains(&o) {
                (o as char).to_string()
            } else {
                format!("%{o:02X}")
            }
        })
        .collect()
}

/// Le corps de la requête de connexion.
pub fn corps_connexion(utilisateur: &str, mot_de_passe: &str) -> String {
    format!("r=login2&u={}&p={}", encoder(utilisateur), encoder(mot_de_passe))
}

/// Lit la réponse du site : le compte avec son jeton, ou le message d'erreur.
pub fn lire_reponse(json: &str) -> Result<CompteRa, String> {
    #[derive(Deserialize)]
    struct Reponse {
        #[serde(rename = "Success")]
        succes: bool,
        #[serde(rename = "User", default)]
        utilisateur: String,
        #[serde(rename = "Token", default)]
        jeton: String,
        #[serde(rename = "Error", default)]
        erreur: String,
    }
    let r: Reponse = serde_json::from_str(json).map_err(|_| "Réponse illisible de RetroAchievements.".to_string())?;
    if !r.succes || r.jeton.is_empty() {
        return Err(if r.erreur.is_empty() { "Pseudo ou mot de passe refusé par RetroAchievements.".into() } else { r.erreur });
    }
    Ok(CompteRa { utilisateur: r.utilisateur, jeton: r.jeton, hardcore: false })
}

fn propre(t: &str) -> String {
    t.chars().filter(|c| c.is_ascii_alphanumeric() || "_-.".contains(*c)).collect()
}

/// Les lignes à ajouter à la config de RetroArch.
pub fn lignes_retroarch(c: &CompteRa) -> Vec<String> {
    vec![
        r#"cheevos_enable = "true""#.into(),
        format!(r#"cheevos_username = "{}""#, propre(&c.utilisateur)),
        format!(r#"cheevos_token = "{}""#, propre(&c.jeton)),
        format!(r#"cheevos_hardcore_mode_enable = "{}""#, c.hardcore),
    ]
}

/// RetroAchievements.ini de Dolphin.
pub fn ini_dolphin(c: &CompteRa) -> String {
    format!(
        "[Achievements]\nEnabled = True\nUsername = {}\nApiToken = {}\nHardcoreEnabled = {}\n",
        propre(&c.utilisateur),
        propre(&c.jeton),
        if c.hardcore { "True" } else { "False" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connexion_et_fichiers() {
        assert_eq!(corps_connexion("Swift", "a b&c"), "r=login2&u=Swift&p=a%20b%26c");
        let c = lire_reponse(r#"{"Success":true,"User":"Swift","Token":"abc123"}"#).unwrap();
        assert_eq!(c.jeton, "abc123");
        assert!(lire_reponse(r#"{"Success":false,"Error":"Invalid User/Password combination."}"#).unwrap_err().contains("Invalid"));
        let piege = CompteRa { utilisateur: "x\"\ny".into(), jeton: "t".into(), hardcore: true };
        assert!(lignes_retroarch(&piege).iter().all(|l| !l.contains('\n')));
        assert!(lignes_retroarch(&piege).contains(&r#"cheevos_username = "xy""#.to_string()));
        assert!(ini_dolphin(&piege).contains("HardcoreEnabled = True"));
    }
}

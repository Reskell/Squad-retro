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
    format!(
        "r=login2&u={}&p={}",
        encoder(utilisateur),
        encoder(mot_de_passe)
    )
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
    let r: Reponse = serde_json::from_str(json)
        .map_err(|_| "Réponse illisible de RetroAchievements.".to_string())?;
    if !r.succes || r.jeton.is_empty() {
        return Err(if r.erreur.is_empty() {
            "Pseudo ou mot de passe refusé par RetroAchievements.".into()
        } else {
            r.erreur
        });
    }
    Ok(CompteRa {
        utilisateur: r.utilisateur,
        jeton: r.jeton,
        hardcore: false,
    })
}

fn propre(t: &str) -> String {
    t.chars()
        .filter(|c| c.is_ascii_alphanumeric() || "_-.".contains(*c))
        .collect()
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

// ------------------------------------------------ Classement de la bande ----
// Avec la clé d'API web de la personne (gardée sur son PC, jamais dans le
// dépôt), on lit les points et les derniers succès de chaque pote.

const API: &str = "https://retroachievements.org/API";

/// L'adresse des points d'un joueur.
pub fn url_points(utilisateur: &str, cle: &str) -> String {
    format!(
        "{API}/API_GetUserPoints.php?u={}&y={}",
        encoder(utilisateur),
        encoder(cle)
    )
}

/// L'adresse des succès d'un joueur sur les `jours` derniers jours.
pub fn url_recents(utilisateur: &str, cle: &str, jours: u32) -> String {
    format!(
        "{API}/API_GetUserRecentAchievements.php?u={}&y={}&m={}",
        encoder(utilisateur),
        encoder(cle),
        jours.clamp(1, 30) * 1440
    )
}

/// Un succès débloqué.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Succes {
    pub titre: String,
    pub jeu: String,
    pub console: String,
    pub points: u32,
    pub date: String,
    pub hardcore: bool,
    /// L'image du badge (sur le site de RetroAchievements).
    pub badge: String,
}

/// Une ligne du classement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Joueur {
    pub utilisateur: String,
    pub points: u64,
    pub points_soft: u64,
    pub recents: Vec<Succes>,
}

pub fn lire_points(json: &str) -> Result<(u64, u64), String> {
    #[derive(Deserialize)]
    struct P {
        #[serde(rename = "Points")]
        points: u64,
        #[serde(rename = "SoftcorePoints", default)]
        soft: u64,
    }
    let p: P = serde_json::from_str(json)
        .map_err(|_| "Joueur introuvable sur RetroAchievements (ou clé refusée).".to_string())?;
    Ok((p.points, p.soft))
}

pub fn lire_recents(json: &str) -> Vec<Succes> {
    #[derive(Deserialize)]
    struct R {
        #[serde(rename = "Title", default)]
        titre: String,
        #[serde(rename = "GameTitle", default)]
        jeu: String,
        #[serde(rename = "ConsoleName", default)]
        console: String,
        #[serde(rename = "Points", default)]
        points: u32,
        #[serde(rename = "Date", default)]
        date: String,
        #[serde(rename = "HardcoreMode", default)]
        hardcore: serde_json::Value,
        #[serde(rename = "BadgeName", default)]
        badge: String,
    }
    let liste: Vec<R> = serde_json::from_str(json).unwrap_or_default();
    liste
        .into_iter()
        .take(20)
        .map(|r| Succes {
            hardcore: matches!(r.hardcore, serde_json::Value::Bool(true))
                || r.hardcore == serde_json::json!(1)
                || r.hardcore == serde_json::json!("1"),
            badge: if propre(&r.badge).is_empty() {
                String::new()
            } else {
                format!(
                    "https://media.retroachievements.org/Badge/{}.png",
                    propre(&r.badge)
                )
            },
            titre: r.titre,
            jeu: r.jeu,
            console: r.console,
            points: r.points,
            date: r.date,
        })
        .collect()
}

/// Trie le classement : points (mode difficile) puis points normaux.
pub fn classer(mut joueurs: Vec<Joueur>) -> Vec<Joueur> {
    joueurs.sort_by_key(|j| std::cmp::Reverse((j.points, j.points_soft)));
    joueurs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connexion_et_fichiers() {
        assert_eq!(
            corps_connexion("Swift", "a b&c"),
            "r=login2&u=Swift&p=a%20b%26c"
        );
        let c = lire_reponse(r#"{"Success":true,"User":"Swift","Token":"abc123"}"#).unwrap();
        assert_eq!(c.jeton, "abc123");
        assert!(
            lire_reponse(r#"{"Success":false,"Error":"Invalid User/Password combination."}"#)
                .unwrap_err()
                .contains("Invalid")
        );
        let piege = CompteRa {
            utilisateur: "x\"\ny".into(),
            jeton: "t".into(),
            hardcore: true,
        };
        assert!(lignes_retroarch(&piege).iter().all(|l| !l.contains('\n')));
        assert!(lignes_retroarch(&piege).contains(&r#"cheevos_username = "xy""#.to_string()));
        assert!(ini_dolphin(&piege).contains("HardcoreEnabled = True"));
    }

    #[test]
    fn classement() {
        assert_eq!(
            url_points("Swift", "k/1"),
            "https://retroachievements.org/API/API_GetUserPoints.php?u=Swift&y=k%2F1"
        );
        assert!(url_recents("Swift", "k", 99).ends_with("&m=43200"));
        assert_eq!(
            lire_points(r#"{"Points":120,"SoftcorePoints":30}"#).unwrap(),
            (120, 30)
        );
        assert!(lire_points("[]").is_err());
        let r = lire_recents(
            r#"[{"Title":"Premier pas","GameTitle":"Mario Party 6","ConsoleName":"GameCube","Points":5,"Date":"2026-12-01 08:00:00","HardcoreMode":1,"BadgeName":"12345"}]"#,
        );
        assert_eq!(
            r[0].badge,
            "https://media.retroachievements.org/Badge/12345.png"
        );
        assert!(r[0].hardcore);
        let j = |u: &str, p| Joueur {
            utilisateur: u.into(),
            points: p,
            points_soft: 0,
            recents: vec![],
        };
        let c = classer(vec![j("a", 5), j("b", 50)]);
        assert_eq!(c[0].utilisateur, "b");
    }
}

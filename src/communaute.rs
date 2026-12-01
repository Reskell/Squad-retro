//! Les réglages et profils de manettes partagés par la communauté. Ils
//! vivent dans le dépôt public, dossier `communaute/` : on les lit
//! directement, et on propose les siens par une page GitHub pré-remplie
//! (relue avant d'être acceptée).

use crate::bibliotheque::simplifier;
use crate::consoles::Console;
use crate::manettes::Mapping;
use crate::profil::ReglagesJeu;
use serde::{Deserialize, Serialize};

const DEPOT: &str = "Reskell/Squad-retro";
const BRANCHE: &str = "main";

/// Des réglages proposés pour un jeu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReglagesPartages {
    pub titre: String,
    pub auteur: String,
    #[serde(default)]
    pub note: String,
    pub reglages: ReglagesJeu,
}

/// Un profil de manette proposé.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManettePartagee {
    /// Le nom de la manette tel que Windows le donne.
    pub manette: String,
    pub console: Console,
    pub auteur: String,
    pub mapping: Mapping,
}

/// Le nom de fichier d'un jeu ou d'une manette.
pub fn cle(texte: &str) -> String {
    let c: String = simplifier(texte)
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    let mut s = String::new();
    for ch in c.chars() {
        if ch != '-' || !s.ends_with('-') {
            s.push(ch);
        }
    }
    s.trim_matches('-').to_string()
}

fn brut(chemin: &str) -> String {
    format!("https://raw.githubusercontent.com/{DEPOT}/{BRANCHE}/communaute/{chemin}")
}

pub fn url_reglages(console: Console, titre: &str) -> String {
    brut(&format!(
        "reglages/{}/{}.json",
        console.dossier(),
        cle(titre)
    ))
}

pub fn url_manette(manette: &str, console: Console) -> String {
    brut(&format!(
        "manettes/{}/{}.json",
        console.dossier(),
        cle(manette)
    ))
}

fn encoder(t: &str) -> String {
    t.bytes()
        .map(|o| match o {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (o as char).to_string()
            }
            _ => format!("%{o:02X}"),
        })
        .collect()
}

/// La page GitHub qui crée le fichier, pré-rempli (proposition à relire).
fn page_proposition(dossier: &str, nom: &str, contenu: &str) -> String {
    format!(
        "https://github.com/{DEPOT}/new/{BRANCHE}/communaute/{dossier}?filename={}&value={}",
        encoder(nom),
        encoder(contenu)
    )
}

pub fn proposer_reglages(console: Console, r: &ReglagesPartages) -> String {
    let json = serde_json::to_string_pretty(r).unwrap_or_default();
    page_proposition(
        &format!("reglages/{}", console.dossier()),
        &format!("{}.json", cle(&r.titre)),
        &json,
    )
}

pub fn proposer_manette(m: &ManettePartagee) -> String {
    let json = serde_json::to_string_pretty(m).unwrap_or_default();
    page_proposition(
        &format!("manettes/{}", m.console.dossier()),
        &format!("{}.json", cle(&m.manette)),
        &json,
    )
}

pub fn lire_reglages(json: &str) -> Result<ReglagesPartages, String> {
    serde_json::from_str(json).map_err(|_| "Ces réglages partagés sont illisibles.".into())
}

pub fn lire_manette(json: &str) -> Result<ManettePartagee, String> {
    serde_json::from_str(json).map_err(|_| "Ce profil de manette est illisible.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adresses_et_aller_retour() {
        assert_eq!(cle("Zelda: The Wind Waker!"), "zelda-the-wind-waker");
        assert!(url_reglages(Console::Gamecube, "Mario Party 4")
            .ends_with("communaute/reglages/gamecube/mario-party-4.json"));
        let r = ReglagesPartages {
            titre: "Mario Party 4".into(),
            auteur: "Swift".into(),
            note: "Écran large".into(),
            reglages: ReglagesJeu {
                ecran_large: Some(true),
                ..Default::default()
            },
        };
        let page = proposer_reglages(Console::Gamecube, &r);
        assert!(page.starts_with("https://github.com/Reskell/Squad-retro/new/main/communaute/reglages/gamecube?filename=mario-party-4.json&value="));
        assert_eq!(
            lire_reglages(&serde_json::to_string(&r).unwrap()).unwrap(),
            r
        );
        let m = ManettePartagee {
            manette: "8BitDo Pro 2".into(),
            console: Console::Snes,
            auteur: "Swift".into(),
            mapping: Mapping::par_defaut(Console::Snes),
        };
        assert_eq!(
            lire_manette(&serde_json::to_string(&m).unwrap()).unwrap(),
            m
        );
        assert!(proposer_manette(&m).contains("manettes/snes?filename=8bitdo-pro-2.json"));
    }
}

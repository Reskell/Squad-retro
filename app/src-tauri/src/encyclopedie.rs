//! La fiche encyclopédique d'un jeu : résumé, année, studio, éditeur, genres.
//!
//! Rien n'est livré avec l'appli : à la demande, l'appli cherche le jeu sur
//! Wikipédia (en français, sinon en anglais), garde le résumé de l'article
//! et lit les faits structurés sur Wikidata (date de sortie P577, studio
//! P178, éditeur P123, genre P136, modes de jeu P404). Tout est mis en cache
//! sur le disque : un jeu n'est cherché qu'une fois (et un jeu introuvable
//! n'est recherché qu'au bout d'un mois).
//!
//! Le résumé vient de Wikipédia (licence CC BY-SA) : la page l'affiche avec
//! sa source et le lien vers l'article.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use squad_retro::Console;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

const AGENT: &str = "SQUAD-RETRO/0.2 (https://github.com/Reskell/Squad-retro)";
const REESSAYER_INTROUVABLE_S: u64 = 30 * 86400;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entree {
    /// Vide : cherché, rien trouvé (le jour est dans `cherche_le`).
    pub titre_wiki: String,
    pub langue: String,
    pub resume: String,
    pub description: String,
    pub url: String,
    pub annee: Option<u16>,
    pub developpeurs: Vec<String>,
    pub editeurs: Vec<String>,
    pub genres: Vec<String>,
    pub modes: Vec<String>,
    /// Secondes depuis 1970.
    pub cherche_le: u64,
}

/// Ce que la bibliothèque a besoin de savoir de chaque jeu (frise, filtres).
#[derive(Debug, Clone, Serialize)]
pub struct Resume {
    pub annee: Option<u16>,
    pub genres: Vec<String>,
}

pub struct Encyclopedie {
    fichier: Option<PathBuf>,
    cache: Mutex<BTreeMap<String, Entree>>,
    en_cours: AtomicBool,
}

pub fn cle(console: Console, titre: &str) -> String {
    format!("{}/{}", console.dossier(), titre.to_lowercase())
}

fn maintenant() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Le titre sans région ni version : « Zelda (USA) (Rev 1) » → « Zelda ».
pub fn nettoyer(titre: &str) -> String {
    let mut t = String::new();
    let mut profondeur = 0;
    for c in titre.chars() {
        match c {
            '(' | '[' => profondeur += 1,
            ')' | ']' => profondeur = (profondeur - 1).max(0),
            _ if profondeur == 0 => t.push(c),
            _ => {}
        }
    }
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn mots(t: &str) -> Vec<String> {
    t.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|m| m.len() > 1 && !["the", "of", "and", "le", "la", "les", "de", "des", "du"].contains(m))
        .map(String::from)
        .collect()
}

/// L'article parle-t-il bien de ce jeu ? Au moins les deux tiers des mots du titre.
pub fn ressemble(titre_jeu: &str, titre_article: &str) -> bool {
    let (jeu, article) = (mots(&nettoyer(titre_jeu)), mots(&nettoyer(titre_article)));
    if jeu.is_empty() {
        return false;
    }
    let communs = jeu.iter().filter(|m| article.contains(m)).count();
    communs * 3 >= jeu.len() * 2
}

/// L'année la plus ancienne des dates de sortie (P577) : « +1991-11-21T00:00:00Z ».
pub fn annee_de(entite: &Value) -> Option<u16> {
    entite["claims"]["P577"]
        .as_array()?
        .iter()
        .filter_map(|c| c["mainsnak"]["datavalue"]["value"]["time"].as_str())
        .filter_map(|t| t.trim_start_matches('+').get(0..4)?.parse::<u16>().ok())
        .filter(|a| (1950..2100).contains(a))
        .min()
}

/// Les identifiants Wikidata d'une propriété (studio, éditeur…).
pub fn ids_de(entite: &Value, propriete: &str) -> Vec<String> {
    entite["claims"][propriete]
        .as_array()
        .map(|l| l.iter().filter_map(|c| c["mainsnak"]["datavalue"]["value"]["id"].as_str().map(String::from)).take(4).collect())
        .unwrap_or_default()
}

/// Un jeu vidéo pour Wikidata (P31 = Q7889) ?
pub fn est_un_jeu(entite: &Value) -> bool {
    ids_de(entite, "P31").iter().any(|q| q == "Q7889")
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder().user_agent(AGENT).timeout(Duration::from_secs(15)).build().map_err(|e| e.to_string())
}

async fn json(c: &reqwest::Client, url: &str) -> Option<Value> {
    let r = c.get(url).send().await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    r.json().await.ok()
}

fn encoder(t: &str) -> String {
    t.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Cherche un jeu sur une Wikipédia (« fr » ou « en »).
async fn chercher_dans(c: &reqwest::Client, langue: &str, titre: &str, console_nom: &str) -> Option<Entree> {
    let mot = if langue == "fr" { "jeu vidéo" } else { "video game" };
    let propre = nettoyer(titre);
    for requete in [format!("{propre} {mot} {console_nom}"), format!("{propre} {mot}")] {
        let url = format!(
            "https://{langue}.wikipedia.org/w/api.php?action=query&list=search&srsearch={}&srlimit=5&srnamespace=0&format=json",
            encoder(&requete)
        );
        let resultats = json(c, &url).await?;
        for r in resultats["query"]["search"].as_array().into_iter().flatten() {
            let Some(page) = r["title"].as_str() else { continue };
            if !ressemble(&propre, page) {
                continue;
            }
            let resume = json(c, &format!("https://{langue}.wikipedia.org/api/rest_v1/page/summary/{}", encoder(&page.replace(' ', "_")))).await?;
            if resume["type"] == "disambiguation" {
                continue;
            }
            let Some(q) = resume["wikibase_item"].as_str() else { continue };
            let donnees = json(c, &format!("https://www.wikidata.org/wiki/Special:EntityData/{q}.json")).await?;
            let entite = &donnees["entities"][q];
            if !est_un_jeu(entite) {
                continue;
            }
            let (dev, edi, gen, modes) = (ids_de(entite, "P178"), ids_de(entite, "P123"), ids_de(entite, "P136"), ids_de(entite, "P404"));
            let tous: Vec<&String> = dev.iter().chain(&edi).chain(&gen).chain(&modes).collect();
            let mut noms = BTreeMap::new();
            if !tous.is_empty() {
                let ids = tous.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("|");
                let url = format!("https://www.wikidata.org/w/api.php?action=wbgetentities&ids={ids}&props=labels&languages={langue}|en&format=json");
                if let Some(l) = json(c, &url).await {
                    for id in &tous {
                        let e = &l["entities"][id.as_str()]["labels"];
                        if let Some(n) = e[langue]["value"].as_str().or(e["en"]["value"].as_str()) {
                            noms.insert((*id).clone(), n.to_string());
                        }
                    }
                }
            }
            let nommer = |ids: &[String]| ids.iter().filter_map(|i| noms.get(i).cloned()).collect::<Vec<_>>();
            let resume_texte: String = resume["extract"].as_str().unwrap_or_default().chars().take(1500).collect();
            return Some(Entree {
                titre_wiki: resume["title"].as_str().unwrap_or(page).to_string(),
                langue: langue.into(),
                resume: resume_texte,
                description: resume["description"].as_str().unwrap_or_default().to_string(),
                url: resume["content_urls"]["desktop"]["page"].as_str().unwrap_or_default().to_string(),
                annee: annee_de(entite),
                developpeurs: nommer(&dev),
                editeurs: nommer(&edi),
                genres: nommer(&gen),
                modes: nommer(&modes),
                cherche_le: maintenant(),
            });
        }
    }
    None
}

impl Encyclopedie {
    pub fn charger(donnees: Option<PathBuf>) -> Self {
        let fichier = donnees.map(|d| d.join("encyclopedie.json"));
        let cache = fichier.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default();
        Self { fichier, cache: Mutex::new(cache), en_cours: AtomicBool::new(false) }
    }

    fn enregistrer(&self) {
        if let Some(f) = &self.fichier {
            if let Some(d) = f.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(f, serde_json::to_vec(&*self.cache.lock().unwrap()).unwrap_or_default());
        }
    }

    fn a_chercher(&self, cle: &str) -> bool {
        match self.cache.lock().unwrap().get(cle) {
            None => true,
            Some(e) => e.titre_wiki.is_empty() && maintenant().saturating_sub(e.cherche_le) > REESSAYER_INTROUVABLE_S,
        }
    }

    /// La fiche d'un jeu : depuis le cache, sinon cherchée en ligne.
    pub async fn fiche(&self, console: Console, titre: &str) -> Result<Option<Entree>, String> {
        let cle = cle(console, titre);
        if !self.a_chercher(&cle) {
            return Ok(self.cache.lock().unwrap().get(&cle).filter(|e| !e.titre_wiki.is_empty()).cloned());
        }
        let c = client()?;
        let mut trouve = chercher_dans(&c, "fr", titre, console.nom()).await;
        if trouve.is_none() {
            trouve = chercher_dans(&c, "en", titre, console.nom()).await;
        }
        let entree = trouve.clone().unwrap_or(Entree { cherche_le: maintenant(), ..Default::default() });
        self.cache.lock().unwrap().insert(cle, entree);
        self.enregistrer();
        Ok(trouve)
    }

    /// Année et genres de tous les jeux déjà connus.
    pub fn resumes(&self) -> BTreeMap<String, Resume> {
        self.cache
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, e)| !e.titre_wiki.is_empty())
            .map(|(k, e)| (k.clone(), Resume { annee: e.annee, genres: e.genres.clone() }))
            .collect()
    }

    /// Cherche en arrière-plan les jeux pas encore connus ; `progres(fait, total)`.
    pub fn completer(&self, jeux: Vec<(Console, String)>, progres: impl Fn(usize, usize)) -> Result<usize, String> {
        if self.en_cours.swap(true, Ordering::SeqCst) {
            return Err("La recherche tourne déjà.".into());
        }
        let manquants: Vec<_> = jeux.into_iter().filter(|(c, t)| self.a_chercher(&cle(*c, t))).collect();
        let total = manquants.len();
        let mut trouves = 0;
        for (i, (c, t)) in manquants.iter().enumerate() {
            if let Ok(Some(_)) = tauri::async_runtime::block_on(self.fiche(*c, t)) {
                trouves += 1;
            }
            progres(i + 1, total);
            // Poli avec Wikipédia : pas plus de quelques requêtes par seconde.
            std::thread::sleep(Duration::from_millis(400));
        }
        self.en_cours.store(false, Ordering::SeqCst);
        Ok(trouves)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn titres_nettoyes_et_compares() {
        assert_eq!(nettoyer("Legend of Zelda, The - A Link to the Past (USA) (Rev 1) [!]"), "Legend of Zelda, The - A Link to the Past");
        assert!(ressemble("Super Mario World (USA)", "Super Mario World"));
        assert!(ressemble("Mario Kart 64", "Mario Kart 64 (jeu vidéo)"));
        assert!(!ressemble("Mario Kart 64", "Mario Party"));
        assert!(!ressemble("(USA)", "Quoi que ce soit"));
    }

    #[test]
    fn faits_wikidata() {
        let e = json!({ "claims": {
            "P31": [{ "mainsnak": { "datavalue": { "value": { "id": "Q7889" } } } }],
            "P577": [
                { "mainsnak": { "datavalue": { "value": { "time": "+1992-06-01T00:00:00Z" } } } },
                { "mainsnak": { "datavalue": { "value": { "time": "+1990-11-21T00:00:00Z" } } } }
            ],
            "P178": [{ "mainsnak": { "datavalue": { "value": { "id": "Q8093" } } } }]
        } });
        assert!(est_un_jeu(&e));
        assert_eq!(annee_de(&e), Some(1990));
        assert_eq!(ids_de(&e, "P178"), ["Q8093"]);
        assert!(ids_de(&e, "P123").is_empty());
        assert!(!est_un_jeu(&json!({ "claims": {} })));
    }

    #[test]
    fn cache_et_introuvables() {
        let d = tempfile::tempdir().unwrap();
        let enc = Encyclopedie::charger(Some(d.path().to_path_buf()));
        let k = cle(Console::Snes, "Super Mario World");
        assert!(enc.a_chercher(&k));
        enc.cache.lock().unwrap().insert(k.clone(), Entree { titre_wiki: "Super Mario World".into(), annee: Some(1990), ..Default::default() });
        enc.cache.lock().unwrap().insert(cle(Console::Snes, "Inconnu"), Entree { cherche_le: maintenant(), ..Default::default() });
        enc.enregistrer();
        let relue = Encyclopedie::charger(Some(d.path().to_path_buf()));
        assert!(!relue.a_chercher(&k));
        assert!(!relue.a_chercher(&cle(Console::Snes, "Inconnu")));
        assert_eq!(relue.resumes().len(), 1);
        assert_eq!(relue.resumes()[&k].annee, Some(1990));
    }
}

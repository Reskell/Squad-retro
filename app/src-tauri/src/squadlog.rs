//! Le branchement facultatif à SQUAD//LOG, le site de la bande.
//!
//! Sans compte, l'appli marche entièrement seule. Avec un compte de la bande :
//! - les parties finies partent dans `retro_sessions` (profil rétro du site,
//!   jeu rétro de la semaine) ;
//! - le jeu en cours est annoncé dans `presences`, la room ouverte dans
//!   `retro_rooms` (le site propose de la rejoindre) ;
//! - en retour, la bande en ligne alimente le panneau « La bande » et la plaza.
//!
//! La connexion passe par le navigateur du PC (Discord ou Google), comme
//! pour l'appli SQUAD : l'appli garde le « vérificateur » PKCE, le site ne
//! fait que déposer le code reçu sous un identifiant aléatoire
//! (`deposer_code_app`), que l'appli reprend une seule fois
//! (`reprendre_code_app`) et échange elle-même contre sa session.
//!
//! L'adresse et la clé ci-dessous sont publiques par conception (ce sont
//! celles que le site sert à tous les navigateurs) : les droits sont tenus
//! par la base (RLS), et rien ne marche sans être membre de la bande.

use crate::retro::{PoteEnLigne, Retro};
use squad_retro::{carnet, Console};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

pub const SITE: &str = "https://squadlog-three.vercel.app";
const BASE: &str = "https://bcemaogsgmvigaqcgduq.supabase.co";
const CLE_PUBLIQUE: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJzdXBhYmFzZSIsInJlZiI6ImJjZW1hb2dzZ212aWdhcWNnZHVxIiwicm9sZSI6ImFub24iLCJpYXQiOjE3ODczMzc3NzEsImV4cCI6MjEwMjkxMzc3MX0.9zB6GWM1nKtGZm8kMHOEqbCxkMjMmh4xM9eCdNUTxZw";

/// Une annonce plus vieille que ça ne compte plus (comme sur le site).
const ANNONCE_PERIMEE_S: u64 = 180;
const ENTRE_DEUX_PASSAGES: Duration = Duration::from_secs(45);
const ATTENTE_CONNEXION: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Session {
    access_token: String,
    refresh_token: String,
    /// Secondes depuis 1970.
    expire_a: u64,
    user_id: String,
    pseudo: Option<String>,
    membre: Option<bool>,
}

/// Ce que la page voit du branchement.
#[derive(Debug, Clone, Serialize)]
pub struct EtatLog {
    pub connecte: bool,
    pub pseudo: Option<String>,
    pub membre: Option<bool>,
    pub en_attente: bool,
    pub site: &'static str,
}

pub struct SquadLog {
    fichier: Option<PathBuf>,
    session: Mutex<Option<Session>>,
    en_attente: Mutex<bool>,
    /// L'appli a-t-elle elle-même écrit une présence (pour ne pas effacer
    /// celle d'un jeu Steam annoncé par l'appli SQUAD) ?
    presence_ecrite: Mutex<bool>,
    room_ecrite: Mutex<bool>,
    /// Les notes du carnet pas encore parties (gardées sur le disque).
    carnet_fichier: Option<PathBuf>,
    /// Les dernières notes de la bande, relues à chaque passage.
    carnet_bande: Mutex<Vec<NoteBande>>,
    /// Les épinglés à recopier sur le site (None : rien de neuf).
    favoris: Mutex<Option<Vec<(Console, String)>>>,
    /// L'avatar déjà envoyé (pour ne le renvoyer que s'il change).
    avatar_envoye: Mutex<Option<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct NoteAEnvoyer {
    console: Console,
    titre: String,
    texte: String,
    quand_ms: u64,
}

#[derive(Debug, Clone)]
struct NoteBande {
    console: String,
    titre: String,
    note: carnet::Note,
}

fn maintenant() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn iso(secondes: u64) -> String {
    // AAAA-MM-JJTHH:MM:SSZ sans dépendance de date : algorithme des jours civils.
    let (jours, reste) = ((secondes / 86400) as i64, secondes % 86400);
    let z = jours + 719468;
    let ere = z.div_euclid(146097);
    let jde = z - ere * 146097;
    let ade = (jde - jde / 1460 + jde / 36524 - jde / 146096) / 365;
    let jda = jde - (365 * ade + ade / 4 - ade / 100);
    let mp = (5 * jda + 2) / 153;
    let j = jda - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let a = ade + ere * 400 + if m <= 2 { 1 } else { 0 };
    format!("{a:04}-{m:02}-{j:02}T{:02}:{:02}:{:02}Z", reste / 3600, reste % 3600 / 60, reste % 60)
}

fn base64url(octets: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut s = String::new();
    for bloc in octets.chunks(3) {
        let n = (bloc[0] as u32) << 16 | (*bloc.get(1).unwrap_or(&0) as u32) << 8 | *bloc.get(2).unwrap_or(&0) as u32;
        for i in 0..=bloc.len() {
            s.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    s
}

fn encoder(texte: &str) -> String {
    texte
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn aleatoire(n: usize) -> Result<String, String> {
    let mut octets = vec![0u8; n];
    getrandom::fill(&mut octets).map_err(|_| "Pas de hasard disponible sur ce PC.".to_string())?;
    Ok(base64url(&octets))
}

/// L'adresse de connexion à ouvrir dans le navigateur, et ce qu'il faut garder.
fn preparer_connexion(fournisseur: &str) -> Result<(String, String, String), String> {
    if !["discord", "google"].contains(&fournisseur) {
        return Err("Connexion par Discord ou Google seulement.".into());
    }
    let etat = aleatoire(32)?;
    let verificateur = aleatoire(48)?;
    let defi = base64url(&Sha256::digest(verificateur.as_bytes()));
    let retour = format!("{SITE}/auth/callback?app={etat}");
    let url = format!(
        "{BASE}/auth/v1/authorize?provider={fournisseur}&redirect_to={}&code_challenge={defi}&code_challenge_method=s256",
        encoder(&retour)
    );
    Ok((url, etat, verificateur))
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder().timeout(Duration::from_secs(20)).build().map_err(|e| e.to_string())
}

impl SquadLog {
    pub fn charger(donnees: Option<PathBuf>) -> Self {
        let carnet_fichier = donnees.as_ref().map(|d| d.join("squadlog-carnet.json"));
        let fichier = donnees.map(|d| d.join("squadlog.json"));
        let session = fichier.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|o| serde_json::from_slice(&o).ok());
        Self { fichier, session: Mutex::new(session), en_attente: Mutex::new(false), presence_ecrite: Mutex::new(false), room_ecrite: Mutex::new(false),
            carnet_fichier, carnet_bande: Mutex::new(Vec::new()), favoris: Mutex::new(None), avatar_envoye: Mutex::new(None) }
    }

    pub fn etat(&self) -> EtatLog {
        let s = self.session.lock().unwrap();
        EtatLog {
            connecte: s.is_some(),
            pseudo: s.as_ref().and_then(|s| s.pseudo.clone()),
            membre: s.as_ref().and_then(|s| s.membre),
            en_attente: *self.en_attente.lock().unwrap(),
            site: SITE,
        }
    }

    fn enregistrer(&self, session: Option<Session>) {
        if let Some(f) = &self.fichier {
            match &session {
                Some(s) => {
                    if let Some(d) = f.parent() {
                        let _ = std::fs::create_dir_all(d);
                    }
                    let _ = std::fs::write(f, serde_json::to_vec_pretty(s).unwrap_or_default());
                }
                None => {
                    let _ = std::fs::remove_file(f);
                }
            }
        }
        *self.session.lock().unwrap() = session;
    }

    fn lire_carnet_a_envoyer(&self) -> Vec<NoteAEnvoyer> {
        self.carnet_fichier.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default()
    }

    fn ecrire_carnet_a_envoyer(&self, l: &[NoteAEnvoyer]) {
        if let Some(f) = &self.carnet_fichier {
            if l.is_empty() {
                let _ = std::fs::remove_file(f);
            } else {
                let _ = std::fs::write(f, serde_json::to_vec(l).unwrap_or_default());
            }
        }
    }

    /// Une note du carnet à envoyer au site (si on y est branché).
    pub fn noter_carnet(&self, console: Console, titre: &str, texte: &str, auteur: String) -> bool {
        if self.session.lock().unwrap().is_none() {
            return false;
        }
        let quand_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
        let texte: String = texte.chars().take(500).collect();
        let mut l = self.lire_carnet_a_envoyer();
        l.push(NoteAEnvoyer { console, titre: titre.chars().take(120).collect(), texte: texte.clone(), quand_ms });
        self.ecrire_carnet_a_envoyer(&l);
        // Visible tout de suite dans l'appli, avant même l'envoi.
        self.carnet_bande.lock().unwrap().insert(0, NoteBande { console: console.dossier().to_string(), titre: titre.into(), note: carnet::Note { quand_ms, auteur, texte } });
        true
    }

    /// Ajoute aux notes locales celles de la bande pour ce jeu, sans doublon.
    pub fn completer_carnet(&self, mut notes: Vec<carnet::Note>, console: Option<Console>, titre: &str) -> Vec<carnet::Note> {
        let Some(console) = console else { return notes };
        for b in self.carnet_bande.lock().unwrap().iter() {
            if b.console != console.dossier() || !b.titre.eq_ignore_ascii_case(titre) {
                continue;
            }
            if notes.iter().any(|n| n.texte == b.note.texte && n.quand_ms.abs_diff(b.note.quand_ms) < 120_000) {
                continue;
            }
            notes.push(b.note.clone());
        }
        notes.sort_by_key(|n| std::cmp::Reverse(n.quand_ms));
        notes
    }

    pub fn noter_favoris(&self, favoris: Vec<(Console, String)>) {
        *self.favoris.lock().unwrap() = Some(favoris);
    }

    pub fn deconnecter(&self) {
        self.enregistrer(None);
        self.carnet_bande.lock().unwrap().clear();
        *self.avatar_envoye.lock().unwrap() = None;
        *self.presence_ecrite.lock().unwrap() = false;
        *self.room_ecrite.lock().unwrap() = false;
    }

    /// Lance la connexion : ouvre le navigateur, attend le code, ouvre la session.
    pub fn connecter(app: &AppHandle, fournisseur: &str) -> Result<(), String> {
        let (url, etat, verificateur) = preparer_connexion(fournisseur)?;
        use tauri_plugin_opener::OpenerExt;
        app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())?;
        let log = app.state::<Arc<SquadLog>>().inner().clone();
        *log.en_attente.lock().unwrap() = true;
        let app = app.clone();
        std::thread::spawn(move || {
            let resultat = tauri::async_runtime::block_on(log.attendre_code(&etat, &verificateur));
            *log.en_attente.lock().unwrap() = false;
            let message = match resultat {
                Ok(()) => {
                    let _ = tauri::async_runtime::block_on(log.passer(&app));
                    Ok(log.etat())
                }
                Err(e) => Err(e),
            };
            let _ = app.emit("retro-log", message);
        });
        Ok(())
    }

    async fn attendre_code(&self, etat: &str, verificateur: &str) -> Result<(), String> {
        let c = client()?;
        let debut = std::time::Instant::now();
        let code = loop {
            if debut.elapsed() > ATTENTE_CONNEXION {
                return Err("Connexion abandonnée : rien reçu du navigateur en 5 minutes.".into());
            }
            std::thread::sleep(Duration::from_secs(2));
            let r = c
                .post(format!("{BASE}/rest/v1/rpc/reprendre_code_app"))
                .header("apikey", CLE_PUBLIQUE)
                .json(&json!({ "p_etat": etat }))
                .send()
                .await;
            if let Ok(r) = r {
                if let Ok(Value::String(code)) = r.json::<Value>().await {
                    break code;
                }
            }
        };
        let r = c
            .post(format!("{BASE}/auth/v1/token?grant_type=pkce"))
            .header("apikey", CLE_PUBLIQUE)
            .json(&json!({ "auth_code": code, "code_verifier": verificateur }))
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !r.status().is_success() {
            return Err("SQUAD//LOG a refusé la connexion. Réessaie.".into());
        }
        let v: Value = r.json().await.map_err(|e| e.to_string())?;
        let session = session_depuis(&v).ok_or("Réponse de connexion incomplète.")?;
        self.enregistrer(Some(session));
        Ok(())
    }

    async fn jeton(&self, c: &reqwest::Client) -> Option<Session> {
        let s = self.session.lock().unwrap().clone()?;
        if s.expire_a > maintenant() + 120 {
            return Some(s);
        }
        let r = c
            .post(format!("{BASE}/auth/v1/token?grant_type=refresh_token"))
            .header("apikey", CLE_PUBLIQUE)
            .json(&json!({ "refresh_token": s.refresh_token }))
            .send()
            .await
            .ok()?;
        if r.status().as_u16() == 400 || r.status().as_u16() == 401 {
            // Session révoquée (déconnexion ailleurs, compte retiré) : on oublie.
            self.deconnecter();
            return None;
        }
        let v: Value = r.json().await.ok()?;
        let mut neuve = session_depuis(&v)?;
        neuve.pseudo = s.pseudo;
        neuve.membre = s.membre;
        self.enregistrer(Some(neuve.clone()));
        Some(neuve)
    }

    /// Un passage : envoyer, annoncer, lire la bande.
    pub async fn passer(&self, app: &AppHandle) -> Result<(), String> {
        let c = client()?;
        let Some(s) = self.jeton(&c).await else { return Ok(()) };
        let retro = app.state::<Arc<Retro>>().inner().clone();
        let api = |methode: reqwest::Method, chemin: &str| {
            c.request(methode, format!("{BASE}/rest/v1/{chemin}"))
                .header("apikey", CLE_PUBLIQUE)
                .bearer_auth(&s.access_token)
        };

        // Qui suis-je, et suis-je de la bande ?
        if s.pseudo.is_none() || s.membre.is_none() {
            let membre = api(reqwest::Method::POST, "rpc/is_member").json(&json!({})).send().await.ok();
            let membre = match membre {
                Some(r) => r.json::<Value>().await.ok().and_then(|v| v.as_bool()),
                None => None,
            };
            let pseudo = api(reqwest::Method::GET, &format!("profiles?select=username&id=eq.{}", s.user_id))
                .send()
                .await
                .ok();
            let pseudo = match pseudo {
                Some(r) => r.json::<Value>().await.ok().and_then(|v| v[0]["username"].as_str().map(String::from)),
                None => None,
            };
            if let Some(session) = self.session.lock().unwrap().as_mut() {
                session.pseudo = pseudo.or(session.pseudo.take());
                session.membre = membre.or(session.membre);
            }
            let copie = self.session.lock().unwrap().clone();
            self.enregistrer(copie);
        }
        if self.session.lock().unwrap().as_ref().and_then(|s| s.membre) == Some(false) {
            return Ok(());
        }

        // 1. Les parties finies.
        let parties = retro.parties_a_envoyer();
        let lignes: Vec<Value> = parties
            .iter()
            .filter(|p| p.ended_at > p.started_at && !p.titre.trim().is_empty())
            .map(|p| {
                json!({
                    "user_id": s.user_id, "console": p.console, "titre": p.titre.chars().take(120).collect::<String>(),
                    "started_at": iso(p.started_at / 1000), "ended_at": iso(p.ended_at / 1000), "client_id": p.id,
                })
            })
            .collect();
        if !lignes.is_empty() {
            let r = api(reqwest::Method::POST, "retro_sessions?on_conflict=user_id,client_id")
                .header("Prefer", "resolution=ignore-duplicates,return=minimal")
                .json(&lignes)
                .send()
                .await;
            if matches!(&r, Ok(r) if r.status().is_success()) {
                retro.parties_envoyees(&parties.iter().map(|p| p.id.clone()).collect::<Vec<_>>());
            }
        }

        // 2. Le jeu en cours (sans effacer un jeu Steam annoncé par l'appli SQUAD).
        match retro.en_cours() {
            Some((console, titre, debut)) => {
                let r = api(reqwest::Method::POST, "presences?on_conflict=user_id")
                    .header("Prefer", "resolution=merge-duplicates,return=minimal")
                    .json(&json!({ "user_id": s.user_id, "game_id": null, "appid": null,
                        "title": format!("{titre} ({})", console.nom()), "depuis": iso(debut / 1000), "vu_a": iso(maintenant()) }))
                    .send()
                    .await;
                if matches!(&r, Ok(r) if r.status().is_success()) {
                    *self.presence_ecrite.lock().unwrap() = true;
                }
            }
            None => {
                if *self.presence_ecrite.lock().unwrap() {
                    let _ = api(reqwest::Method::DELETE, &format!("presences?user_id=eq.{}&appid=is.null&game_id=is.null", s.user_id)).send().await;
                    *self.presence_ecrite.lock().unwrap() = false;
                }
            }
        }

        // 3. La room ouverte ici.
        match retro.room_publique() {
            Some(room) => {
                let r = api(reqwest::Method::POST, "retro_rooms?on_conflict=user_id")
                    .header("Prefer", "resolution=merge-duplicates,return=minimal")
                    .json(&json!({ "user_id": s.user_id, "console": room.console, "titre": room.titre.chars().take(120).collect::<String>(),
                        "lien": room.lien, "joueurs": room.joueurs, "places": room.places, "privee": room.privee, "vu_a": iso(maintenant()) }))
                    .send()
                    .await;
                if matches!(&r, Ok(r) if r.status().is_success()) {
                    *self.room_ecrite.lock().unwrap() = true;
                }
            }
            None => {
                if *self.room_ecrite.lock().unwrap() {
                    let _ = api(reqwest::Method::DELETE, &format!("retro_rooms?user_id=eq.{}", s.user_id)).send().await;
                    *self.room_ecrite.lock().unwrap() = false;
                }
            }
        }

        // 4. L'avatar (s'il a changé), les épinglés (s'ils ont changé), le carnet.
        let avatar = serde_json::to_value(retro.avatar()).unwrap_or(Value::Null);
        let empreinte = avatar.to_string();
        if self.avatar_envoye.lock().unwrap().as_deref() != Some(empreinte.as_str()) {
            let r = api(reqwest::Method::PATCH, &format!("profiles?id=eq.{}", s.user_id))
                .header("Prefer", "return=minimal")
                .json(&json!({ "avatar_retro": avatar }))
                .send()
                .await;
            if matches!(&r, Ok(r) if r.status().is_success()) {
                *self.avatar_envoye.lock().unwrap() = Some(empreinte);
            }
        }
        let favoris = self.favoris.lock().unwrap().take();
        if let Some(favoris) = favoris {
            let effaces = api(reqwest::Method::DELETE, &format!("retro_favoris?user_id=eq.{}", s.user_id)).send().await;
            let lignes: Vec<Value> = favoris
                .iter()
                .map(|(c, t)| json!({ "user_id": s.user_id, "console": c, "titre": t.chars().take(120).collect::<String>() }))
                .collect();
            let ok = matches!(&effaces, Ok(r) if r.status().is_success())
                && (lignes.is_empty()
                    || matches!(api(reqwest::Method::POST, "retro_favoris?on_conflict=user_id,console,titre")
                        .header("Prefer", "resolution=ignore-duplicates,return=minimal")
                        .json(&lignes)
                        .send()
                        .await, Ok(r) if r.status().is_success()));
            if !ok {
                // Réessayer au prochain passage (sauf si la page a déjà envoyé plus récent).
                let mut f = self.favoris.lock().unwrap();
                if f.is_none() {
                    *f = Some(favoris);
                }
            }
        }
        let a_envoyer = self.lire_carnet_a_envoyer();
        if !a_envoyer.is_empty() {
            let lignes: Vec<Value> = a_envoyer
                .iter()
                .map(|n| json!({ "user_id": s.user_id, "console": n.console, "titre": n.titre, "texte": n.texte,
                    "ecrit_le": iso(n.quand_ms / 1000), "client_id": format!("carnet-{}", n.quand_ms) }))
                .collect();
            let r = api(reqwest::Method::POST, "retro_carnet?on_conflict=user_id,client_id")
                .header("Prefer", "resolution=ignore-duplicates,return=minimal")
                .json(&lignes)
                .send()
                .await;
            if matches!(&r, Ok(r) if r.status().is_success()) {
                // Une note écrite pendant l'envoi reste dans la file.
                let restantes: Vec<NoteAEnvoyer> = self.lire_carnet_a_envoyer().into_iter().filter(|n| !a_envoyer.iter().any(|e| e.quand_ms == n.quand_ms)).collect();
                self.ecrire_carnet_a_envoyer(&restantes);
            }
        }

        // 5. La bande en ligne, pour « La bande » et la plaza, et son carnet.
        let recent = encoder(&iso(maintenant().saturating_sub(ANNONCE_PERIMEE_S)));
        let lire = |chemin: String| api(reqwest::Method::GET, &chemin).send();
        let (presences, rooms, profils) = (
            lire(format!("presences?select=user_id,title&vu_a=gte.{recent}")).await,
            lire(format!("retro_rooms?select=user_id,titre,lien,joueurs,places&vu_a=gte.{recent}")).await,
            lire("profiles?select=id,username".into()).await,
        );
        let json_de = |r: Result<reqwest::Response, reqwest::Error>| async move {
            match r {
                Ok(r) if r.status().is_success() => r.json::<Vec<Value>>().await.unwrap_or_default(),
                _ => Vec::new(),
            }
        };
        let (presences, rooms, profils) = (json_de(presences).await, json_de(rooms).await, json_de(profils).await);
        let notes = json_de(lire("retro_carnet?select=user_id,console,titre,texte,ecrit_le&order=ecrit_le.desc&limit=400".into()).await).await;
        if !notes.is_empty() || !profils.is_empty() {
            let mut bande: Vec<NoteBande> = notes.iter().filter_map(|n| note_de_la_bande(n, &profils)).collect();
            // Les notes pas encore parties restent visibles.
            let moi = self.session.lock().unwrap().as_ref().and_then(|s| s.pseudo.clone()).unwrap_or_else(|| retro.pseudo());
            for n in self.lire_carnet_a_envoyer() {
                bande.push(NoteBande { console: n.console.dossier().into(), titre: n.titre, note: carnet::Note { quand_ms: n.quand_ms, auteur: moi.clone(), texte: n.texte } });
            }
            *self.carnet_bande.lock().unwrap() = bande;
        }
        let potes = assembler_la_bande(&s.user_id, &presences, &rooms, &profils);
        let moi = self.session.lock().unwrap().as_ref().and_then(|s| s.pseudo.clone());
        retro.noter_squad(moi, potes);
        let _ = app.emit("retro-squad", ());
        Ok(())
    }
}

fn session_depuis(v: &Value) -> Option<Session> {
    Some(Session {
        access_token: v["access_token"].as_str()?.into(),
        refresh_token: v["refresh_token"].as_str()?.into(),
        expire_a: maintenant() + v["expires_in"].as_u64().unwrap_or(3600),
        user_id: v["user"]["id"].as_str()?.into(),
        pseudo: None,
        membre: None,
    })
}

/// Une note du carnet lue sur le site, avec le nom de son auteur.
fn note_de_la_bande(n: &Value, profils: &[Value]) -> Option<NoteBande> {
    let auteur = profils.iter().find(|p| p["id"] == n["user_id"]).and_then(|p| p["username"].as_str()).unwrap_or("Quelqu’un");
    Some(NoteBande {
        console: n["console"].as_str()?.into(),
        titre: n["titre"].as_str()?.into(),
        note: carnet::Note { quand_ms: depuis_iso(n["ecrit_le"].as_str()?)? * 1000, auteur: auteur.into(), texte: n["texte"].as_str()?.into() },
    })
}

/// « 2026-12-01T20:00:00(.fff)(+00:00|Z) » → secondes depuis 1970 (UTC).
fn depuis_iso(t: &str) -> Option<u64> {
    let n = |a: usize, b: usize| t.get(a..b)?.parse::<i64>().ok();
    let (a, m, j, h, mi, se) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    let (a2, m2) = if m <= 2 { (a - 1, m + 9) } else { (a, m - 3) };
    let ere = a2.div_euclid(400);
    let ade = a2 - ere * 400;
    let jda = (153 * m2 + 2) / 5 + j - 1;
    let jde = ade * 365 + ade / 4 - ade / 100 + jda;
    let jours = ere * 146097 + jde - 719468;
    u64::try_from(jours * 86400 + h * 3600 + mi * 60 + se).ok()
}

/// Les potes en ligne : ce qu'ils jouent, et leur room s'ils en ont une.
fn assembler_la_bande(moi: &str, presences: &[Value], rooms: &[Value], profils: &[Value]) -> Vec<PoteEnLigne> {
    let nom = |id: &str| {
        profils.iter().find(|p| p["id"] == id).and_then(|p| p["username"].as_str()).unwrap_or("Quelqu’un").to_string()
    };
    let mut potes: Vec<(String, PoteEnLigne)> = Vec::new();
    let mut pote = |id: &str| -> usize {
        if let Some(i) = potes.iter().position(|(x, _)| x == id) {
            return i;
        }
        potes.push((id.to_string(), PoteEnLigne { pseudo: nom(id), ..Default::default() }));
        potes.len() - 1
    };
    let mut index = Vec::new();
    for p in presences {
        let Some(id) = p["user_id"].as_str().filter(|id| *id != moi) else { continue };
        index.push((pote(id), Some(p["title"].as_str().unwrap_or_default().to_string()), None));
    }
    for r in rooms {
        let Some(id) = r["user_id"].as_str().filter(|id| *id != moi) else { continue };
        index.push((pote(id), None, Some(r.clone())));
    }
    for (i, titre, room) in index {
        let p = &mut potes[i].1;
        if titre.is_some() {
            p.titre = titre;
        }
        if let Some(r) = room {
            p.room_titre = r["titre"].as_str().map(String::from);
            p.room_lien = r["lien"].as_str().map(String::from);
            p.room_joueurs = r["joueurs"].as_u64().map(|n| n as usize);
            p.room_places = r["places"].as_u64().map(|n| n as usize);
        }
    }
    potes.into_iter().map(|(_, p)| p).collect()
}

/// La boucle de fond : un passage toutes les 45 secondes quand on est connecté.
pub fn demarrer(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || loop {
        let log = app.state::<Arc<SquadLog>>().inner().clone();
        if log.session.lock().unwrap().is_some() {
            let _ = tauri::async_runtime::block_on(log.passer(&app));
        }
        std::thread::sleep(ENTRE_DEUX_PASSAGES);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_iso() {
        assert_eq!(iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso(1_796_083_200), "2026-12-01T00:00:00Z");
        assert_eq!(iso(951_782_400), "2000-02-29T00:00:00Z");
    }

    #[test]
    fn dates_iso_relues() {
        for t in [0, 951_782_400, 1_796_083_200, 1_796_169_599] {
            assert_eq!(depuis_iso(&iso(t)), Some(t));
        }
        assert_eq!(depuis_iso("2026-12-01T20:00:00+00:00"), Some(1_796_083_200 + 72_000));
        assert_eq!(depuis_iso("2026-12-01T20:00:00.123456+00:00"), Some(1_796_083_200 + 72_000));
        assert_eq!(depuis_iso("n'importe quoi"), None);
    }

    #[test]
    fn carnet_complete_sans_doublon() {
        let log = SquadLog::charger(None);
        let note = |q: u64, a: &str, t: &str| carnet::Note { quand_ms: q, auteur: a.into(), texte: t.into() };
        *log.carnet_bande.lock().unwrap() = vec![
            NoteBande { console: "gamecube".into(), titre: "The Wind Waker".into(), note: note(3_000_000, "Bront", "Boss battu") },
            NoteBande { console: "gamecube".into(), titre: "the wind waker".into(), note: note(1_030_000, "Swift", "Temple fini") },
            NoteBande { console: "wii".into(), titre: "The Wind Waker".into(), note: note(5_000_000, "X", "Autre console") },
        ];
        let locales = vec![note(1_000_000, "Swift", "Temple fini")];
        let l = log.completer_carnet(locales.clone(), Some(Console::Gamecube), "The Wind Waker");
        assert_eq!(l.iter().map(|n| n.texte.as_str()).collect::<Vec<_>>(), ["Boss battu", "Temple fini"]);
        assert_eq!(log.completer_carnet(locales, None, "The Wind Waker").len(), 1);
    }

    #[test]
    fn base64url_sans_remplissage() {
        assert_eq!(base64url(b"f"), "Zg");
        assert_eq!(base64url(b"fo"), "Zm8");
        assert_eq!(base64url(b"foo"), "Zm9v");
        // L'exemple de la RFC 7636 (PKCE).
        let v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(base64url(&Sha256::digest(v.as_bytes())), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn adresse_de_connexion() {
        let (url, etat, verif) = preparer_connexion("discord").unwrap();
        assert!(etat.len() >= 32 && verif.len() >= 43);
        assert!(url.contains("provider=discord") && url.contains("code_challenge_method=s256"));
        assert!(url.contains(&encoder(&format!("{SITE}/auth/callback?app={etat}"))));
        assert!(preparer_connexion("github").is_err());
    }

    #[test]
    fn la_bande_sans_moi() {
        let presences = vec![json!({"user_id": "a", "title": "Mario Kart 64 (Nintendo 64)"}), json!({"user_id": "moi", "title": "x"})];
        let rooms = vec![json!({"user_id": "a", "titre": "MK64", "lien": "squadretro://rejoindre?x", "joueurs": 2, "places": 4})];
        let profils = vec![json!({"id": "a", "username": "Bront"})];
        let b = assembler_la_bande("moi", &presences, &rooms, &profils);
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].pseudo, "Bront");
        assert_eq!(b[0].room_places, Some(4));
        assert_eq!(b[0].titre.as_deref(), Some("Mario Kart 64 (Nintendo 64)"));
    }
}

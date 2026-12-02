//! SQUAD//RETRO, l'appli : tous les émulateurs réunis derrière un seul menu,
//! pensé comme celui d'une console (profils avec avatar, jaquettes, plaza,
//! jeu en ligne). Elle marche entièrement seule ; un compte SQUAD//LOG,
//! facultatif, la branche au site de la bande (parties, présence, rooms).
//!
//! - retro.rs : l'état de l'appli autour du moteur (dépôt parent, `squad_retro`)
//! - retro/public.rs : ce que la version publique ajoute (rangement, import,
//!   relais, carnet, clips, coop à distance…)
//! - retro_commandes.rs : les commandes de la page pour ces ajouts
//! - serveur_local.rs : le téléphone comme manette et l'overlay OBS
//!
//! La page (dist/retro.html) n'appelle que les commandes déclarées dans
//! build.rs et autorisées dans capabilities/retro.json.

mod retro;
mod retro_commandes;
mod serveur_local;
mod squadlog;
mod encyclopedie;

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use std::time::Duration;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_updater::UpdaterExt;

type EtatRetro<'a> = tauri::State<'a, std::sync::Arc<retro::Retro>>;

/// La fenêtre unique de l'appli.
const RETRO: &str = "retro";

/// Où l'appli range ses données. En mode portable (un fichier `portable.txt`
/// à côté de l'exécutable, pour une clé USB), tout va dans le dossier
/// `SQUAD-RETRO-donnees` à côté de lui ; sinon dans le dossier habituel de Windows.
fn dossier_donnees(app: &AppHandle) -> Option<std::path::PathBuf> {
    let a_cote = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf()));
    if let Some(d) = a_cote.filter(|d| d.join("portable.txt").is_file()) {
        return Some(d.join("SQUAD-RETRO-donnees"));
    }
    app.path().app_data_dir().ok()
}

/// Au tout premier lancement : Retro vivait avant dans l'appli SQUAD (dossier
/// « fr.squad.desktop »). Ses données (profils, fiches, émulateurs, réglages)
/// sont recopiées ici, une seule fois ; l'ancien dossier n'est pas touché.
fn reprendre_anciennes_donnees(nouveau: &std::path::Path) -> Option<usize> {
    if nouveau.join("retro.json").exists() || nouveau.join("reprise-faite.txt").exists() {
        return None;
    }
    let ancien = nouveau.parent()?.join("fr.squad.desktop");
    if !ancien.join("retro.json").is_file() {
        return None;
    }
    std::fs::create_dir_all(nouveau).ok()?;
    let mut n = 0;
    if std::fs::copy(ancien.join("retro.json"), nouveau.join("retro.json")).is_ok() {
        n += 1;
    }
    n += copier_dossier(&ancien.join("retro"), &nouveau.join("retro"));
    let _ = std::fs::write(nouveau.join("reprise-faite.txt"), format!("Données reprises de {} ({n} fichiers).\n", ancien.display()));
    Some(n)
}

fn copier_dossier(de: &std::path::Path, vers: &std::path::Path) -> usize {
    let Ok(entrees) = std::fs::read_dir(de) else { return 0 };
    let _ = std::fs::create_dir_all(vers);
    let mut n = 0;
    for e in entrees.flatten() {
        let (source, cible) = (e.path(), vers.join(e.file_name()));
        match e.file_type() {
            Ok(t) if t.is_dir() => n += copier_dossier(&source, &cible),
            Ok(t) if t.is_file() && !cible.exists() && std::fs::copy(&source, &cible).is_ok() => n += 1,
            _ => {}
        }
    }
    n
}

fn ouvrir_retro(app: &AppHandle) -> tauri::Result<()> {
    if let Some(fenetre) = app.get_webview_window(RETRO) {
        let _ = fenetre.unminimize();
        let _ = fenetre.show();
        let _ = fenetre.set_focus();
        return Ok(());
    }
    WebviewWindowBuilder::new(app, RETRO, WebviewUrl::App("retro.html".into()))
        .title("SQUAD//RETRO")
        .inner_size(1280.0, 820.0)
        .min_inner_size(900.0, 560.0)
        .center()
        .build()?;
    Ok(())
}

/// Un lien d'invitation (squadretro://… ou la page web de l'invitation)
/// arrive : la fenêtre s'ouvre et la page propose de rejoindre la room.
fn envoyer_invitation(app: &AppHandle, lien: &str) -> Result<(), String> {
    // « squadretro://ouvrir » (le bouton de l'appli SQUAD) ouvre seulement la fenêtre.
    if lien.trim_end_matches('/') == "squadretro://ouvrir" {
        return ouvrir_retro(app).map_err(|e| e.to_string());
    }
    let lien = squad_retro::netplay::Invitation::lire_partout(lien)
        .map_err(|_| "Ce lien n'est pas une invitation SQUAD//RETRO.".to_string())?
        .lien();
    ouvrir_retro(app).map_err(|e| e.to_string())?;
    // La fenêtre vient peut-être de s'ouvrir : on lui laisse le temps d'écouter.
    let app2 = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let _ = app2.emit("retro-invitation", lien);
    });
    Ok(())
}

const PREMIERE_RECHERCHE: std::time::Duration = std::time::Duration::from_secs(20);
const ENTRE_DEUX_RECHERCHES: std::time::Duration = std::time::Duration::from_secs(3600);
const NOUVEL_ESSAI: std::time::Duration = std::time::Duration::from_secs(120);

/// Les mises à jour de l'appli elle-même, jamais pendant une partie.
fn demarrer_les_mises_a_jour(app: &AppHandle) {
    if cfg!(debug_assertions) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(PREMIERE_RECHERCHE);
        loop {
            let un_jeu_tourne = app.state::<std::sync::Arc<retro::Retro>>().en_cours().is_some();
            let mut joint = true;
            if !un_jeu_tourne {
                tauri::async_runtime::block_on(async {
                    let Ok(updater) = app.updater() else { return };
                    match updater.check().await {
                        Ok(Some(mise_a_jour)) => {
                            let _ = mise_a_jour.download_and_install(|_, _| {}, || {}).await;
                        }
                        Ok(None) => {}
                        Err(_) => joint = false,
                    }
                });
            }
            std::thread::sleep(if joint { ENTRE_DEUX_RECHERCHES } else { NOUVEL_ESSAI });
        }
    });
}

// ----- Les commandes de la page -----

/// Toutes les parties finies (statistiques avancées, collections).
#[tauri::command]
fn retro_historique(retro: EtatRetro<'_>) -> Vec<retro::PartieVisible> {
    retro.historique_visible()
}

/// Un point de reprise pour la page : la capture est jointe en data: URL.
#[derive(serde::Serialize)]
struct PointVisible {
    emplacement: Option<u8>,
    quand_ms: u64,
    image: Option<String>,
}

#[tauri::command]
fn retro_points_de_reprise(retro: EtatRetro<'_>, chemin: String) -> Result<Vec<PointVisible>, String> {
    use base64::Engine;
    Ok(retro
        .points_de_reprise(&chemin)?
        .into_iter()
        .map(|p| PointVisible {
            emplacement: p.emplacement,
            quand_ms: p.quand_ms,
            image: p
                .image
                .and_then(|i| std::fs::read(i).ok())
                .filter(|o| o.len() < 4_000_000)
                .map(|o| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(o))),
        })
        .collect())
}

/// « Reprendre ici » : lance le jeu sur un emplacement de sauvegarde d'état.
#[tauri::command]
fn retro_lancer_depuis(app: AppHandle, retro: EtatRetro<'_>, chemin: String, emplacement: u8) -> Result<(), String> {
    retro.lancer_depuis(&chemin, emplacement, Some(app))
}

/// La fiche encyclopédique d'un jeu (cherchée en ligne la première fois).
#[tauri::command]
async fn retro_encyclopedie(app: AppHandle, console: squad_retro::Console, titre: String) -> Result<Option<encyclopedie::Entree>, String> {
    let enc = app.state::<std::sync::Arc<encyclopedie::Encyclopedie>>().inner().clone();
    enc.fiche(console, &titre).await
}

/// Année et genres des jeux déjà connus (frise, collections).
#[tauri::command]
fn retro_encyclopedie_resumes(enc: tauri::State<'_, std::sync::Arc<encyclopedie::Encyclopedie>>) -> std::collections::BTreeMap<String, encyclopedie::Resume> {
    enc.resumes()
}

/// Complète en arrière-plan l'encyclopédie de toute la bibliothèque ; la page
/// reçoit « retro-encyclopedie » ({ fait, total, fini }).
#[tauri::command]
fn retro_completer_encyclopedie(app: AppHandle, jeux: Vec<(squad_retro::Console, String)>) {
    let enc = app.state::<std::sync::Arc<encyclopedie::Encyclopedie>>().inner().clone();
    std::thread::spawn(move || {
        let r = enc.completer(jeux, |fait, total| {
            let _ = app.emit("retro-encyclopedie", serde_json::json!({ "fait": fait, "total": total, "fini": false }));
        });
        let _ = app.emit("retro-encyclopedie", serde_json::json!({ "fini": true, "trouves": r.as_ref().ok(), "erreur": r.err() }));
    });
}

/// Le branchement à SQUAD//LOG : connecté ou non, en attente du navigateur.
#[tauri::command]
fn retro_log_etat(log: tauri::State<'_, std::sync::Arc<squadlog::SquadLog>>) -> squadlog::EtatLog {
    log.etat()
}

/// Ouvre la connexion SQUAD//LOG dans le navigateur (Discord ou Google) ;
/// la page reçoit « retro-log » quand c'est fini.
#[tauri::command]
fn retro_log_connecter(app: AppHandle, fournisseur: String) -> Result<(), String> {
    squadlog::SquadLog::connecter(&app, &fournisseur)
}

#[tauri::command]
fn retro_log_deconnecter(app: AppHandle, log: tauri::State<'_, std::sync::Arc<squadlog::SquadLog>>) {
    log.deconnecter();
    app.state::<std::sync::Arc<retro::Retro>>().noter_squad(None, Vec::new());
    let _ = app.emit("retro-squad", ());
}

/// Lire la bande depuis la fenêtre SQUAD//RETRO.
#[tauri::command]
fn retro_squad_en_ligne(retro: EtatRetro<'_>) -> Vec<retro::PoteEnLigne> {
    retro.squad()
}

/// « Rejoindre » une room depuis le site : ouvre SQUAD//RETRO sur l'invitation.
#[tauri::command]
fn retro_ouvrir_invitation(app: AppHandle, lien: String) -> Result<(), String> {
    envoyer_invitation(&app, &lien)
}

/// Tout l'état de SQUAD//RETRO : réglages, consoles prêtes ou non, versions.
#[tauri::command]
fn retro_etat(retro: EtatRetro<'_>) -> retro::EtatVisible {
    retro.etat()
}

/// Ouvre la fenêtre de Windows pour choisir le dossier des jeux rétro.
#[tauri::command]
async fn retro_choisir_dossier(app: AppHandle) -> Option<String> {
    let dossier = app
        .dialog()
        .file()
        .set_title("Le dossier de tes jeux rétro (avec nes, snes…)")
        .blocking_pick_folder()?;
    let chemin = dossier.into_path().ok()?;
    app.state::<std::sync::Arc<retro::Retro>>().choisir_dossier_jeux(&chemin);
    Some(chemin.to_string_lossy().into_owned())
}

/// Utiliser un RetroArch déjà installé (ou revenir à celui de SQUAD : `oublier`).
#[tauri::command]
async fn retro_choisir_retroarch(app: AppHandle, oublier: Option<bool>) -> Option<String> {
    let retro = app.state::<std::sync::Arc<retro::Retro>>().inner().clone();
    if oublier.unwrap_or(false) {
        retro.choisir_retroarch(None);
        return None;
    }
    let fichier = app
        .dialog()
        .file()
        .set_title("RetroArch (retroarch.exe)")
        .add_filter("Programme", &["exe"])
        .blocking_pick_file()?;
    let chemin = fichier.into_path().ok()?;
    retro.choisir_retroarch(Some(&chemin));
    Some(chemin.to_string_lossy().into_owned())
}

#[tauri::command]
fn retro_choisir_pseudo(retro: EtatRetro<'_>, pseudo: String) {
    retro.choisir_pseudo(&pseudo)
}

#[tauri::command]
fn retro_enregistrer_compte(retro: EtatRetro<'_>, compte: squad_retro::avatar::Compte) -> Result<squad_retro::avatar::Compte, String> {
    retro.enregistrer_compte(compte)
}

#[tauri::command]
fn retro_supprimer_compte(retro: EtatRetro<'_>, id: String) {
    retro.supprimer_compte(&id)
}

#[tauri::command]
fn retro_choisir_compte(retro: EtatRetro<'_>, id: Option<String>) -> Result<(), String> {
    retro.choisir_compte(id.as_deref())
}

#[tauri::command]
fn retro_choisir_theme(retro: EtatRetro<'_>, theme: Option<String>, clair: bool, muet: bool, entrer_direct: bool) {
    retro.choisir_theme(theme, clair, muet, entrer_direct)
}

#[tauri::command]
async fn retro_connexion_ra(app: AppHandle, utilisateur: String, mot_de_passe: String, hardcore: bool) -> Result<String, String> {
    let retro = app.state::<std::sync::Arc<retro::Retro>>().inner().clone();
    retro.connexion_ra(utilisateur, mot_de_passe, hardcore).await
}

#[tauri::command]
fn retro_ra_classement_reglages(retro: EtatRetro<'_>, cle: Option<String>, bande: Vec<String>) -> Result<(), String> {
    retro.reglages_classement_ra(cle, bande)
}

#[tauri::command]
async fn retro_ra_classement(app: AppHandle) -> Result<Vec<squad_retro::succes::Joueur>, String> {
    let retro = app.state::<std::sync::Arc<retro::Retro>>().inner().clone();
    retro.classement_ra().await
}

#[tauri::command]
fn retro_reglage_ra(retro: EtatRetro<'_>, hardcore: Option<bool>, deconnecter: bool) {
    retro.reglage_ra(hardcore, deconnecter)
}

/// Choisir le dossier de synchronisation des sauvegardes (ou l'oublier).
#[tauri::command]
async fn retro_choisir_synchro(app: AppHandle, oublier: Option<bool>) -> Option<String> {
    let retro = app.state::<std::sync::Arc<retro::Retro>>().inner().clone();
    if oublier == Some(true) {
        retro.choisir_synchro(None);
        return None;
    }
    let dossier = app
        .dialog()
        .file()
        .set_title("Où synchroniser tes sauvegardes (NAS, Google Drive, OneDrive…)")
        .blocking_pick_folder()?;
    let chemin = dossier.into_path().ok()?;
    retro.choisir_synchro(Some(&chemin));
    Some(chemin.to_string_lossy().into_owned())
}

#[tauri::command]
fn retro_synchroniser(retro: EtatRetro<'_>) -> Result<squad_retro::synchro::Bilan, String> {
    retro.synchroniser()
}

/// Ouvre un lien (salon Discord d'un jeu…) dans l'appli qui va avec.
#[tauri::command]
fn retro_ouvrir_lien(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let ok = url.starts_with("https://discord.com/") || url.starts_with("https://discord.gg/") || url.starts_with("discord://") || url.starts_with("https://www.google.com/search?") || url == squadlog::SITE || url.starts_with(&format!("{}/", squadlog::SITE)) || url.starts_with("https://fr.wikipedia.org/wiki/") || url.starts_with("https://en.wikipedia.org/wiki/")
        || url == "https://github.com/nefarius/ViGEmBus/releases/latest";
    if !ok {
        return Err("Seuls les liens Discord s'ouvrent depuis SQUAD//RETRO.".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn retro_enregistrer_fiche(retro: EtatRetro<'_>, console: squad_retro::Console, titre: String, fiche: retro::MaFiche) -> Result<retro::MaFiche, String> {
    retro.enregistrer_fiche(console, &titre, fiche)
}

#[tauri::command]
fn retro_options_mod(retro: EtatRetro<'_>, chemin: String) -> Option<(String, String, Vec<squad_retro::triches::OptionMod>)> {
    retro.options_mod(&chemin)
}

#[tauri::command]
async fn retro_avant_lancement(app: AppHandle, chemin: String) -> Result<Option<String>, String> {
    let retro = app.state::<std::sync::Arc<retro::Retro>>().inner().clone();
    retro.mettre_a_jour_avant(chemin).await
}

#[tauri::command]
fn retro_stats(retro: EtatRetro<'_>) -> retro::Stats {
    retro.stats()
}

#[tauri::command]
fn retro_dire(retro: EtatRetro<'_>, texte: String) -> Result<(), String> {
    retro.dire(&texte)
}

#[tauri::command]
fn retro_choisir_port(retro: EtatRetro<'_>, port: u8) -> Result<(), String> {
    retro.choisir_port(port)
}

#[tauri::command]
fn retro_exclure(retro: EtatRetro<'_>, pseudo: String) -> Result<(), String> {
    retro.exclure(&pseudo)
}

#[tauri::command]
fn retro_reserver(retro: EtatRetro<'_>, pseudo: String) -> Result<(), String> {
    retro.reserver(&pseudo)
}

#[tauri::command]
fn retro_croises(retro: EtatRetro<'_>) -> Vec<squad_retro::avatar::Croise> {
    retro.croises()
}

#[tauri::command]
fn retro_choisir_canal(retro: EtatRetro<'_>, canal: squad_retro::versions::Canal) {
    retro.choisir_canal(canal)
}

/// Scanne le dossier des jeux rétro : une fiche par jeu.
#[tauri::command]
async fn retro_bibliotheque(app: AppHandle) -> Result<Vec<retro::FicheVisible>, String> {
    let retro = app.state::<std::sync::Arc<retro::Retro>>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || retro.scanner())
        .await
        .map_err(|_| "Le scan a planté.".to_string())?
}

#[tauri::command]
fn retro_rechercher(retro: EtatRetro<'_>, texte: String) -> Vec<retro::FicheVisible> {
    retro.rechercher(&texte)
}

#[tauri::command]
fn retro_hasard(retro: EtatRetro<'_>, joueurs: Option<u8>, console: Option<squad_retro::Console>) -> Option<retro::FicheVisible> {
    retro.au_hasard(joueurs.unwrap_or(1), console)
}

#[tauri::command]
fn retro_reprendre(retro: EtatRetro<'_>) -> Vec<squad_retro::historique::Partie> {
    retro.reprendre()
}

#[tauri::command]
fn retro_doublons(retro: EtatRetro<'_>) -> Vec<Vec<String>> {
    retro.doublons()
}

/// Lance une version d'un jeu trouvée par le dernier scan.
#[tauri::command]
fn retro_lancer(app: AppHandle, retro: EtatRetro<'_>, chemin: String) -> Result<(), String> {
    retro.lancer(&chemin, None, Some(app))
}

/// Installe ou met à jour les émulateurs à la version validée.
#[tauri::command]
async fn retro_installer(app: AppHandle) -> Result<Vec<String>, String> {
    let retro = app.state::<std::sync::Arc<retro::Retro>>().inner().clone();
    let r = retro.clone().installer_tout(app).await;
    if let Err(e) = &r {
        retro.noter_erreur(e);
    }
    r
}

#[tauri::command]
fn retro_retour_arriere(retro: EtatRetro<'_>, nom: String) -> Result<String, String> {
    retro.retour_arriere(&nom)
}

#[tauri::command]
fn retro_integrite(retro: EtatRetro<'_>) -> std::collections::BTreeMap<String, Vec<String>> {
    retro.integrite()
}

/// L'assistant de première configuration d'une console.
#[tauri::command]
fn retro_assistant(retro: EtatRetro<'_>, console: squad_retro::Console) -> retro::Assistant {
    retro::assistant(&retro, console)
}

#[tauri::command]
fn retro_enregistrer_profil(retro: EtatRetro<'_>, profil: squad_retro::Profil) -> Result<(), String> {
    retro.enregistrer_profil(profil)
}

#[tauri::command]
fn retro_partie_test(retro: EtatRetro<'_>, console: squad_retro::Console) -> Result<String, String> {
    retro.partie_test(console)
}

#[tauri::command]
fn retro_arreter_partie_test(retro: EtatRetro<'_>) {
    retro.arreter_partie_test()
}

#[tauri::command]
fn retro_mods(retro: EtatRetro<'_>, chemin: String) -> Result<Vec<squad_retro::mods::ModRetro>, String> {
    retro.mods_pour(&chemin)
}

#[tauri::command]
async fn retro_installer_mod(app: AppHandle, id: String, chemin: String) -> Result<String, String> {
    let retro = app.state::<std::sync::Arc<retro::Retro>>().inner().clone();
    retro.installer_mod(id, chemin).await
}

#[tauri::command]
fn retro_mods_a_jour(retro: EtatRetro<'_>) -> Vec<squad_retro::mods::ModRetro> {
    retro.mods_a_jour()
}

#[tauri::command]
fn retro_mod_retour_arriere(retro: EtatRetro<'_>, id: String) -> Result<String, String> {
    retro.mod_retour_arriere(&id)
}

#[tauri::command]
fn retro_diagnostic(app: AppHandle, retro: EtatRetro<'_>) -> String {
    retro.diagnostic(&app.package_info().version.to_string())
}

/// Exporte tout (sauf les émulateurs) dans un fichier choisi.
#[tauri::command]
async fn retro_exporter(app: AppHandle) -> Result<Option<String>, String> {
    let Some(fichier) = app
        .dialog()
        .file()
        .set_title("Enregistrer la sauvegarde SQUAD//RETRO")
        .set_file_name("squad-retro-sauvegarde.zip")
        .add_filter("Sauvegarde", &["zip"])
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let chemin = fichier.into_path().map_err(|e| e.to_string())?;
    app.state::<std::sync::Arc<retro::Retro>>().exporter(&chemin)?;
    Ok(Some(chemin.to_string_lossy().into_owned()))
}

#[tauri::command]
async fn retro_restaurer(app: AppHandle) -> Result<Option<usize>, String> {
    let Some(fichier) = app
        .dialog()
        .file()
        .set_title("Restaurer une sauvegarde SQUAD//RETRO")
        .add_filter("Sauvegarde", &["zip"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let chemin = fichier.into_path().map_err(|e| e.to_string())?;
    app.state::<std::sync::Arc<retro::Retro>>().restaurer(&chemin).map(Some)
}

#[tauri::command]
async fn retro_convertir(app: AppHandle, chemin: String) -> Result<String, String> {
    let retro = app.state::<std::sync::Arc<retro::Retro>>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || retro.convertir(&chemin))
        .await
        .map_err(|_| "La compression a planté.".to_string())?
}

/// Ouvre le dossier des BIOS dans l'explorateur.
#[tauri::command]
fn retro_ouvrir_bios(retro: EtatRetro<'_>) -> Result<(), String> {
    let dossier = retro.etat().dossier_bios;
    let _ = std::fs::create_dir_all(&dossier);
    tauri_plugin_opener::open_path(&dossier, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn retro_heberger(
    app: AppHandle,
    retro: EtatRetro<'_>,
    chemin: String,
    max: Option<usize>,
    mot_de_passe: Option<String>,
    adresse: String,
) -> Result<String, String> {
    retro.heberger(app, &chemin, max.unwrap_or(4), mot_de_passe.filter(|m| !m.is_empty()), adresse)
}

#[tauri::command]
fn retro_rejoindre(app: AppHandle, retro: EtatRetro<'_>, lien: String, chemin: String, mot_de_passe: Option<String>, spectateur: Option<bool>) -> Result<(), String> {
    retro.rejoindre(app, &lien, &chemin, mot_de_passe.filter(|m| !m.is_empty()), spectateur.unwrap_or(false))
}

/// Lit un lien d'invitation (pour savoir quel jeu choisir avant de rejoindre).
#[tauri::command]
fn retro_lire_invitation(lien: String) -> Result<squad_retro::netplay::Invitation, String> {
    squad_retro::netplay::Invitation::lire_partout(&lien)
}

#[tauri::command]
fn retro_pret(retro: EtatRetro<'_>) -> Result<(), String> {
    retro.pret()
}

#[tauri::command]
fn retro_lancer_room(retro: EtatRetro<'_>) -> Result<u64, String> {
    retro.lancer_room()
}

#[tauri::command]
fn retro_quitter_room(retro: EtatRetro<'_>) {
    retro.quitter_room()
}

/// Le ping vers un hôte, et ce qu'il vaut pour jouer.
#[tauri::command]
async fn retro_ping(adresse: String, port: Option<u16>) -> Result<(u128, String), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let p = squad_retro::netplay::mesurer_ping(
            &adresse,
            port.unwrap_or(squad_retro::room_reseau::PORT_ROOM),
            Duration::from_secs(3),
        )?;
        Ok((p.as_millis(), squad_retro::netplay::qualite(p).to_string()))
    })
    .await
    .map_err(|_| "Le test a planté.".to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    tauri::Builder::default()
        // Une seule instance : un lien squadretro:// cliqué pendant que
        // l'appli tourne arrive dans celle-ci (via le plugin deep-link).
        .plugin(tauri_plugin_single_instance::init(|app, _arguments, _dossier| {
            let _ = ouvrir_retro(app);
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let donnees = dossier_donnees(app.handle());
            if let Some(d) = &donnees {
                reprendre_anciennes_donnees(d);
            }
            app.manage(std::sync::Arc::new(squadlog::SquadLog::charger(donnees.clone())));
            app.manage(std::sync::Arc::new(encyclopedie::Encyclopedie::charger(donnees.clone())));
            let retro = std::sync::Arc::new(retro::Retro::charger(donnees));
            app.manage(retro.clone());
            // Le téléphone comme manette et l'overlay OBS.
            app.manage(serveur_local::ServeurLocal::demarrer(retro));
            retro::demarrer_manettes(app.handle());
            ouvrir_retro(app.handle())?;
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                #[cfg(any(windows, target_os = "linux"))]
                let _ = app.deep_link().register_all();
                let h = app.handle().clone();
                app.deep_link().on_open_url(move |e| {
                    for u in e.urls() {
                        let _ = envoyer_invitation(&h, u.as_str());
                    }
                });
                // L'appli lancée par un clic sur un lien : il est déjà là.
                if let Ok(Some(liens)) = app.deep_link().get_current() {
                    for u in liens {
                        let _ = envoyer_invitation(app.handle(), u.as_str());
                    }
                }
            }
            demarrer_les_mises_a_jour(app.handle());
            squadlog::demarrer(app.handle());
            // Ctrl+Alt+C : le clip des 30 dernières secondes, en jeu.
            let _ = app.global_shortcut().on_shortcut("ctrl+alt+C", |app, _raccourci, evenement| {
                if evenement.state == ShortcutState::Pressed {
                    retro_commandes::faire_clip(app);
                }
            });
            // Ctrl+Alt+R : ramène la fenêtre, partout.
            let _ = app.global_shortcut().on_shortcut("ctrl+alt+R", |app, _raccourci, evenement| {
                if evenement.state == ShortcutState::Pressed {
                    let _ = ouvrir_retro(app);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            retro_historique,
            retro_points_de_reprise,
            retro_lancer_depuis,
            retro_encyclopedie,
            retro_encyclopedie_resumes,
            retro_completer_encyclopedie,
            retro_log_etat,
            retro_log_connecter,
            retro_log_deconnecter,
            retro_squad_en_ligne,
            retro_ouvrir_invitation,
            retro_etat,
            retro_choisir_dossier,
            retro_choisir_retroarch,
            retro_choisir_pseudo,
            retro_enregistrer_compte,
            retro_supprimer_compte,
            retro_choisir_compte,
            retro_choisir_theme,
            retro_connexion_ra,
            retro_ra_classement_reglages,
            retro_ra_classement,
            retro_reglage_ra,
            retro_choisir_synchro,
            retro_synchroniser,
            retro_ouvrir_lien,
            retro_enregistrer_fiche,
            retro_options_mod,
            retro_avant_lancement,
            retro_stats,
            retro_dire,
            retro_choisir_port,
            retro_exclure,
            retro_reserver,
            retro_croises,
            retro_choisir_canal,
            retro_bibliotheque,
            retro_rechercher,
            retro_hasard,
            retro_reprendre,
            retro_doublons,
            retro_lancer,
            retro_installer,
            retro_retour_arriere,
            retro_integrite,
            retro_assistant,
            retro_enregistrer_profil,
            retro_partie_test,
            retro_arreter_partie_test,
            retro_mods,
            retro_installer_mod,
            retro_mods_a_jour,
            retro_mod_retour_arriere,
            retro_diagnostic,
            retro_exporter,
            retro_restaurer,
            retro_convertir,
            retro_ouvrir_bios,
            retro_heberger,
            retro_rejoindre,
            retro_lire_invitation,
            retro_pret,
            retro_lancer_room,
            retro_quitter_room,
            retro_ping,
            retro_commandes::retro_activer_optionnel,
            retro_commandes::retro_batteries,
            retro_commandes::retro_carnet,
            retro_commandes::retro_log_favoris,
            retro_commandes::retro_chercher_import_dans,
            retro_commandes::retro_chercher_imports,
            retro_commandes::retro_choisir_a_ranger,
            retro_commandes::retro_cles_switch,
            retro_commandes::retro_clip,
            retro_commandes::retro_diffusion_accepter,
            retro_commandes::retro_diffusion_appairer,
            retro_commandes::retro_diffusion_arreter,
            retro_commandes::retro_diffusion_hote,
            retro_commandes::retro_diffusion_recevoir,
            retro_commandes::retro_ecrire_carnet,
            retro_commandes::retro_entrer_invite,
            retro_commandes::retro_etat_switch,
            retro_commandes::retro_guide_dump,
            retro_commandes::retro_importer,
            retro_commandes::retro_importer_sauvegarde_console,
            retro_commandes::retro_manette_communaute,
            retro_commandes::retro_ouvrir_clips,
            retro_commandes::retro_ouvrir_dossier_jeux,
            retro_commandes::retro_ouvrir_nextendo,
            retro_commandes::retro_plein_ecran,
            retro_commandes::retro_proposer_manette,
            retro_commandes::retro_proposer_reglages,
            retro_commandes::retro_ranger,
            retro_commandes::retro_ranger_comme,
            retro_commandes::retro_reglages_communaute,
            retro_commandes::retro_reglages_public,
            retro_commandes::retro_retirer_dossier,
            retro_commandes::retro_serveur_local,
            retro_commandes::retro_sortir_invite,
            retro_commandes::retro_verifier_dump,
            retro_commandes::retro_verifier_invitation,
        ])
        .run(tauri::generate_context!())
        .expect("SQUAD//RETRO n'a pas pu démarrer");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reprise_unique_sans_rien_effacer() {
        let racine = tempfile::tempdir().unwrap();
        let ancien = racine.path().join("fr.squad.desktop");
        let nouveau = racine.path().join("fr.squad.retro");
        std::fs::create_dir_all(ancien.join("retro/profils/p1")).unwrap();
        std::fs::write(ancien.join("retro.json"), "{}").unwrap();
        std::fs::write(ancien.join("retro/comptes.json"), "[]").unwrap();
        std::fs::write(ancien.join("retro/profils/p1/fiches.json"), "{}").unwrap();
        std::fs::write(ancien.join("reglages.json"), "{}").unwrap();
        assert_eq!(reprendre_anciennes_donnees(&nouveau), Some(3));
        assert!(nouveau.join("retro/profils/p1/fiches.json").is_file());
        // Ce qui n'est pas à Retro reste où il est, et l'ancien dossier est intact.
        assert!(!nouveau.join("reglages.json").exists());
        assert!(ancien.join("retro/comptes.json").is_file());
        // Une seule fois.
        assert_eq!(reprendre_anciennes_donnees(&nouveau), None);
    }

    #[test]
    fn pas_de_reprise_sans_ancienne_appli() {
        let racine = tempfile::tempdir().unwrap();
        assert_eq!(reprendre_anciennes_donnees(&racine.path().join("fr.squad.retro")), None);
    }
}

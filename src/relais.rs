//! Le relais : jouer sans ouvrir de ports. L'hôte et ses invités se
//! connectent tous les deux vers un petit serveur public (le relais), qui
//! fait passer les octets de l'un à l'autre. Personne n'a besoin de toucher
//! à sa box.
//!
//! Le relais ne transporte que la room (le salon, le chat, le « Prêt ») ;
//! la partie elle-même passe par le relais de RetroArch (MITM) ou l'UPnP de
//! Dolphin.
//!
//! Protocole, une ligne de texte puis des octets bruts :
//! - l'hôte ouvre une connexion de contrôle : `HOTE <code>` → `OK` ou `PRIS` ;
//!   le relais lui envoie ensuite `NOUVEAU <n>` à chaque invité ;
//! - pour chaque invité, l'hôte ouvre `DONNEES <code> <n>` ;
//! - un invité ouvre `CLIENT <code>` → `OK` puis le flux de la room, ou
//!   `ABSENT` si personne n'héberge ce code.
//!
//! Le binaire `squad-relais` fait tourner ce serveur (sur un NAS, un petit
//! serveur à 3 €…).

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Le port par défaut du relais.
pub const PORT_RELAIS: u16 = 47_700;
/// Combien de temps un invité attend que l'hôte réponde.
const ATTENTE: Duration = Duration::from_secs(10);
/// Une ligne de commande ne dépasse pas cette taille.
const LIGNE_MAX: usize = 128;

/// Lit une ligne octet par octet : rien de ce qui suit ne doit être avalé.
pub fn lire_ligne(flux: &mut TcpStream) -> io::Result<String> {
    let mut l = Vec::new();
    let mut o = [0u8; 1];
    loop {
        if flux.read(&mut o)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if o[0] == b'\n' {
            break;
        }
        l.push(o[0]);
        if l.len() > LIGNE_MAX {
            return Err(io::ErrorKind::InvalidData.into());
        }
    }
    Ok(String::from_utf8_lossy(&l).trim().to_string())
}

/// Fait passer les octets dans les deux sens jusqu'à ce que l'un ferme.
pub fn relier(a: TcpStream, b: TcpStream) {
    let (Ok(mut a2), Ok(mut b2)) = (a.try_clone(), b.try_clone()) else {
        return;
    };
    let (mut a, mut b) = (a, b);
    let t = thread::spawn(move || {
        let _ = io::copy(&mut a2, &mut b2);
        let _ = b2.shutdown(Shutdown::Both);
    });
    let _ = io::copy(&mut b, &mut a);
    let _ = a.shutdown(Shutdown::Both);
    let _ = t.join();
}

fn code_valide(code: &str) -> bool {
    (4..=64).contains(&code.len())
        && code
            .bytes()
            .all(|o| o.is_ascii_alphanumeric() || o == b'-' || o == b'_')
}

#[derive(Default)]
struct Etat {
    hotes: HashMap<String, TcpStream>,
    attente: HashMap<(String, u64), TcpStream>,
}

/// Le serveur relais.
pub struct Relais {
    ecoute: TcpListener,
    etat: Arc<Mutex<Etat>>,
    suivant: Arc<AtomicU64>,
}

impl Relais {
    pub fn ouvrir(port: u16) -> io::Result<Relais> {
        Ok(Relais {
            ecoute: TcpListener::bind(("0.0.0.0", port))?,
            etat: Arc::default(),
            suivant: Arc::new(AtomicU64::new(1)),
        })
    }

    pub fn port(&self) -> u16 {
        self.ecoute.local_addr().map(|a| a.port()).unwrap_or(0)
    }

    /// Sert pour toujours (un fil par connexion).
    pub fn servir(&self) {
        for flux in self.ecoute.incoming().flatten() {
            let etat = self.etat.clone();
            let suivant = self.suivant.clone();
            thread::spawn(move || {
                let _ = traiter(flux, etat, suivant);
            });
        }
    }
}

fn traiter(mut flux: TcpStream, etat: Arc<Mutex<Etat>>, suivant: Arc<AtomicU64>) -> io::Result<()> {
    flux.set_read_timeout(Some(ATTENTE))?;
    let ligne = lire_ligne(&mut flux)?;
    flux.set_read_timeout(None)?;
    let mots: Vec<&str> = ligne.split(' ').collect();
    match mots.as_slice() {
        ["HOTE", code] if code_valide(code) => {
            let code = code.to_string();
            {
                let mut e = etat.lock().unwrap();
                // Un hôte dont la connexion est morte libère son code.
                let vivant = e.hotes.get(&code).is_some_and(|h| {
                    h.peer_addr().is_ok()
                        && h.try_clone().and_then(|mut c| c.write_all(b"\n")).is_ok()
                });
                if vivant {
                    flux.write_all(b"PRIS\n")?;
                    return Ok(());
                }
                e.hotes.insert(code.clone(), flux.try_clone()?);
            }
            flux.write_all(b"OK\n")?;
            // On attend que l'hôte parte, puis on libère le code.
            let mut poubelle = [0u8; 64];
            while flux.read(&mut poubelle).map(|n| n > 0).unwrap_or(false) {}
            let mut e = etat.lock().unwrap();
            if e.hotes
                .get(&code)
                .is_some_and(|h| h.peer_addr().ok() == flux.peer_addr().ok())
            {
                e.hotes.remove(&code);
            }
            Ok(())
        }
        ["CLIENT", code] if code_valide(code) => {
            let n = suivant.fetch_add(1, Ordering::Relaxed);
            let annonce = {
                let mut e = etat.lock().unwrap();
                let Some(h) = e.hotes.get_mut(*code) else {
                    drop(e);
                    flux.write_all(b"ABSENT\n")?;
                    return Ok(());
                };
                let ok = h.write_all(format!("NOUVEAU {n}\n").as_bytes()).is_ok();
                if ok {
                    e.attente.insert((code.to_string(), n), flux.try_clone()?);
                }
                ok
            };
            if !annonce {
                flux.write_all(b"ABSENT\n")?;
                return Ok(());
            }
            // Si l'hôte n'a pas répondu à temps, on prévient l'invité.
            thread::sleep(ATTENTE);
            if let Some(mut f) = etat.lock().unwrap().attente.remove(&(code.to_string(), n)) {
                let _ = f.write_all(b"ABSENT\n");
            }
            Ok(())
        }
        ["DONNEES", code, n] => {
            let Ok(n) = n.parse::<u64>() else {
                return Ok(());
            };
            let invite = etat.lock().unwrap().attente.remove(&(code.to_string(), n));
            if let Some(mut invite) = invite {
                invite.write_all(b"OK\n")?;
                relier(flux, invite);
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Côté invité : se connecter à une room hébergée derrière le relais.
pub fn rejoindre(relais: &str, code: &str) -> Result<TcpStream, String> {
    let mut f =
        TcpStream::connect(adresse(relais)).map_err(|_| "Le relais ne répond pas.".to_string())?;
    f.write_all(format!("CLIENT {code}\n").as_bytes())
        .map_err(|e| e.to_string())?;
    f.set_read_timeout(Some(ATTENTE + Duration::from_secs(2)))
        .map_err(|e| e.to_string())?;
    let r = lire_ligne(&mut f).map_err(|_| "Le relais ne répond pas.".to_string())?;
    f.set_read_timeout(None).map_err(|e| e.to_string())?;
    match r.as_str() {
        "OK" => Ok(f),
        _ => Err("Cette room n'est plus ouverte.".into()),
    }
}

/// `hote` ou `hote:port`.
pub fn adresse(relais: &str) -> String {
    if relais
        .rsplit_once(':')
        .is_some_and(|(_, p)| p.parse::<u16>().is_ok())
    {
        relais.to_string()
    } else {
        format!("{relais}:{PORT_RELAIS}")
    }
}

/// Côté hôte : relie le relais à la room locale (127.0.0.1:port_local).
pub struct Tunnel {
    actif: Arc<AtomicBool>,
    controle: TcpStream,
}

impl Tunnel {
    pub fn ouvrir(relais: &str, code: &str, port_local: u16) -> Result<Tunnel, String> {
        if !code_valide(code) {
            return Err("Code de room invalide.".into());
        }
        let mut c = TcpStream::connect(adresse(relais))
            .map_err(|_| "Le relais ne répond pas.".to_string())?;
        c.write_all(format!("HOTE {code}\n").as_bytes())
            .map_err(|e| e.to_string())?;
        match lire_ligne(&mut c).map_err(|e| e.to_string())?.as_str() {
            "OK" => {}
            _ => return Err("Ce code de room est déjà utilisé sur le relais.".into()),
        }
        let actif = Arc::new(AtomicBool::new(true));
        let (relais, code, a) = (adresse(relais), code.to_string(), actif.clone());
        let mut lecture = c.try_clone().map_err(|e| e.to_string())?;
        thread::spawn(move || {
            while a.load(Ordering::Relaxed) {
                let Ok(l) = lire_ligne(&mut lecture) else {
                    break;
                };
                let Some(n) = l.strip_prefix("NOUVEAU ") else {
                    continue;
                };
                let (relais, code, n) = (relais.clone(), code.clone(), n.to_string());
                thread::spawn(move || {
                    let (Ok(mut d), Ok(local)) = (
                        TcpStream::connect(&relais),
                        TcpStream::connect(("127.0.0.1", port_local)),
                    ) else {
                        return;
                    };
                    if d.write_all(format!("DONNEES {code} {n}\n").as_bytes())
                        .is_ok()
                    {
                        relier(d, local);
                    }
                });
            }
        });
        Ok(Tunnel { actif, controle: c })
    }

    pub fn fermer(&self) {
        self.actif.store(false, Ordering::Relaxed);
        let _ = self.controle.shutdown(Shutdown::Both);
    }
}

impl Drop for Tunnel {
    fn drop(&mut self) {
        self.fermer();
    }
}

/// Côté invité, pour le jeu lui-même (RetroArch joue en TCP) : un port
/// local qui mène, par le relais, au RetroArch de l'hôte. L'invité dit à
/// RetroArch de se connecter à 127.0.0.1:`port`.
pub struct Passerelle {
    pub port: u16,
    actif: Arc<AtomicBool>,
}

impl Passerelle {
    pub fn ouvrir(relais: &str, code: &str) -> Result<Passerelle, String> {
        let ecoute = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let port = ecoute.local_addr().map_err(|e| e.to_string())?.port();
        let actif = Arc::new(AtomicBool::new(true));
        let (a, relais, code) = (actif.clone(), relais.to_string(), code.to_string());
        thread::spawn(move || {
            for local in ecoute.incoming().flatten() {
                if !a.load(Ordering::Relaxed) {
                    break;
                }
                let (relais, code) = (relais.clone(), code.clone());
                thread::spawn(move || {
                    if let Ok(distant) = rejoindre(&relais, &code) {
                        relier(local, distant);
                    }
                });
            }
        });
        Ok(Passerelle { port, actif })
    }
}

impl Drop for Passerelle {
    fn drop(&mut self) {
        self.actif.store(false, Ordering::Relaxed);
        // Débloque l'attente de connexion pour que le fil s'arrête.
        let _ = TcpStream::connect(("127.0.0.1", self.port));
    }
}

/// Le code du flux de jeu d'une room (à côté de celui du salon).
pub fn code_jeu(room: &str) -> String {
    format!("{room}-jeu")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;

    #[test]
    fn un_invite_parle_a_l_hote_par_le_relais() {
        let relais = Relais::ouvrir(0).unwrap();
        let adr = format!("127.0.0.1:{}", relais.port());
        thread::spawn(move || relais.servir());
        // La « room » locale de l'hôte : renvoie chaque ligne en majuscules.
        let room = TcpListener::bind("127.0.0.1:0").unwrap();
        let port_room = room.local_addr().unwrap().port();
        thread::spawn(move || {
            for f in room.incoming().flatten() {
                let mut w = f.try_clone().unwrap();
                for l in io::BufReader::new(f).lines().map_while(Result::ok) {
                    w.write_all(format!("{}\n", l.to_uppercase()).as_bytes())
                        .unwrap();
                }
            }
        });
        assert!(
            rejoindre(&adr, "room-1").is_err(),
            "personne n'héberge encore"
        );
        let tunnel = Tunnel::ouvrir(&adr, "room-1", port_room).unwrap();
        assert!(
            Tunnel::ouvrir(&adr, "room-1", port_room).is_err(),
            "code déjà pris"
        );
        let mut f = rejoindre(&adr, "room-1").unwrap();
        f.write_all(b"salut\n").unwrap();
        let mut l = String::new();
        io::BufReader::new(f).read_line(&mut l).unwrap();
        assert_eq!(l, "SALUT\n");
        // La passerelle locale mène au même endroit.
        let p = Passerelle::ouvrir(&adr, "room-1").unwrap();
        let mut g = TcpStream::connect(("127.0.0.1", p.port)).unwrap();
        g.write_all(b"jeu\n").unwrap();
        let mut l = String::new();
        io::BufReader::new(g).read_line(&mut l).unwrap();
        assert_eq!(l, "JEU\n");
        tunnel.fermer();
    }
}

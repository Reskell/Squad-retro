//! Synchroniser les sauvegardes avec un dossier choisi par la personne : un
//! partage du NAS, un dossier Google Drive, OneDrive ou Dropbox… Le plus
//! récent gagne, dans les deux sens ; rien n'est jamais supprimé. Ainsi les
//! sauvegardes suivent d'un PC à l'autre (et une copie dort sur le NAS).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Ce qu'une synchronisation a fait.
#[derive(Debug, Default, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Bilan {
    pub envoyes: usize,
    pub recus: usize,
}

fn fichiers(racine: &Path) -> Vec<PathBuf> {
    let mut l = Vec::new();
    let mut pile = vec![racine.to_path_buf()];
    while let Some(d) = pile.pop() {
        let Ok(entrees) = fs::read_dir(&d) else {
            continue;
        };
        for e in entrees.flatten() {
            let p = e.path();
            match e.file_type() {
                Ok(t) if t.is_dir() => pile.push(p),
                Ok(t) if t.is_file() => {
                    if let Ok(rel) = p.strip_prefix(racine) {
                        l.push(rel.to_path_buf());
                    }
                }
                _ => {}
            }
        }
    }
    l
}

fn date(p: &Path) -> Option<SystemTime> {
    fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// Copie en gardant la date de modification (sinon la copie paraîtrait plus
/// récente que l'original et repartirait dans l'autre sens).
fn copier(de: &Path, vers: &Path) -> io::Result<()> {
    if let Some(d) = vers.parent() {
        fs::create_dir_all(d)?;
    }
    let tmp = vers.with_extension("squad-tmp");
    fs::copy(de, &tmp)?;
    if let Some(t) = date(de) {
        let f = fs::File::options().write(true).open(&tmp)?;
        f.set_modified(t)?;
    }
    fs::rename(&tmp, vers)
}

/// Sens unique : copie de `source` vers `destination` chaque fichier absent
/// ou plus ancien à l'arrivée. Sert aux imports (anciens émulateurs) et à la
/// sauvegarde voyageuse. Retourne le nombre de fichiers copiés.
pub fn recevoir(source: &Path, destination: &Path) -> io::Result<usize> {
    let mut n = 0;
    for rel in fichiers(source) {
        if rel.extension().is_some_and(|e| e == "squad-tmp") {
            continue;
        }
        let (a, b) = (source.join(&rel), destination.join(&rel));
        let plus_recent = match (date(&a), date(&b)) {
            (Some(_), None) => true,
            (Some(ta), Some(tb)) => ta
                .duration_since(tb)
                .map(|d| d.as_secs() > 2)
                .unwrap_or(false),
            _ => false,
        };
        if plus_recent {
            copier(&a, &b)?;
            n += 1;
        }
    }
    Ok(n)
}

/// Copie un seul fichier en gardant sa date (pour les imports fichier par fichier).
pub fn copier_fichier(de: &Path, vers: &Path) -> io::Result<()> {
    copier(de, vers)
}

/// Synchronise `local` et `distant` : chaque fichier absent d'un côté y est
/// copié, chaque fichier plus récent d'un côté remplace l'autre (à deux
/// secondes près : certains partages arrondissent les dates).
pub fn synchroniser(local: &Path, distant: &Path) -> io::Result<Bilan> {
    let mut bilan = Bilan::default();
    if !local.exists() && !distant.exists() {
        return Ok(bilan);
    }
    fs::create_dir_all(distant)?;
    let mut tous = fichiers(local);
    for f in fichiers(distant) {
        if !tous.contains(&f) {
            tous.push(f);
        }
    }
    for rel in tous {
        if rel.extension().is_some_and(|e| e == "squad-tmp") {
            continue;
        }
        let (a, b) = (local.join(&rel), distant.join(&rel));
        match (date(&a), date(&b)) {
            (Some(_), None) => {
                copier(&a, &b)?;
                bilan.envoyes += 1;
            }
            (None, Some(_)) => {
                copier(&b, &a)?;
                bilan.recus += 1;
            }
            (Some(ta), Some(tb)) => {
                let ecart = |x: SystemTime, y: SystemTime| {
                    x.duration_since(y)
                        .map(|d| d.as_secs() > 2)
                        .unwrap_or(false)
                };
                if ecart(ta, tb) {
                    copier(&a, &b)?;
                    bilan.envoyes += 1;
                } else if ecart(tb, ta) {
                    copier(&b, &a)?;
                    bilan.recus += 1;
                }
            }
            (None, None) => {}
        }
    }
    Ok(bilan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn vieillir(p: &Path, secondes: u64) {
        let f = fs::File::options().write(true).open(p).unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(secondes))
            .unwrap();
    }

    #[test]
    fn le_plus_recent_gagne_dans_les_deux_sens() {
        let dir = tempfile::tempdir().unwrap();
        let (pc, nas) = (dir.path().join("pc"), dir.path().join("nas"));
        fs::create_dir_all(pc.join("snes")).unwrap();
        fs::create_dir_all(nas.join("gc")).unwrap();
        fs::write(pc.join("snes/smw.srm"), "pc").unwrap();
        fs::write(nas.join("gc/mp6.gci"), "nas").unwrap();
        let b = synchroniser(&pc, &nas).unwrap();
        assert_eq!(
            b,
            Bilan {
                envoyes: 1,
                recus: 1
            }
        );
        assert_eq!(fs::read_to_string(nas.join("snes/smw.srm")).unwrap(), "pc");
        assert_eq!(fs::read_to_string(pc.join("gc/mp6.gci")).unwrap(), "nas");
        // Rien n'a changé : rien ne bouge.
        assert_eq!(synchroniser(&pc, &nas).unwrap(), Bilan::default());
        // L'autre PC a joué plus tard : sa version revient ici.
        fs::write(nas.join("snes/smw.srm"), "autre pc").unwrap();
        vieillir(&pc.join("snes/smw.srm"), 3600);
        assert_eq!(
            synchroniser(&pc, &nas).unwrap(),
            Bilan {
                envoyes: 0,
                recus: 1
            }
        );
        assert_eq!(
            fs::read_to_string(pc.join("snes/smw.srm")).unwrap(),
            "autre pc"
        );
    }
}

//! Le clip des 30 dernières secondes. Pendant une partie, ffmpeg enregistre
//! l'écran en continu dans un petit tampon tournant (des morceaux de 5
//! secondes, les plus vieux écrasés). Sur le raccourci, les derniers
//! morceaux sont recollés en une vidéo, sans réencoder : c'est instantané.

use std::fs;
use std::path::{Path, PathBuf};

/// Durée d'un morceau du tampon, en secondes.
pub const MORCEAU_S: u32 = 5;
/// Nombre de morceaux gardés (45 s de marge pour un clip de 30 s).
pub const MORCEAUX: u32 = 9;

/// Les arguments de ffmpeg pour remplir le tampon (écran entier, 30 i/s).
pub fn arguments_tampon(tampon: &Path) -> Vec<String> {
    let motif = tampon.join("morceau%02d.mkv");
    [
        "-hide_banner",
        "-loglevel",
        "error",
        "-y",
        "-f",
        "gdigrab",
        "-framerate",
        "30",
        "-draw_mouse",
        "0",
        "-i",
        "desktop",
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-crf",
        "26",
        "-pix_fmt",
        "yuv420p",
        "-g",
        "30",
        "-f",
        "segment",
        "-segment_time",
        &MORCEAU_S.to_string(),
        "-segment_wrap",
        &MORCEAUX.to_string(),
        "-reset_timestamps",
        "1",
    ]
    .iter()
    .map(|s| s.to_string())
    .chain(std::iter::once(motif.to_string_lossy().into_owned()))
    .collect()
}

/// Les morceaux à recoller pour un clip de `secondes`, du plus ancien au
/// plus récent.
pub fn morceaux_du_clip(tampon: &Path, secondes: u32) -> Vec<PathBuf> {
    let mut l: Vec<(std::time::SystemTime, PathBuf)> = fs::read_dir(tampon)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "mkv"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    l.sort();
    let n = (secondes.div_ceil(MORCEAU_S) + 1) as usize;
    let debut = l.len().saturating_sub(n);
    l.into_iter().skip(debut).map(|(_, p)| p).collect()
}

/// Écrit la liste pour ffmpeg et retourne les arguments qui fabriquent le
/// clip `sortie` (format mp4, lisible partout).
pub fn arguments_clip(tampon: &Path, sortie: &Path, secondes: u32) -> Result<Vec<String>, String> {
    let morceaux = morceaux_du_clip(tampon, secondes);
    if morceaux.is_empty() {
        return Err(
            "Rien d'enregistré pour l'instant : le clip se prépare pendant que tu joues.".into(),
        );
    }
    let liste: String = morceaux
        .iter()
        .map(|p| format!("file '{}'\n", p.to_string_lossy().replace('\'', "'\\''")))
        .collect();
    let fichier = tampon.join("liste.txt");
    fs::write(&fichier, liste).map_err(|e| e.to_string())?;
    Ok([
        "-hide_banner",
        "-loglevel",
        "error",
        "-y",
        "-f",
        "concat",
        "-safe",
        "0",
        "-i",
    ]
    .iter()
    .map(|s| s.to_string())
    .chain([
        fichier.to_string_lossy().into_owned(),
        "-sseof".into(),
        format!("-{secondes}"),
        "-c".into(),
        "copy".into(),
        "-movflags".into(),
        "+faststart".into(),
        sortie.to_string_lossy().into_owned(),
    ])
    .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn garde_les_derniers_morceaux() {
        let d = tempfile::tempdir().unwrap();
        for i in 0..9 {
            let p = d.path().join(format!("morceau{i:02}.mkv"));
            fs::write(&p, b"x").unwrap();
            let f = fs::File::options().write(true).open(&p).unwrap();
            f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1000 + i))
                .unwrap();
        }
        let m = morceaux_du_clip(d.path(), 30);
        assert_eq!(m.len(), 7);
        assert!(m.last().unwrap().ends_with("morceau08.mkv"));
        let a = arguments_clip(d.path(), &d.path().join("clip.mp4"), 30).unwrap();
        assert!(a.contains(&"-30".to_string()));
        assert!(fs::read_to_string(d.path().join("liste.txt"))
            .unwrap()
            .contains("morceau08.mkv"));
        assert!(arguments_tampon(d.path()).contains(&"segment".to_string()));
        assert!(arguments_clip(&d.path().join("vide"), &d.path().join("c.mp4"), 30).is_err());
    }
}

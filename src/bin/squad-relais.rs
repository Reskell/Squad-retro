//! Le relais SQUAD//RETRO : à lancer sur une machine joignable depuis
//! Internet (NAS, petit serveur). Port par défaut 47700, ou le premier
//! argument : `squad-relais 47700`.

fn main() {
    let port = std::env::args()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or(squad_retro::relais::PORT_RELAIS);
    match squad_retro::relais::Relais::ouvrir(port) {
        Ok(r) => {
            println!("Relais SQUAD//RETRO à l'écoute sur le port {}.", r.port());
            r.servir();
        }
        Err(e) => {
            eprintln!("Impossible d'ouvrir le port {port} : {e}");
            std::process::exit(1);
        }
    }
}

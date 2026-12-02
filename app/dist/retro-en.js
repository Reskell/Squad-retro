// SQUAD//RETRO in English. The interface is written in French; when English
// is on, every text, placeholder and tooltip is swapped as it appears
// (a dictionary for fixed texts, patterns for texts with names and numbers).
// Anything not listed here stays in French: add it to the dictionary.
window.traduction = (() => {
  const D = {
    "Accueil": "Home", "Plaza": "Plaza", "Jouer en ligne": "Play online", "Mon profil rétro": "My retro profile", "Émulateurs": "Emulators", "Réglages": "Settings",
    "Consoles": "Consoles", "Rechercher un jeu sur toutes les consoles…": "Search a game on every console…", "Jeu au hasard": "Random game", "🎲 Au hasard": "🎲 Random",
    "Qui joue ?": "Who's playing?", "Nouveau profil": "New profile", "Modifier": "Edit", "Jouer en invité": "Play as guest", "Invité": "Guest",
    "Un profil temporaire pour un pote de passage : il s'efface en partant": "A temporary profile for a visiting friend: it's erased when they leave",
    "Bienvenue ! Crée ton profil": "Welcome! Create your profile", "Ton avatar te suit partout : à l'accueil, dans la plaza et dans les rooms de tes potes.": "Your avatar follows you everywhere: home, plaza and your friends' rooms.",
    "Pseudo": "Name", "Ton pseudo": "Your name", "Teint": "Skin", "Tenue": "Outfit", "Coiffure": "Hair", "Cheveux": "Hair colour", "Visage": "Face", "Yeux": "Eyes", "Bouche": "Mouth", "Accessoire": "Accessory",
    "Aucun": "None", "Aucune": "None", "Rond": "Round", "Ovale": "Oval", "Ovales": "Ovals", "Carré": "Square", "Malin": "Sly", "Surprise": "Surprised", "Queue": "Ponytail", "C'est parti": "Let's go", "Annuler": "Cancel",
    "Quoi de neuf dans SQUAD//RETRO": "What's new in SQUAD//RETRO", "Super !": "Great!",
    "Toute ta bibliothèque": "Your whole library", "Tous": "All", "Finis": "Finished", "En cours": "Playing", "À faire": "To do", "Fini": "Finished", "favoris": "favourites",
    "★ Épinglés": "★ Pinned", "🎡 Roue de la fortune": "🎡 Wheel of fortune", "Roue de la fortune": "Wheel of fortune", "Mur de jaquettes": "Cover wall", "Inviter des potes": "Invite friends",
    "2 joueurs et +": "2 players +", "Au hasard : tous": "Random: all", "Ta plaza": "Your plaza", "Clique sur quelqu'un.": "Click someone.", "toi": "you",
    "La plaza montre toi, ta room, la bande connectée à SQUAD//LOG (en direct) et les potes croisés en ligne.": "The plaza shows you, your room, the crew online on SQUAD//LOG (live) and friends you met online.",
    "L'inviter à jouer": "Invite to play", "Rejoindre sa room": "Join their room",
    "Jouer": "Play", "▶ Jouer": "▶ Play", "Ma fiche": "My sheet", "Réglages du jeu": "Game settings", "Codes": "Codes", "Commandes": "Controls", "Carnet": "Journal", "Fermer": "Close",
    "Favori épinglé en haut de l'accueil": "Favourite pinned at the top of home", "Épinglé en haut de l'accueil.": "Pinned at the top of home.", "Retiré des favoris.": "Removed from favourites.",
    "Étiquettes": "Tags", "Collections": "Collections", "Salon Discord": "Discord channel", "Le salon vocal de la bande pour ce jeu": "The crew's voice channel for this game",
    "coop, soirée, nostalgie…": "co-op, party, nostalgia…", "Soirée party, Coop 4 joueurs…": "Party night, 4-player co-op…", "Où j'en suis, mots de passe, astuces…": "Where I'm at, passwords, tips…",
    "https://discord.com/channels/… (s'ouvre au lancement)": "https://discord.com/channels/… (opens at launch)", "Enregistrer": "Save", "Astuces et solutions ↗": "Tips and walkthroughs ↗", "Fiche enregistrée.": "Sheet saved.",
    "Ces réglages ne valent que pour ce jeu et ce profil ; le reste suit la console.": "These settings apply to this game and profile only; the rest follows the console.",
    "Image": "Picture", "Comme la console": "Like the console", "Oui": "Yes", "Non": "No", "Écran large 16:9": "Widescreen 16:9", "Rembobinage": "Rewind", "Réduction de latence": "Lower input lag", "Vibration": "Rumble", "Volume": "Volume",
    "Remettre comme la console": "Reset to console", "Réglages de la communauté": "Community settings", "Essayer les réglages partagés": "Try shared settings", "Partager les miens": "Share mine",
    "Pixel net": "Sharp pixels", "Pixel net — les pixels bien carrés": "Sharp pixels — nice square pixels", "Lissé": "Smooth", "Lissé — image adoucie": "Smooth — softened picture",
    "Écran cathodique": "CRT screen", "Écran cathodique — comme sur la télé de l'époque": "CRT screen — like the TVs of the time",
    "Ajouter un code": "Add a code", "Nom du code (ex. Vies infinies)": "Code name (e.g. Infinite lives)", "Ajouter": "Add", "Supprimer": "Delete", "actif": "on", "Code ajouté et activé.": "Code added and enabled.",
    "Codes Gecko ou Action Replay (déchiffrés) : une ligne « XXXXXXXX YYYYYYYY » par ligne. Ils s'appliquent au prochain lancement.": "Gecko or Action Replay codes (decrypted): one “XXXXXXXX YYYYYYYY” per line. They apply at the next launch.",
    "Sur ta manette, pour ce jeu :": "On your controller, for this game:",
    "Partout : L1+R1+Start+Select (ou Échap) pour revenir au launcher, L3+R3 (ou F1) pour le menu rapide, Espace pour l'avance rapide.": "Everywhere: L1+R1+Start+Select (or Esc) back to the launcher, L3+R3 (or F1) quick menu, Space to fast-forward.",
    "On en est au temple du vent…": "We're at the wind temple…", "Noter": "Note", "Noté.": "Noted.", "Rien encore : note où vous en êtes pour la prochaine soirée.": "Nothing yet: note where you're at for next game night.",
    "Le carnet est partagé avec la bande par le dossier de synchronisation.": "The journal is shared with the crew through the sync folder.",
    "Choisis un dossier partagé (Réglages > Sauvegardes) pour que la bande voie ce carnet.": "Pick a shared folder (Settings > Saves) so the crew sees this journal.",
    "Tourne parfaitement": "Runs perfectly", "Pas encore testé": "Not tested yet", "Netplay testé": "Netplay tested", "Copie vérifiée": "Verified copy", "Version": "Version",
    "Ton profil rétro": "Your retro profile", "Tes jeux les plus joués": "Your most played games", "de jeu en tout": "played in total", "parties": "sessions", "jours de jeu": "days played", "plus longue partie": "longest session", "jeux finis": "games finished", "jeux à 100 %": "games at 100%", "Par console": "By console",
    "Héberger une partie": "Host a game", "Jeu": "Game", "Adresse": "Address", "Room": "Room", "Ton adresse (IP publique ou Tailscale)": "Your address (public IP or Tailscale)", "Inutile : tu passes par le relais": "Not needed: you go through the relay",
    "Mot de passe (facultatif)": "Password (optional)", "Mot de passe (si demandé)": "Password (if asked)", "Ouvrir la room": "Open the room", "Soirée en un clic": "One-click game night",
    "Ouvre la room, le salon Discord du jeu et l'annonce à la bande en une fois": "Opens the room, the game's Discord channel and tells the crew, in one go",
    "Tes potes doivent pouvoir te joindre : même réseau, Tailscale, ports 55435-55436 ouverts sur ta box, ou un relais (Réglages > Jeu en ligne).": "Your friends must reach you: same network, Tailscale, ports 55435-55436 open on your router, or a relay (Settings > Online play).",
    "Room ouverte : le lien d'invitation est copié, colle-le sur Discord.": "Room open: the invite link is copied, paste it on Discord.",
    "Soirée lancée : room ouverte, lien copié pour Discord, salon vocal ouvert, la bande la voit sur le site.": "Game night started: room open, link copied for Discord, voice channel open, the crew sees it on the site.",
    "Rejoindre une partie": "Join a game", "Colle le lien d'invitation": "Paste the invite link", "Ma version du jeu": "My version of the game", "Rejoindre": "Join", "👀 Regarder": "👀 Watch",
    "Regarder la partie sans jouer (consoles RetroArch)": "Watch without playing (RetroArch consoles)", "Connexion à la room…": "Connecting to the room…", "Vérification de ta version du jeu…": "Checking your version of the game…",
    "Invitation reçue : choisis ta version du jeu puis clique sur Rejoindre.": "Invite received: pick your version of the game, then click Join.",
    "Écris un message…": "Write a message…", "Envoyer": "Send", "Garder une place": "Hold a seat", "Pseudo d'un pote": "A friend's name", "Garder / libérer": "Hold / release",
    "Prêt / pas prêt": "Ready / not ready", "Lancer la partie": "Start the game", "Quitter la room": "Leave the room", "Prêt": "Ready", "Pas prêt": "Not ready", "Spectateur": "Spectator", "Retirer": "Remove", "Retirer de la room": "Remove from the room",
    "Ton port manette (joueur 1, 2…)": "Your controller port (player 1, 2…)", "C'est parti !": "Here we go!", "Copier le lien": "Copy link",
    "Profil": "Profile", "Avatar, pseudo, entrée": "Avatar, name, start", "Apparence": "Look", "Palettes, clair ou sombre": "Palettes, light or dark", "Son": "Sound", "Sons des menus": "Menu sounds",
    "Manettes": "Controllers", "Assistant par console": "Wizard per console", "Mises à jour": "Updates", "Stable ou Bêta": "Stable or Beta", "Bibliothèque": "Library", "Dossiers, doublons, compression": "Folders, duplicates, compression",
    "Sauvegardes": "Saves", "NAS, cloud, changer de PC": "NAS, cloud, new PC", "RetroAchievements": "RetroAchievements", "Succès et mode difficile": "Achievements and hardcore", "Diagnostic": "Diagnostics", "Rapport en un clic": "One-click report",
    "Ajouter des jeux": "Add games", "Ranger, importer, vérifier": "Sort, import, verify", "Jeu en ligne": "Online play", "Relais, sauvegarde partagée": "Relay, shared saves", "Téléphone manette": "Phone controller", "Un QR code et c'est parti": "Scan a QR code and play",
    "Coop à distance": "Remote co-op", "Wii U, DS, écran partagé": "Wii U, DS, screen sharing", "Clips et stream": "Clips and streaming", "30 secondes, overlay OBS": "30 seconds, OBS overlay", "Langue et TV": "Language and TV", "Français, English, mode TV": "Français, English, TV mode",
    "Modifier mon avatar": "Edit my avatar", "Créer mon profil": "Create my profile", "Changer de profil": "Switch profile", "Ce pseudo est celui que voient tes potes en room.": "This is the name your friends see in rooms.",
    "Au démarrage": "At startup", "Demander « Qui joue ? »": "Ask “Who's playing?”", "Entrer directement avec le dernier profil": "Go straight in with the last profile",
    "Palette": "Palette", "Luminosité": "Brightness", "Sombre": "Dark", "Clair": "Light", "Fond animé on/off": "Animated background on/off", "Sons des menus activés": "Menu sounds on", "Muet": "Muted", "Tester": "Test",
    "Aucune manette détectée.": "No controller detected.", "Configurée": "Set up", "Pas encore configurée": "Not set up yet", "Configurer": "Set up", "Reconfigurer": "Set up again",
    "Canal": "Channel", "Stable (recommandé)": "Stable (recommended)", "Bêta (pour tester avant la bande)": "Beta (test before the crew)", "celui installé par SQUAD": "the one installed by SQUAD", "Utiliser le mien…": "Use mine…", "Revenir à celui de SQUAD": "Back to SQUAD's", "Voir les émulateurs": "See emulators", "Pseudo en ligne": "Online name",
    "Dossier des jeux": "Games folder", "non choisi": "not chosen", "Choisir…": "Choose…", "BIOS": "BIOS", "Ouvrir": "Open", "Aucun doublon.": "No duplicates.", "Compresser": "Compress",
    "Images disque compressables sans perte (RVZ, CHD) :": "Disc images you can compress losslessly (RVZ, CHD):",
    "Se connecter": "Log in", "Se déconnecter": "Log out", "Mode difficile": "Hardcore mode", "Pseudo RetroAchievements": "RetroAchievements name", "Mot de passe": "Password", "Classement de la bande": "Crew leaderboard",
    "Clé d'API web": "Web API key", "La bande": "The crew", "Effacer la clé": "Delete key", "Clé effacée de ce PC.": "Key deleted from this PC.",
    "Ranger tout seul": "Automatic sorting", "Choisir des fichiers…": "Choose files…", "Reprendre mes jeux d'un autre émulateur": "Bring my games from another emulator",
    "Glisse des jeux (ou un dossier entier) n'importe où dans cette fenêtre : la console est reconnue, le jeu part dans le bon dossier avec ses pistes, et sa jaquette suit.": "Drop games (or a whole folder) anywhere in this window: the console is recognised, the game goes to the right folder with its tracks, and its cover follows.",
    "RetroArch, Dolphin ou EmuDeck : tes dossiers de jeux s'ajoutent à la bibliothèque (rien n'est déplacé) et tes sauvegardes sont recopiées.": "RetroArch, Dolphin or EmuDeck: your game folders join the library (nothing is moved) and your saves are copied.",
    "Chercher sur ce PC": "Search this PC", "Choisir le dossier…": "Choose the folder…", "Importer": "Import", "Recherche…": "Searching…", "Rien trouvé aux endroits habituels : choisis le dossier à la main.": "Nothing in the usual places: pick the folder yourself.",
    "Dossiers ajoutés à la bibliothèque :": "Folders added to the library:", "Sauvegardes de mes vraies consoles": "Saves from my real consoles", "Région": "Region", "Carte GameCube…": "GameCube card…", "Sauvegarde Wii…": "Wii save…",
    "Carte mémoire GameCube copiée avec Swiss ou GCMM (.raw), une sauvegarde seule (.gci), ou une sauvegarde Wii extraite par SaveGame Manager GX (dossier à 4 lettres).": "GameCube memory card copied with Swiss or GCMM (.raw), a single save (.gci), or a Wii save extracted by SaveGame Manager GX (4-letter folder).",
    "Copier mes propres jeux (dump)": "Copy my own games (dump)", "Console": "Console", "Vérifier un fichier…": "Verify a file…", "Dump intact": "Intact dump", "À confirmer": "To be confirmed", "Dump abîmé": "Damaged dump",
    "Ce format sert à plusieurs consoles : laquelle ?": "This format fits several consoles: which one?", "Ranger": "Sort", "Rangé": "Sorted", "Rangé.": "Sorted.", "Pas rangé": "Not sorted", "Rangement": "Sorting", "Rangement…": "Sorting…",
    "Les jaquettes arrivent toutes seules au prochain affichage.": "Covers show up on their own next time.", "Voir ma bibliothèque": "See my library", "Aucun jeu reconnu.": "No game recognised.", "Ce n'est pas un jeu reconnu.": "Not a recognised game.", "Quelle console ?": "Which console?",
    "Sans ouvrir de ports (relais)": "No port forwarding (relay)", "Relais": "Relay", "relais.exemple.fr ou 1.2.3.4:47700": "relay.example.com or 1.2.3.4:47700",
    "Avec un relais, tes potes te rejoignent sans rien toucher à ta box : la room et la partie (consoles RetroArch) passent par lui. Le relais est un petit programme (squad-relais) à lancer sur un NAS ou un serveur.": "With a relay, friends join you without touching your router: the room and the game (RetroArch consoles) go through it. The relay is a small program (squad-relais) to run on a NAS or a server.",
    "Relais enregistré : tes prochaines rooms passent par lui.": "Relay saved: your next rooms go through it.", "Relais retiré.": "Relay removed.", "Partage de sauvegarde": "Save sharing",
    "La sauvegarde d'un jeu coop passe d'un hôte à l'autre : la plus récente est récupérée avant de lancer, la tienne est déposée après la partie. Il faut un dossier partagé (Réglages > Sauvegardes) commun à la bande.": "A co-op game's save travels from host to host: the latest is fetched before launch, yours is dropped after the game. You need a shared folder (Settings > Saves) common to the crew.",
    "Activer le partage de sauvegarde": "Turn on save sharing", "Choisis d'abord un dossier partagé dans Sauvegardes": "First pick a shared folder in Saves", "Partage de sauvegarde activé.": "Save sharing on.", "Partage de sauvegarde coupé.": "Save sharing off.",
    "Profils de manettes de la communauté": "Community controller profiles", "Récupérer un profil partagé": "Get a shared profile", "Partager le mien": "Share mine", "Branche ta manette pour récupérer ou partager son profil.": "Plug in your controller to get or share its profile.",
    "Page de proposition ouverte : relis et valide (compte GitHub gratuit).": "Proposal page open: review and submit (free GitHub account).", "Page de proposition ouverte : relis et valide.": "Proposal page open: review and submit.",
    "Le clip des 30 dernières secondes": "Clip the last 30 seconds", "Installer l'enregistreur (ffmpeg, 90 Mo)": "Install the recorder (ffmpeg, 90 MB)", "Enregistrer pendant mes parties": "Record while I play",
    "Pendant une partie, l'écran est enregistré en continu sur 45 secondes (les plus vieilles s'effacent). Ctrl+Alt+C garde les 30 dernières dans tes clips, à tout moment.": "While you play, the screen is recorded on a rolling 45 seconds (older ones get erased). Ctrl+Alt+C keeps the last 30 in your clips, any time.",
    "Faire un clip maintenant": "Clip now", "Ouvrir mes clips": "Open my clips", "Overlay pour OBS": "OBS overlay", "Copier": "Copy", "Adresse copiée.": "Address copied.",
    "Dans OBS : Sources > + > Navigateur, colle cette adresse, taille 600 × 200. Le jeu, le temps et les joueurs de la room s'affichent tout seuls.": "In OBS: Sources > + > Browser, paste this address, size 600 × 200. The game, the time and the room's players show up on their own.",
    "Clips activés : ils démarrent avec ta prochaine partie.": "Clips on: they start with your next game.", "Clips coupés.": "Clips off.",
    "Ton téléphone comme manette": "Your phone as a controller", "Scanne avec l'appareil photo du téléphone": "Scan with your phone's camera", "Rafraîchir": "Refresh", "Télécharger ViGEmBus ↗": "Download ViGEmBus ↗",
    "Même Wi-Fi que ce PC. Chaque téléphone choisit son numéro de joueur (1 à 4) et devient une manette Xbox que tous les émulateurs voient.": "Same Wi-Fi as this PC. Each phone picks its player number (1 to 4) and becomes an Xbox controller every emulator sees.",
    "Il faut le pilote gratuit ViGEmBus (une fois, avec les droits administrateur). Sans lui, la page s'ouvre mais les touches n'arrivent pas aux jeux.": "You need the free ViGEmBus driver (once, with admin rights). Without it, the page opens but the buttons don't reach the games.",
    "Les manettes virtuelles ne marchent que sous Windows.": "Virtual controllers only work on Windows.",
    "Coop à distance (Wii U, DS…)": "Remote co-op (Wii U, DS…)", "Installer Sunshine et Moonlight": "Install Sunshine and Moonlight", "Je reçois les potes (hôte)": "Friends join me (host)", "Diffuser mon écran": "Stream my screen", "Arrêter": "Stop", "Diffusion arrêtée.": "Streaming stopped.",
    "Puis lance ton jeu normalement. Quand un pote te donne son code :": "Then start your game as usual. When a friend gives you their code:", "Code à 4 chiffres": "4-digit code", "Nom du pote": "Friend's name", "Accepter": "Accept",
    "Pote accepté : il peut recevoir la partie.": "Friend accepted: they can receive the game.", "Je rejoins un pote": "I'm joining a friend", "Adresse de l'hôte (ex. 192.168.1.20)": "Host address (e.g. 192.168.1.20)",
    "1. S'appairer (une seule fois)": "1. Pair (once)", "2. Recevoir la partie": "2. Receive the game", "Connexion à la partie…": "Connecting to the game…",
    "Pour les consoles sans jeu en ligne : l'hôte lance le jeu chez lui et diffuse son écran, ses potes jouent dessus avec leur manette, comme s'ils étaient sur son canapé. Il faut être sur le même réseau, sur Tailscale, ou avoir ouvert les ports de Sunshine.": "For consoles without online play: the host runs the game and streams the screen, friends play on it with their controller, as if they were on the host's couch. You need the same network, Tailscale, or Sunshine's ports open.",
    "Langue": "Language", "Celle de l'ordinateur": "The computer's", "Mode TV": "TV mode", "Passer en mode TV": "Switch to TV mode", "Quitter le mode TV": "Leave TV mode",
    "Plein écran, interface agrandie pour le canapé, tout se pilote à la manette.": "Full screen, bigger interface for the couch, everything with the controller.",
    "Émulateurs": "Emulators", "Installer / mettre à jour": "Install / update", "Installé sur ce PC": "Installed on this PC", "Intact": "Intact", "Revenir à la version précédente": "Back to the previous version", "Rien pour l'instant.": "Nothing yet.",
    "SQUAD installe et met à jour RetroArch, ses moteurs et Dolphin tout seul, uniquement dans les versions validées : tout le monde a la même version, le netplay reste compatible.": "SQUAD installs and updates RetroArch, its cores and Dolphin on its own, only in validated versions: everyone has the same version, netplay stays compatible.",
    "Tout est déjà à jour.": "Everything is up to date.", "Terminé.": "Done.", "Suivant": "Next", "Précédent": "Back", "Terminer": "Finish", "Lancer la partie test": "Start the test game", "Plus tard": "Later", "Remettre par défaut": "Reset to default",
    "Configuration enregistrée.": "Setup saved.", "Configurer (première fois)": "Set up (first time)", "Quel rendu préfères-tu ?": "Which picture do you prefer?",
    "Appuie sur chaque bouton de ta manette : la touche de la console qu'il commande s'allume. Pour changer, clique sur une touche puis appuie sur le bouton voulu.": "Press each button on your controller: the console key it drives lights up. To change it, click a key then press the button you want.",
    "On enregistre tes choix et on lance ton premier jeu de la console pendant 30 secondes pour vérifier.": "We save your choices and run your first game of the console for 30 seconds to check.",
    "Mods": "Mods", "Mods et variantes": "Mods and variants", "Rescanner": "Rescan", "Résultats": "Results", "Prête": "Ready", "BIOS manquant": "BIOS missing", "Joueur": "Player",
    "Synchroniser maintenant": "Sync now", "Choisir le dossier": "Choose the folder", "Oublier": "Forget", "Copier le rapport": "Copy report",
    "Glisse tes jeux n'importe où dans la fenêtre : la console est reconnue et ils sont rangés tout seuls, jaquette comprise.": "Drop your games anywhere in the window: the console is recognised and they're sorted on their own, cover included.",
    "Reprends tes jeux et sauvegardes de RetroArch, Dolphin ou EmuDeck en un clic, et même tes cartes mémoire GameCube.": "Bring your games and saves from RetroArch, Dolphin or EmuDeck in one click, even your GameCube memory cards.",
    "Invitations vérifiées : avant de cliquer, tu sais si tu as la même version du jeu ; les émulateurs se mettent à jour seuls.": "Checked invites: before clicking, you know if you have the same version of the game; emulators update themselves.",
    "Sans ouvrir de ports grâce à un relais, coop à distance pour la Wii U et la DS, ton téléphone comme manette.": "No port forwarding thanks to a relay, remote co-op for Wii U and DS, your phone as a controller.",
    "Carnet de progression partagé, sauvegarde qui passe d'un hôte à l'autre, clip des 30 dernières secondes (Ctrl+Alt+C).": "Shared progress journal, saves that travel from host to host, clip of the last 30 seconds (Ctrl+Alt+C).",
    "Profil invité, mode TV, English, overlay OBS, réglages et profils de manettes partagés par la communauté.": "Guest profile, TV mode, English, OBS overlay, community-shared settings and controller profiles.",
    "En ligne": "Online", "Corneille": "Crow", "Ciel": "Sky", "Cerise": "Cherry", "Lavande": "Lavender", "Forêt": "Forest", "Soleil": "Sun", "Braise": "Ember", "Bonbon": "Candy", "Menthe": "Mint",
    "Ce qu'il faut": "What you need", "✔ tu as exactement la même version": "✔ you have the exact same version", "par le relais": "through the relay", "émulateurs à jour": "emulators up to date",
    "✖ ta version est différente de celle de l'hôte : la partie se désynchroniserait": "✖ your version differs from the host's: the game would desync", "✖ tu n'as pas ce jeu dans ta bibliothèque": "✖ you don't have this game in your library",
    "mot de passe demandé": "password required", "privée": "private",
    "Clés de ma Switch…": "My Switch keys…", "Ouvrir Nextendo": "Open Nextendo", "À finir": "To finish", "Prête : tes jeux Switch se lancent depuis la bibliothèque.": "Ready: your Switch games start from the library.",
    "Installe d'abord les émulateurs (bouton ci-dessus).": "Install the emulators first (button above).", "Il manque les clés de ta Switch (prod.keys).": "Your Switch keys (prod.keys) are missing.",
    "Il manque le firmware : ouvre Nextendo, puis Outils > Installer un firmware.": "The firmware is missing: open Nextendo, then Tools > Install firmware.",
    "Pour jouer en ligne : dans Nextendo, Actions > Nextendo Network sign-in avec ton compte nextendo.network, puis le mode en ligne du jeu. La manette se règle une fois dans Nextendo.": "To play online: in Nextendo, Actions > Nextendo Network sign-in with your nextendo.network account, then the game's online mode. Set up your controller once in Nextendo.",
    "📁 Mes jeux": "📁 My games", "📁 Dossier des jeux": "📁 Games folder", "Ouvre le dossier de tes jeux (celui de la console affichée)": "Opens your games folder (the shown console's)", "Ouvre le dossier où ranger les jeux de cette console": "Opens the folder for this console's games",
    "Astuce : Ta partie est sauvegardée en quittant : tu reprendras au même endroit.": "Tip: your game is saved when you quit: you'll pick up where you left off.",
    "MES CONSOLES": "MY CONSOLES", "Afficher moins": "Show less", "Reprendre": "Continue", "Récemment joués": "Recently played", "Voir tout": "See all",
    "Ce soir, à plusieurs": "Tonight, together", "Tous les jeux à plusieurs": "All multiplayer games", "Ta bibliothèque": "Your library", "La bande": "The crew", "En ce moment": "Right now",
    "personne en ligne": "nobody online", "Ouvrir la plaza →": "Open the plaza →", "Choisis un jeu pour commencer": "Pick a game to start", "Bienvenue dans SQUAD//RETRO": "Welcome to SQUAD//RETRO",
    "Fiche du jeu": "Game sheet", "Précédent": "Previous", "Favori": "Favourite", "Halo du fond on/off": "Background glow on/off", "NETPLAY": "NETPLAY", "100 %": "100%",
    "Les jeux que tu lances apparaîtront ici, avec un bouton pour reprendre en un clic.": "Games you launch will show up here, with a button to continue in one click.",
    "Joue en ligne : tes potes apparaîtront ici.": "Play online: your friends will show up here.", "Moins de consoles": "Fewer consoles",
    "Aucun jeu pour l'instant. Range tes propres copies dans ton dossier de jeux (un sous-dossier par console), puis rescanne.": "No games yet. Put your own copies in your games folder (one subfolder per console), then rescan.",
    "SQUAD//LOG": "SQUAD//LOG", "Brancher ta bande (facultatif)": "Connect your crew (optional)", "Assistant de démarrage": "Setup assistant", "Tout reprendre pas à pas": "Go through everything step by step",
    "Lancer l'assistant": "Start the assistant", "Se connecter avec Discord": "Sign in with Discord", "Avec Google": "With Google", "Ouvrir le site ↗": "Open the site ↗", "Se déconnecter": "Sign out",
    "Connexion en cours…": "Signing in…", "Termine la connexion dans ton navigateur ; cette page se met à jour toute seule.": "Finish signing in in your browser; this page updates by itself.",
    "Termine-la dans ton navigateur, puis reviens ici.": "Finish it in your browser, then come back here.", "Branché": "Connected", "Indisponible.": "Unavailable.",
    "Parties, présence et rooms partagées avec la bande.": "Sessions, presence and rooms shared with the crew.", "Ce compte n'est dans aucune bande : demande une invitation à un membre.": "This account isn't in any crew: ask a member for an invite.",
    "Ton navigateur s'ouvre : connecte-toi, puis reviens ici.": "Your browser opens: sign in, then come back here.", "Débranché de SQUAD//LOG.": "Disconnected from SQUAD//LOG.",
    "SQUAD//RETRO marche très bien tout seul. Si ta bande utilise SQUAD//LOG, branche ton compte : tes parties arrivent sur ton profil du site, la bande voit à quoi tu joues et peut rejoindre tes rooms, et tu vois qui est en ligne ici.": "SQUAD//RETRO works great on its own. If your crew uses SQUAD//LOG, connect your account: your sessions reach your profile on the site, the crew sees what you play and can join your rooms, and you see who's online here.",
    "Bienvenue": "Welcome", "Tes jeux": "Your games", "BIOS et clés": "BIOS and keys", "Manette": "Controller", "Ta bande": "Your crew", "C'est prêt": "Ready", "C'est prêt !": "All set!", "‹ Retour": "‹ Back", "Passer l'assistant": "Skip the assistant",
    "SQUAD//RETRO réunit tes émulateurs derrière un seul menu, qui se pilote à la souris comme à la manette. On règle tout ensemble, en cinq étapes, en quelques minutes :": "SQUAD//RETRO brings your emulators together behind one menu, driven by mouse or controller. Let's set everything up together: five steps, a few minutes:",
    "le dossier où sont tes jeux ;": "the folder with your games;", "les émulateurs, installés tout seuls ;": "the emulators, installed for you;", "ce que toi seul peux fournir (BIOS, clés de ta Switch) ;": "what only you can provide (BIOS, your Switch keys);", "ta manette ;": "your controller;", "ta bande, si tu en as une (facultatif).": "your crew, if you have one (optional).",
    "SQUAD//RETRO ne fournit aucun jeu : il lance les copies de tes propres jeux.": "SQUAD//RETRO provides no games: it runs copies of your own games.",
    "Où sont tes jeux ?": "Where are your games?", "Dossier choisi": "Folder chosen", "Pas encore choisi": "Not chosen yet", "Tu peux aussi le faire plus tard depuis Réglages > Bibliothèque.": "You can also do it later in Settings > Library.", "Changer…": "Change…", "Choisir mon dossier…": "Choose my folder…", "Plus tard": "Later",
    "Tu avais déjà RetroArch, Dolphin ou EmuDeck ? Réglages > Ajouter des jeux reprend leurs dossiers et tes sauvegardes, sans rien déplacer.": "Already had RetroArch, Dolphin or EmuDeck? Settings > Add games picks up their folders and your saves, without moving anything.",
    "Les émulateurs": "The emulators", "Tout installer (quelques minutes)": "Install everything (a few minutes)", "Tout est installé": "Everything is installed",
    "SQUAD installe RetroArch, Dolphin, Cemu, melonDS et Nextendo, dans des versions testées par la bande, et les tient à jour tout seul. Tu n'as rien à régler dedans.": "SQUAD installs RetroArch, Dolphin, Cemu, melonDS and Nextendo, in versions tested by the crew, and keeps them up to date. Nothing to set up inside them.",
    "Ce que toi seul peux fournir": "What only you can provide", "ta propre console": "your own console", " : SQUAD ne peut pas les livrer.": ": SQUAD can't ship them.", "Certaines consoles demandent des fichiers tirés de ": "Some consoles need files taken from ",
    "BIOS": "BIOS", " (PlayStation, PS2, Saturn…) : copie-les dans le dossier BIOS, ils sont reconnus tout seuls.": " (PlayStation, PS2, Saturn…): copy them to the BIOS folder, they're recognised automatically.",
    " : les clés (prod.keys) et le firmware de ta Switch, extraits avec ses propres outils.": ": your Switch's keys (prod.keys) and firmware, extracted with its own tools.", "Rien ne manque pour l'instant.": "Nothing missing for now.", "Ouvrir le dossier BIOS": "Open the BIOS folder", "Clés de ma Switch…": "My Switch keys…",
    "Pas de console concernée ? Passe simplement à la suite.": "None of these consoles? Just move on.", "Ta manette": "Your controller", "Aucune manette détectée": "No controller detected",
    "Elle sert aussi à naviguer dans le menu : croix pour bouger, A pour valider, B pour revenir.": "It also drives the menu: d-pad to move, A to confirm, B to go back.",
    "Branche-la (USB ou Bluetooth) : elle apparaîtra ici toute seule. Le clavier et la souris marchent aussi.": "Plug it in (USB or Bluetooth): it'll show up here by itself. Keyboard and mouse work too.",
    "Chaque console te demande une fois, à sa première partie, de vérifier les touches : ça prend une minute. Tu peux le faire maintenant pour la console que tu utiliseras le plus.": "Each console asks you once, on its first game, to check the buttons: it takes a minute. You can do it now for the console you'll use most.",
    "Configurer maintenant": "Set up now", "Ta bande (facultatif)": "Your crew (optional)",
    "Ta bande utilise SQUAD//LOG ? Branche ton compte : tes parties arrivent sur ton profil du site, la bande voit à quoi tu joues et rejoint tes rooms d'un clic, et tu vois ici qui est en ligne.": "Does your crew use SQUAD//LOG? Connect your account: your sessions reach your profile on the site, the crew sees what you play and joins your rooms in one click, and you see who's online here.",
    "Sans compte, tout marche quand même : tu peux jouer en ligne avec un simple lien d'invitation.": "Without an account everything still works: you can play online with a simple invite link.", "Je joue sans compte": "I'll play without an account",
    "Glisse des jeux dans la fenêtre : ils se rangent tout seuls.": "Drop games into the window: they sort themselves.", "Ton téléphone peut servir de manette : Réglages > Téléphone manette.": "Your phone can be a controller: Settings > Phone controller.",
    "Pour jouer avec tes potes : Jouer en ligne, puis envoie le lien.": "To play with friends: Play online, then send the link.", "Tu retrouves cet assistant dans Réglages > Assistant de démarrage.": "You'll find this assistant in Settings > Setup assistant.", "Voir mes jeux": "See my games",
    "Le dossier de tes jeux, les émulateurs, ce que tu dois fournir toi-même, ta manette et ta bande : tout, pas à pas.": "Your games folder, the emulators, what you provide yourself, your controller and your crew: everything, step by step.",
    "Présentation": "Overview", "Versions": "Versions", "Ma fiche": "My sheet", "Réglages": "Settings", "Labo": "Lab", "Points de reprise": "Resume points", "▶ JOUER": "▶ PLAY", "Jouer en ligne": "Play online", "+ Collection": "+ Collection", "Ranger dans une collection": "Add to a collection",
    "Recherche du jeu sur Wikipédia…": "Looking the game up on Wikipedia…", "Wikipédia ne répond pas : réessaie plus tard.": "Wikipedia isn't answering: try again later.", "Pas d'article trouvé pour ce jeu sur Wikipédia.": "No Wikipedia article found for this game.",
    "Toi et ce jeu": "You and this game", "Console": "Console", "Joueurs": "Players", "Temps joué": "Time played", "jamais lancé": "never launched", "Parties": "Sessions", "Dernière": "Last", "Sortie": "Released", "Studio": "Developer", "Éditeur": "Publisher", "Genre": "Genre", "Modes": "Modes", "Lire l'article ↗": "Read the article ↗",
    "Chaque sauvegarde d'état (menu rapide : L3 + R3, ou F1) devient un point de reprise, avec la capture prise à ce moment-là. « Auto » est écrit quand tu quittes le jeu.": "Every save state (quick menu: L3 + R3, or F1) becomes a resume point, with the screenshot taken at that moment. \"Auto\" is written when you quit the game.",
    "Lecture des points de reprise…": "Reading resume points…", "Pas de capture": "No screenshot", "Auto (en quittant)": "Auto (on quit)", "Reprendre ici": "Resume here",
    "Sur cette console, les sauvegardes d'état restent dans l'émulateur (menu rapide en jeu) : la galerie arrive plus tard.": "On this console, save states stay inside the emulator (in-game quick menu): the gallery comes later.",
    "Aucun point de reprise pour l'instant. En jeu, ouvre le menu rapide et sauvegarde l'état : il apparaîtra ici.": "No resume point yet. In game, open the quick menu and save the state: it'll show up here.",
    "Fidèle à l'époque": "True to the era", "Écran cathodique et image 4:3, comme sur la télé de l'époque.": "CRT screen and 4:3 picture, like the TV back then.", "Net et moderne": "Sharp and modern", "Pixels nets ; écran large sur GameCube et Wii.": "Sharp pixels; widescreen on GameCube and Wii.",
    "Doux": "Soft", "Image lissée : on voit moins les pixels.": "Smoothed picture: pixels show less.", "Réactif": "Responsive", "Réduction de latence : les sauts et les coups répondent plus vite.": "Latency reduction: jumps and hits respond faster.",
    "Essaie un réglage sur une vraie partie : en quittant le jeu, SQUAD te demande si tu le gardes. Rien n'est changé pour les autres jeux.": "Try a setting in a real game: when you quit, SQUAD asks if you keep it. Nothing changes for other games.",
    "Essayer": "Try", "Adopter": "Adopt", "En place": "In use", "Tout remettre comme la console": "Reset everything to the console's", "Alors, ce réglage ?": "So, that setting?", "Je garde": "Keep it", "Revenir comme avant": "Go back", "Retour aux réglages d'avant.": "Back to the previous settings.",
    "Grille": "Grid", "Liste": "List", "Frise": "Timeline", "🎡 Roue": "🎡 Wheel", "Titre": "Title", "Dernière partie": "Last played", "Compléter la frise": "Fill in the timeline", "Recherche lancée…": "Search started…",
    "SQUAD peut chercher leur année de sortie sur Wikipédia (un jeu par seconde environ).": "SQUAD can look up their release year on Wikipedia (about one game per second).",
    "Joués ce mois-ci": "Played this month", "Commencés, pas finis": "Started, not finished", "Jamais lancés": "Never launched", "Oubliés depuis 6 mois": "Forgotten for 6 months", "Prêts pour une soirée": "Ready for a game night",
    "Ton rythme": "Your rhythm", "plus longue série de jours": "longest day streak", "série en cours": "current streak", "par partie en moyenne": "per session on average", "jour préféré": "favourite day", "heure préférée": "favourite hour", "Quand tu joues": "When you play", "L'année écoulée": "The past year", "Tes époques": "Your eras",
    "Lun": "Mon", "Mar": "Tue", "Mer": "Wed", "Jeu": "Thu", "Ven": "Fri", "Sam": "Sat", "Dim": "Sun", "La Plaza": "The Plaza", "Ma room": "My room", "Ouvrir une room": "Open a room", "Voir": "View", "Clique sur quelqu'un.": "Click on someone.",
  };
  const MOTIFS = [
    [/^Les années (\d\d)$/, (m) => `The '${m[1]}s`], [/^Années (\d\d)$/, (m) => `The '${m[1]}s`], [/^(\d+) jeux? sans date$/, (m) => `${m[1]} game${m[1] === "1" ? "" : "s"} without a date`], [/^Emplacement (\d)$/, (m) => `Slot ${m[1]}`],
    [/^jusqu'à (\d+)$/, (m) => `up to ${m[1]}`], [/^Encyclopédie : (\d+) \/ (\d+) jeux cherchés…$/, (m) => `Encyclopedia: ${m[1]} / ${m[2]} games looked up…`], [/^jeu du mois \((.+)\)$/, (m) => `game of the month (${m[1]})`],
    [/^Essai « (.+) » : lance-toi, on en reparle en sortant\.$/, (m) => `Trying "${m[1]}": play, we'll talk when you quit.`], [/^« (.+) » adopté pour (.+)\.$/, (m) => `"${m[1]}" adopted for ${m[2]}.`], [/^« (.+) » gardé pour (.+)\.$/, (m) => `"${m[1]}" kept for ${m[2]}.`],
    [/^Tu viens de jouer à (.+) en « (.+) »\. Tu le gardes \?$/, (m) => `You just played ${m[1]} with "${m[2]}". Keep it?`], [/^Reprise de (.+)…$/, (m) => `Resuming ${m[1]}…`], [/^(\d+) j$/, (m) => `${m[1]} d`],
    [/^Bienvenue, (.+) !$/, (m) => `Welcome, ${m[1]}!`], [/^Branché : (.+)$/, (m) => `Connected: ${m[1]}`], [/^Branché à SQUAD\/\/LOG : salut (.+) !$/, (m) => `Connected to SQUAD//LOG: hi ${m[1]}!`],
    [/^Détectée : (.+)$/, (m) => `Detected: ${m[1]}`], [/^(\d+) consoles? prêtes? sur (\d+)\.(.*)$/, (m) => `${m[1]} of ${m[2]} consoles ready.${m[3] ? " Remember to choose your games folder." : ""}`], [/^(.+) \(déjà faite\)$/, (m) => `${m[1]} (already done)`],
    [/^Afficher plus \((\d+)\)$/, (m) => `Show more (${m[1]})`], [/^(\d+) en ligne$/, (m) => `${m[1]} online`], [/^Voir les (\d+) jeux$/, (m) => `See all ${m[1]} games`],
    [/^(\d+) jeux?$/, (m) => `${m[1]} game${m[1] === "1" ? "" : "s"}`], [/^dernière partie (à l'instant|il y a (.+))$/, (m) => m[2] ? `last played ${m[2]} ago` : "last played just now"],
    [/^(\d+) joueurs$/, (m) => `${m[1]} players`], [/^room : (.+)$/, (m) => `room: ${m[1]}`], [/^(\d+(?:\.\d)?) h jouées$/, (m) => `${m[1]} h played`], [/^(\d+) min jouées$/, (m) => `${m[1]} min played`],
    [/^(\d+) potes? croisés? · Ouvrir la plaza →$/, (m) => `${m[1]} friend${m[1] === "1" ? "" : "s"} met · Open the plaza →`],
    [/^(Bonjour|Salut|Bonsoir|Encore debout,) (.+) !$/, (m) => `${{ "Bonjour": "Good morning", "Salut": "Hi", "Bonsoir": "Good evening", "Encore debout,": "Still up," }[m[1]]} ${m[2]}!`],
    [/^(\d+) jeux? trouvés?\.$/, (m) => `${m[1]} game${m[1] === "1" ? "" : "s"} found.`],
    [/^(\d+) jeux? rangés?$/, (m) => `${m[1]} game${m[1] === "1" ? "" : "s"} sorted`],
    [/^(\d+) jeux? · (à configurer|pas encore prête)$/, (m) => `${m[1]} game${m[1] === "1" ? "" : "s"} · ${m[2] === "à configurer" ? "to set up" : "not ready yet"}`],
    [/^(\d+) joueurs max$/, (m) => `${m[1]} players max`], [/^(\d+) joueurs$/, (m) => `${m[1]} players`],
    [/^(\d+)\/(\d+) joueurs(.*)$/, (m) => `${m[1]}/${m[2]} players${m[3].replace(" · privée", " · private").replace(" · places gardées pour ", " · seats held for ")}`],
    [/^Manette (\d+)$/, (m) => `Controller ${m[1]}`], [/^Teint (\d+)$/, (m) => `Skin ${m[1]}`], [/^Tenue (\d+)$/, (m) => `Outfit ${m[1]}`], [/^Cheveux (\d+)$/, (m) => `Hair colour ${m[1]}`],
    [/^version (.+)$/, (m) => `version ${m[1]}`], [/^([\d.]+) h jouées$/, (m) => `${m[1]} h played`],
    [/^(.+) — configuration \((\d)\/(\d)\)$/, (m) => `${m[1]} — setup (${m[2]}/${m[3]})`], [/^Reprendre · (.+)$/, (m) => `Continue · ${m[1]}`],
    [/^vu il y a (.+) · (.+)$/, (m) => `seen ${m[1]} ago · ${m[2]}`], [/^joue à (.+)$/, (m) => `playing ${m[1]}`], [/^room ouverte : (.+)$/, (m) => `room open: ${m[1]}`],
    [/^(\d+) potes? croisés? en room →$/, (m) => `${m[1]} friend${m[1] === "1" ? "" : "s"} met in rooms →`],
    [/^Rangé dans (.+)\.$/, (m) => `Sorted into ${m[1]}.`], [/^(.+) est déjà dans ta bibliothèque\.$/, (m) => `${m[1]} is already in your library.`],
    [/^Importé : (\d+) dossier\(s\) de jeux, (\d+) sauvegarde\(s\)\.$/, (m) => `Imported: ${m[1]} game folder(s), ${m[2]} save(s).`],
    [/^(\d+) jeux dans (\d+) dossier\(s\) · (\d+) fichier\(s\) de sauvegarde$/, (m) => `${m[1]} games in ${m[2]} folder(s) · ${m[3]} save file(s)`],
    [/^(\d+) téléphone\(s\) connecté\(s\)\.$/, (m) => `${m[1]} phone(s) connected.`], [/^Manette branchée : (.+)\.$/, (m) => `Controller plugged in: ${m[1]}.`],
    [/^Par le relais (.+) : personne n'a de port à ouvrir\.$/, (m) => `Through the relay ${m[1]}: nobody needs to open ports.`],
    [/^Diffusion prête\. Donne ton adresse à tes potes : (.+)$/, (m) => `Streaming ready. Give your friends your address: ${m[1]}`],
    [/^Donne ce code à l'hôte : (\d+)$/, (m) => `Give this code to the host: ${m[1]}`], [/^Clip enregistré : (.+)$/, (m) => `Clip saved: ${m[1]}`],
    [/^Réglages de (.+) appliqués(.*)\.$/, (m) => `${m[1]}'s settings applied${m[2]}.`], [/^(.+) a été retiré de la room\.$/, (m) => `${m[1]} was removed from the room.`],
    [/^La roue a choisi : (.+) !$/, (m) => `The wheel picked: ${m[1]}!`], [/^Et pourquoi pas… (.+) \?$/, (m) => `Why not… ${m[1]}?`],
    [/^Lancement de (.+)…$/, (m) => `Launching ${m[1]}…`], [/^(.+) est lancé\. (.*)$/, (m) => `${m[1]} is running. Esc or L1+R1+Start+Select to come back. Quick menu: L3+R3.`],
    [/^Ouvre la room puis envoie le lien à (.+)\.$/, (m) => `Open the room, then send the link to ${m[1]}.`], [/^(.+) \(hôte\)$/, (m) => `${m[1]} (host)`],
    [/^(.+) — room de (.+)$/, (m) => `${m[1]} — ${m[2]}'s room`], [/^(\d+) ligne\(s\)(.*)$/, (m) => `${m[1]} line(s)${m[2]}`], [/^(\d+) min$/, (m) => `${m[1]} min`],
    [/^Partie de (.+) terminée\.$/, (m) => `${m[1]} session over.`], [/^Batterie faible : (.+)\. Branche-la avant de lancer\.$/, (m) => `Low battery: ${m[1]}. Plug it in before starting.`],
    [/^Détectée\(s\) : (.+)\.$/, (m) => `Detected: ${m[1]}.`], [/^Manette détectée : (.+)\. SQUAD propose une disposition pour la (.+) ; tu pourras la tester à l'étape suivante\.$/, (m) => `Controller detected: ${m[1]}. SQUAD suggests a layout for the ${m[2]}; you can test it at the next step.`],
    [/^Appuie sur le bouton de ta manette pour « (.+) »…$/, (m) => `Press the button on your controller for “${m[1]}”…`], [/^Attention : (.+) sert deux fois\.$/, (m) => `Careful: ${m[1]} is used twice.`],
    [/^Connecté en tant que (.+)$/, (m) => `Logged in as ${m[1]}`],
  ];
  const ALT = { "en cours": "playing" };
  const FIN = /\s+$/, DEBUT = /^\s+/;
  function traduire(t) {
    const s = t.trim();
    if (!s) return t;
    let r = D[s] ?? ALT[s];
    if (r == null) for (const [re, f] of MOTIFS) { const m = s.match(re); if (m) { r = f(m); break; } }
    // « A · B · C » : chaque morceau à part.
    if (r == null && s.includes(" · ")) {
      const morceaux = s.split(" · "), tr = morceaux.map((x) => traduire(x));
      if (tr.some((x, i) => x !== morceaux[i])) r = tr.join(" · ");
    }
    if (r == null) return t;
    return (t.match(DEBUT)?.[0] || "") + r + (t.match(FIN)?.[0] || "");
  }
  // Les textes d'origine, pour revenir au français sans recharger.
  const origines = new WeakMap();
  function noeud(n) {
    if (n.nodeType === 3) {
      const p = n.parentNode;
      if (!p || (p.closest && p.closest("script,style,code,pre,textarea"))) return;
      const v = n.nodeValue, t = traduire(v);
      if (t !== v) { origines.set(n, v); n.nodeValue = t; }
    } else if (n.nodeType === 1) {
      for (const a of ["placeholder", "title"]) {
        const v = n.getAttribute(a);
        if (v) { const t = traduire(v); if (t !== v) { n.setAttribute("data-fr-" + a, v); n.setAttribute(a, t); } }
      }
      for (const c of n.childNodes) noeud(c);
    }
  }
  function revenir(n) {
    if (n.nodeType === 3) { const o = origines.get(n); if (o != null) { n.nodeValue = o; origines.delete(n); } }
    else if (n.nodeType === 1) {
      for (const a of ["placeholder", "title"]) { const o = n.getAttribute("data-fr-" + a); if (o != null) { n.setAttribute(a, o); n.removeAttribute("data-fr-" + a); } }
      for (const c of n.childNodes) revenir(c);
    }
  }
  let actif = false, obs = null;
  return {
    traduire,
    activer(oui) {
      if (oui === actif) return;
      actif = oui;
      document.documentElement.lang = oui ? "en" : "fr";
      if (oui) {
        noeud(document.body);
        obs = new MutationObserver((liste) => {
          for (const m of liste) {
            if (m.type === "characterData") noeud(m.target);
            else if (m.type === "attributes") { if (!m.attributeName.startsWith("data-fr-")) noeud(m.target); }
            else m.addedNodes.forEach(noeud);
          }
        });
        obs.observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["placeholder", "title"] });
      } else {
        obs?.disconnect(); obs = null;
        revenir(document.body);
      }
    },
  };
})();

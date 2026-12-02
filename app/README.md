# SQUAD//RETRO, l'appli

Tous tes émulateurs réunis derrière un seul menu (souris ou manette), seul
ou avec ta bande. Gratuite. Elle ne fournit aucun jeu : elle lance les copies
de tes propres jeux.

- Marche entièrement **sans compte**.
- Se branche, si tu veux, à **SQUAD//LOG** (Réglages > SQUAD//LOG) : parties
  sur ton profil du site, présence, rooms visibles par la bande.
- Au premier lancement, un **assistant** règle tout pas à pas : dossier des
  jeux, émulateurs, BIOS et clés, manette, bande.

## Pour les développeurs

```bash
cd app
npm ci
npm run dev        # l'appli en développement
cd src-tauri && cargo test
```

Le moteur (bibliothèque, émulateurs, netplay) est la bibliothèque à la
racine du dépôt (`squad_retro`). Les vraies versions se publient en
poussant une étiquette `appli-vX.Y.Z` (voir `.github/workflows/appli-publier.yml`) ;
elles demandent le secret `TAURI_SIGNING_PRIVATE_KEY`.

# Mistral Game Test

Jeu en Rust avec Macroquad.

## Version navigateur

Le workflow **Web** compile le jeu en WebAssembly et publie le site sur GitHub Pages depuis `main`.

Pour construire localement :

```sh
rustup target add wasm32-unknown-unknown --toolchain 1.87.0
cargo +1.87.0 build --release --target wasm32-unknown-unknown --locked
```

Le site utilise les boutons virtuels sur mobile et le clavier sur PC. La progression, les scores et les réglages sont sauvegardés dans le navigateur.

### Installation sur mobile (PWA)

Ouvre le site dans Chrome ou Safari, puis choisis **Installer l'application** ou **Ajouter à l'écran d'accueil**. La PWA s'ouvre en mode standalone, sans les onglets du navigateur, et son service worker met en cache les ressources pour rejouer hors ligne après le premier chargement. Le premier toucher mobile demande le plein écran immersif lorsque le navigateur le permet.

### Modes et progression

Le menu principal donne accès aux personnages, aux améliorations et aux modes Campaign, Survival, Speedrun et Défi quotidien. Les pièces et les débloquages sont sauvegardés dans le profil. En coop, restez près d’un allié tombé pour le ranimer ; le friendly fire est désactivable dans les paramètres.

Utilisez **C** pour revenir au checkpoint et **R** pour recommencer le niveau. Les commandes peuvent être changées dans **Paramètres → Commandes**. Le mode **Éditeur** permet de choisir une graine, de générer un parcours procédural et de le jouer.

### Sous Windows avec VS Code

Ouvre **Terminal → New Terminal → PowerShell**, puis lance :

```powershell
.\web\test-web.ps1 -Serve
```

Le script compile le WebAssembly, remplit automatiquement `dist`, puis lance un serveur local uniquement sur `127.0.0.1`, port 8000. Sans `-Serve`, il prépare seulement `dist`. Rust/rustup sont nécessaires ; le serveur utilise .NET/PowerShell, sans Python ni Node.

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

# Suite à faire : installer cctoolkit dans touillebidouille

Référence : https://claude.ai/artifact/RWQq9s4pGq8ctXtA3V7aZZ

## État au 2026-12-13

- Plugin cctoolkit 2.29.0 activé (`cctoolkit` est sur le PATH).
- Le repo ne contient que `README.md` : `cctoolkit detect-stack` ne trouve aucune stack.
- Doctor : 1 FAIL (`.claude/rules/markdown-output.md` absent), 2 WARN (`src/*.Application` et `tests` introuvables).
- Stack choisie : **Rust**, avec le preset **`hexagonal`**. Le preset `clean-architecture` est pensé pour .NET ; `hexagonal` est le preset dont la doc couvre Rust.

## Étapes

1. Créer le crate et le squelette hexagonal (Git Bash, à la racine du repo) :

   ```bash
   cargo init --lib --name touillebidouille
   mkdir -p src/domain src/application src/adapters tests/unit
   printf 'pub mod domain;\npub mod application;\npub mod adapters;\n' > src/lib.rs
   touch src/domain/mod.rs src/application/mod.rs src/adapters/mod.rs
   printf '// Suite de tests unitaires : un module par contexte, ex. mod catalog;\n' > tests/unit/main.rs
   cargo build --all-targets
   cargo test --test unit
   ```

   Organisation attendue par le preset :
   - `src/domain/` : le modèle ;
   - `src/application/` : les cas d'usage (le kit les reconnaît à une `pub fn execute` ou `pub fn handle`) ;
   - `src/adapters/` : les adaptateurs ;
   - `tests/unit/main.rs` : un crate de test par suite, qui déclare ses modules. Les tests vont dans un dossier en dessous (ex. `tests/unit/catalog/create_product.rs`), jamais à la racine de la suite.

2. Vérifier que la stack est détectée :

   ```bash
   cctoolkit detect-stack
   ```

   `stacks` doit contenir `rust`, avec `testFramework` à `cargo`.

3. Dans Claude Code, lancer l'installation du kit (ce skill ne peut être lancé que par l'utilisateur) :

   ```
   /clear
   /cctoolkit:kit-init hexagonal
   ```

   Le skill demande le preset, la langue des documents (`fr`/`en`) et la langue du code (`en` recommandé).
   Il doit proposer `commands.build` = `cargo build --all-targets` et `commands.test` = `cargo test --test {suite}` : les accepter.
   Il écrit ensuite `.claude/kit.config.json`, `.claude/rules/`, `.claude/settings.json` et la statusline, puis lance le doctor.

4. Contrôler l'installation :

   ```bash
   cctoolkit doctor
   ```

   Résultat attendu : 0 FAIL.

5. Ensuite (flux du kit) :
   - `/cctoolkit:knowledge-sync` : construire la base de connaissance métier une fois qu'il y a du code ;
   - `/cctoolkit:business-spec`, puis `/cctoolkit:plan-implementation` : spec, puis plan en lots ;
   - lancer les lots avec run-plan / run-lot.
   - En Rust, les tests portent la règle métier en commentaire au-dessus du test : `/// [RM F/RM-01]` puis `#[test]`.

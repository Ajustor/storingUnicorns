# storingUnicorns sur unicorns-ui

Objectif : le même style que les autres apps Unicorns (browsingUnicorns en
référence), en passant la GUI sur `unicorns-ui` v0.6.0.

## Étapes (chacune compile et passe les tests seule)

1. **egui 0.31 → 0.38** : `eframe`/`egui`/`egui_extras` 0.38,
   `egui-phosphor` 0.15 ; `eframe` sans ses features par défaut, avec glow
   (comme browsingUnicorns, pas wgpu). Aide-mémoire : commit `55c0134` de
   browsingUnicorns. CI sur Rust stable (unicorns-ui demande 1.95).
2. **Thème** (`gui/theme.rs`) : `unicorns_ui::install_with_fonts` avec les
   polices du kit plus le repli de symboles système existant ;
   `ThemeChoice` → `ThemePreference`, `install_visuals` au changement de
   thème puis l'espacement de l'app. `ACCENT`/`SUCCESS`/`ERROR` tirés de la
   palette ; les couleurs de connexion restent. Couleurs SQL vérifiées sur
   les nouveaux fonds.
3. **Fenêtre sans cadre** : `TitleBar` en dégradé (icône, titre, boutons
   de fenêtre), `resize_edges`, plein écran, comme browsingUnicorns.
4. **Modale de mise à jour** identique à celle de browsingUnicorns :
   `Dialog::banner` avec icône par état, sous-titre « actuelle → nouvelle »,
   notes dans un défilement de 260 pt max, `dialog::buttons` (Mettre à jour
   tout à droite, Plus tard, Ignorer cette version discret). Les états
   propres à storingUnicorns (recherche, à jour, échec + Réessayer) gardent
   leur place dans le même habillage. `view()`, `act()`, `blocks()`,
   `spans()` et leurs tests restent ; seul le rendu change.
5. **Autres modales** : `modal::show` garde son API (43 appels) et prend le
   rendu de `Dialog` (fond panneau, coins 16, marge 20, ombre, titre gras
   avec icône, boutons à droite).

## Vérification

`cargo build` et `cargo test` verts à chaque étape ; GUI lancée, thèmes
clair et sombre, barre de titre, modale de mise à jour dans chaque état.

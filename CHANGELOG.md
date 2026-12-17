# Journal des modifications

Les changements notables de storingUnicorns, version par version. Chaque section
est aussi affichée dans l'application lors d'une mise à jour et sur la
[page de téléchargement](https://ajustor.github.io/storingUnicorns/).

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et les
numéros de version suivent le [versionnage sémantique](https://semver.org/lang/fr/).

## [0.24.1] - 2026-12-17

### Corrections

- **Tri des résultats** : un clic n'importe où dans l'en-tête d'une colonne
  la trie, et plus seulement sur son nom ; le nom complet d'une colonne
  tronquée est dans l'infobulle de l'en-tête.

## [0.24.0] - 2026-12-17

### Nouveautés

- **Le style des applications Unicorns** : storingUnicorns prend l'apparence
  de browsingUnicorns (bibliothèque `unicorns-ui`) : palette violet nuit et
  cyan en thème sombre comme en clair, police d'interface du système, icônes
  Phosphor.
- **Nouvelle fenêtre** : sous Windows et Linux, plus de cadre système ; une
  barre de titre en dégradé porte l'icône, le nom et les boutons de la
  fenêtre (sa partie vide la déplace, un double clic l'agrandit) et les bords
  la redimensionnent. macOS garde ses boutons, posés sur la barre.
- **Fenêtre de mise à jour** identique à celle de browsingUnicorns : un
  bandeau avec l'état (nouvelle version, mise à jour en cours, prête à
  redémarrer…) et « version actuelle → nouvelle », les notes de version avec
  une pastille colorée par section, puis **Mettre à jour**, **Plus tard** et
  **Ignorer cette version**.
- Toutes les boîtes de dialogue ont le même habillage : coins arrondis, ombre,
  titre en gras avec son icône, bouton principal violet, bouton destructif en
  rouge.

### Ajouts

- `install.sh` ajoute lui-même `~/.local/bin` au `PATH` (bash, zsh, fish) au
  lieu d'afficher la ligne à copier ; `NO_MODIFY_PATH=1` s'en passe.

### Corrections

- Linux : l'AppImage et le binaire seul démarrent de nouveau. Compilés sur la
  dernière Ubuntu, ils exigeaient une glibc trop récente (« version
  `GLIBC_2.43' not found ») ; ils le sont maintenant sur Ubuntu 22.04 et
  tournent sur toute distribution avec la glibc 2.35 ou plus récente (Ubuntu
  22.04+, Debian 12+, Fedora 36+…). La release vérifie ce plafond.

## [0.23.1] - 2026-11-27

### Corrections

- **Console SQL : plus de limite à 1 000 lignes** : une requête lancée dans
  la console renvoie toutes ses lignes ; seul un `LIMIT` ou un `TOP` écrit
  dans la requête les limite. Un script qui produisait plus de 1 000 lignes
  (par exemple un script d'annulation généré) n'en affichait que 1 000. Les
  consoles MongoDB et Redis gardent leur limite de 1 000.

## [0.23.0] - 2026-11-16

### Nouveautés

- **Grille : Suppr met à NULL** : dans une grille modifiable, `Suppr` (aussi
  `⌫` sur macOS) met à NULL toutes les cellules sélectionnées, ou la cellule
  active, en modifications en attente. Les lignes marquées supprimées ne sont
  pas touchées ; `Ctrl+Suppr` supprime toujours la ligne. Aussi « Mettre la
  sélection à NULL » au clic droit dans une sélection.

## [0.22.1] - 2026-11-16

### Nouveautés

- **Grille : sélection à la souris** : appuyer sur une cellule puis glisser
  sélectionne le bloc parcouru, glisser sur les numéros de ligne des lignes
  entières. La grille défile d'elle-même quand la souris passe un bord.
  Glisser sur les cellules ne fait plus défiler la grille (la molette et les
  barres de défilement, si).

## [0.22.0] - 2026-11-16

### Nouveautés

- **Grille : sélection de plusieurs cellules** : `Maj+clic` ou `Maj+flèches`
  sélectionnent un bloc de cellules, un clic sur un numéro de ligne la ligne
  entière, `Maj+clic` sur un en-tête la colonne entière, et `Ctrl+A` (ou un
  clic sur `#`) toute la grille.
- **Grille : copier en CSV** : `Ctrl+C` sur une sélection copie ses cellules en
  CSV, avec une ligne d'en-têtes (aussi « Copier la sélection en CSV » au clic
  droit). Une cellule seule copie toujours sa valeur brute.
- **Grille : coller** : `Ctrl+V` dans une grille modifiable colle du CSV ou des
  valeurs séparées par des tabulations (Excel, LibreOffice) à partir de la
  cellule active, en modifications en attente. Comme dans un tableur, une
  seule valeur remplit toute la sélection, et un bloc est répété sur une
  sélection dont la taille en est un multiple. La ligne d'en-têtes d'une copie
  est ignorée, et ce qui dépasse de la grille est coupé.

## [0.21.0] - 2026-11-12

### Nouveautés

- **Changer d'onglet au clavier** : `Ctrl+Tab` passe à l'onglet suivant,
  `Ctrl+Maj+Tab` au précédent (aussi `⌃⇥` / `⌃⇧⇥` sur macOS).

### Corrections

- **Console : Page préc. / Page suiv.** : ces touches déplacent le curseur
  d'une hauteur d'écran dans l'éditeur SQL, et étendent la sélection avec
  `Maj`. Elles étaient ignorées.

## [0.20.1] - 2026-11-06

### Corrections

- **Grille de données : la vue suit la case sélectionnée** : en naviguant au
  clavier (flèches, Tab, Page préc./suiv.), la grille défile pour garder la
  case sélectionnée à l'écran, aussi vers la droite et la gauche. La vue ne
  défilait pas horizontalement et avait un déplacement de retard verticalement.

## [0.20.0] - 2026-11-06

### Nouveautés

- **MariaDB mis en avant** : le type de connexion s'appelle désormais
  « MySQL / MariaDB », dans l'interface graphique et l'interface terminal.
- **Base facultative pour PostgreSQL et MySQL / MariaDB** : le champ Base peut
  rester vide. MySQL / MariaDB ne sélectionne alors aucune base (les tables de
  toutes les bases restent visibles dans l'explorateur), PostgreSQL se connecte
  à la base du même nom que l'utilisateur.

## [0.19.1] - 2026-10-29

### Corrections

- **« Redémarrer maintenant » depuis l'exécutable** : PowerShell, qui installe
  la mise à jour puis relance l'application, est lancé par son chemin complet.
  Un `PATH` Windows abîmé (guillemets en trop) le rendait introuvable quand
  l'application était ouverte depuis l'Explorateur : rien n'était installé.
  S'il ne peut toujours pas démarrer, la mise à jour s'installe quand même,
  sans relance automatique.

## [0.19.0] - 2026-10-29

### Nouveautés

- **MongoDB** : nouveau type de connexion, dans l'interface graphique et
  l'interface terminal. URI (`mongodb://`, `mongodb+srv://` pour Atlas) ou
  paramètres, base d'authentification, TLS avec CA facultatif ; Azure Cosmos DB
  et Amazon DocumentDB par leur API MongoDB. Explorateur des bases,
  collections, champs (échantillon) et index ; onglet **Documents** avec
  filtre, tri et projection en syntaxe shell, pages de 500, édition dans la
  grille ou dans un éditeur JSON, **Submit** / **Revert** ; mode
  **Agrégation** ; console en syntaxe `mongosh` (sans JavaScript) avec
  complétion des collections, champs et opérateurs, **Formater** et
  confirmation des commandes destructives ; gestion des index ; export /
  import JSON, JSON Lines et CSV.
- **Redis** (et Valkey) : nouveau type de connexion, dans les deux
  interfaces. Bases 0–15 avec leur nombre de clés, clés groupées par préfixe
  `:` avec type et expiration ; onglet **Clés** (motif, type, valeur
  modifiable de chaque type : string, list, set, zset, hash, stream ; TTL,
  renommage) ; console de commandes brutes (`SELECT`, `MULTI` / `EXEC`, `KEYS`
  exécuté par `SCAN`, confirmation de `FLUSHDB`, `FLUSHALL`…), dont les
  lectures de clé se modifient directement dans la grille ; export / import
  JSON et CSV. Noms et valeurs binaires affichés comme dans `redis-cli`
  (`"\xff"`).

### Limites connues

- Non pris en charge : Redis Cluster et Sentinel ; authentification MongoDB
  X.509, AWS et Kerberos ; BSON binaire (`mongodump` / `mongorestore`).
- Un **Submit MongoDB n'est pas atomique** : les écritures partent une à une
  (sans transaction) et l'erreur indique combien ont été appliquées.
- Le parcours des clés Redis (explorateur, interface terminal) s'arrête à
  **5 000 clés** par base ; l'onglet **Clés** et un motif plus précis
  permettent d'aller au-delà.
- CSV MongoDB : `null` et champ absent s'exportent tous deux vides ; à
  l'import, une cellule vide donne un champ absent (une chaîne vide, écrite
  `""`, est conservée).
- MongoDB : des documents lus avec une projection sont en lecture seule ; un
  champ nommé avec `.` ou commençant par `$` se modifie dans l'éditeur JSON ;
  `$out` / `$merge` ne s'exécutent que dans la console, après confirmation.
- Redis : modifier ou supprimer un élément de liste demande `EVAL` (script qui
  vérifie l'élément avant d'écrire).

## [0.18.4] - 2026-10-23

### Améliorations

- **Raccourcis sur macOS** : les infobulles, menus et indications affichent
  les touches de la plateforme : `⌘↩`, `⌥⌘L`, `⇧⌘↩`, `⌘+clic` sur macOS,
  `Ctrl+Entrée`, `Ctrl+Alt+L`, `Ctrl+Maj+Entrée`, `Ctrl+clic` ailleurs.
- **Tout exécuter sans touche de fonction** : `Ctrl+Maj+Entrée` (`⇧⌘↩` sur
  macOS) exécute tout le script comme `F5`, qui demande `fn` sur un clavier
  Mac ; l'instruction au curseur ne s'exécute pas en plus.
- **Grille** : `Ctrl+I` (`⌘I` sur macOS) ajoute une ligne, comme
  `Alt+Inser`, absent des claviers Mac ; sur macOS, `⌘⌫` supprime la ligne
  (`⌘⌦` reste possible).
- **Interface terminal** : des touches de secours fonctionnent dans les
  terminaux macOS par défaut : `Ctrl+E` (instruction au curseur, comme
  `Ctrl+Entrée`), `Ctrl+K` (complétion, comme `Ctrl+Espace`), `Ctrl+G`
  (`F5`), `Ctrl+O` / `Ctrl+L` (`F6` / `F7`), `E` / `I` dans le panneau des
  tables (`Maj+F6` / `Maj+F7`), `+` / `-` hors de l'éditeur (`Alt+=` /
  `Alt+-`). Les indications en bas de l'écran les mentionnent.

### Corrections

- **Complétion sur macOS** : elle s'ouvre avec `⌃Espace`, `⌘Espace` étant
  Spotlight.
- **Formater / Historique sur macOS** : `⌥⌘L` et `⌥⌘E` n'insèrent plus dans
  la console le caractère produit par Option (`¬`, `´`).

## [0.18.3] - 2026-10-23

### Améliorations

- **Fenêtre « Mise à jour »** : un clic sur le numéro de version, en bas à
  gauche, ouvre une fenêtre où se déroule toute la mise à jour : recherche,
  « Vous utilisez la dernière version », ou la version disponible avec ses
  notes de version, **Installer**, **Ignorer cette version** et **Plus tard** ;
  puis le téléchargement (qui peut **Continuer en arrière-plan**) et
  **Redémarrer maintenant**. En cas d'échec, **Réessayer**. Quand une mise à
  jour est disponible ou installée, un bouton bien visible à côté de la version
  (« 0.18.2 disponible », « Redémarrer pour 0.18.2 ») rouvre cette fenêtre ;
  pendant le téléchargement, une roue de progression s'y affiche. Le bandeau
  du haut, affiché quand une mise à jour est trouvée au démarrage, propose
  **Voir la mise à jour** et ne double plus la fenêtre quand elle est ouverte.

## [0.18.1] - 2026-10-23

### Corrections

- **Scripts SQL Server / Azure** : un script (**Tout**, `F5` ou une sélection)
  s'exécute désormais comme dans SSMS, en lots T-SQL séparés par les lignes
  `GO` (`GO 5` répète le lot). Les variables déclarées dans le script sont
  visibles de toutes ses instructions, y compris un `SELECT` placé après le
  `COMMIT` (« Must declare the scalar variable » ne survient plus). Chaque jeu
  de résultats ouvre son propre onglet, un `SELECT` vide garde ses colonnes, et
  une erreur indique la ligne du script (`… (ligne 37 du script)`). Un lot
  ouvrant une transaction sans régler `XACT_ABORT` lui-même s'exécute avec
  `XACT_ABORT ON` (le réglage de la session est rétabli ensuite) et est annulé
  en cas d'erreur ; une transaction laissée ouverte à la fin du script est
  annulée et signalée. Le mode transaction manuelle suit les mêmes lots. Quand
  le script contient des branchements (`IF`, `TRY … CATCH`…), ses jeux de
  résultats s'affichent sous le texte du lot, en lecture seule.
- **Nombre de lignes affectées** : sous `SET NOCOUNT ON` (ou quand le serveur
  ne donne pas de compte), la console affiche « Exécuté » au lieu d'un
  trompeur « 0 lignes affectées ».

## [0.18.0] - 2026-10-23

### Nouveautés

- **Dossiers de connexions** : les connexions se rangent dans des dossiers
  imbriqués (`Clients/ACME/Prod`) : bouton **Nouveau dossier**, menu du dossier
  (**Nouvelle connexion ici**, **Nouveau sous-dossier…**, **Renommer…**,
  **Supprimer**, le contenu remontant d'un niveau), **Déplacer vers…**,
  glisser-déposer sur un dossier ou sur l'en-tête de l'explorateur (racine) et
  champ **Dossier** du formulaire. Dans l'interface terminal : `f`, `m`, `r` /
  `e`, `d`, `Entrée` / `Espace` et `←` / `→`.
- **Masquer des schémas** : **Masquer le schéma**, **Afficher les schémas
  masqués** et **Schémas affichés** dans le formulaire ; les schémas masqués
  sont exclus de `Ctrl+N` et de la complétion des tables (une table saisie à la
  main fonctionne toujours). Interface terminal : `h` et `H`.
- **Navigation par clés étrangères** : les colonnes FK (avec `→ table.colonne`)
  et les clés primaires sont marquées dans la grille, l'explorateur, la
  structure et la complétion. Dans la grille, cliquer sur le lien d'une cellule
  FK (ou `Alt+Entrée`) affiche la ligne liée dans le panneau de valeur, avec
  fil d'Ariane, **Retour**, ses propres clés étrangères et **Référencée par** ;
  `Ctrl+clic` ou **Ouvrir dans un onglet** ouvre la table liée filtrée. Le menu
  contextuel propose **Voir la ligne liée** et **Enregistrements liés**. La
  structure affiche **Lien**, **Clés étrangères** et **Référencée par**, avec
  des liens cliquables.

### Corrections

- MySQL : une valeur contenant un antislash (`\`) était mal écrite dans les
  requêtes générées (modifications de la grille, suppression, navigation) : elle
  pouvait faire échouer la requête ou, avec certaines valeurs, en modifier le
  sens ; c'est corrigé.
- SQL Server / Azure : les valeurs Unicode (accents hors page de code,
  idéogrammes, emoji) sont comparées correctement.
- PostgreSQL : une table partitionnée n'apparaît qu'une fois parmi les tables
  qui en référencent une autre.
- SQLite : les clés étrangères sans colonne cible explicite pointent vers la
  clé primaire.

## [0.17.0] - 2026-10-22

### Modifications

- **Fenêtres de dialogue homogènes** : toutes les fenêtres (connexion,
  structure, historique, recherche de table, export / import / vidage par lot,
  confirmations) ont la même présentation : le titre avec un bouton **×**, un
  contenu qui défile quand il est long, et les boutons toujours visibles en
  bas, **Annuler** à gauche, l'action principale à droite et en couleur, les
  actions destructives en rouge. Leur largeur dépend de leur rôle et ne dépasse
  jamais la fenêtre. `Entrée` déclenche l'action principale (jamais une action
  destructive, et pas dans un champ multiligne ni une liste déroulante
  ouverte, ni avec la touche `Entrée` qui vient d'ouvrir la fenêtre) ;
  `Échap`, **×** ou un clic hors de la fenêtre annulent, partout (sauf si une
  liste déroulante est ouverte : `Échap` la ferme d'abord). Les touches ne
  partent plus vers la console ou la grille restée derrière la fenêtre.
- Les erreurs, le test de connexion en cours et son résultat s'affichent juste
  au-dessus des boutons (un message long défile).
- Libellés : **Quitter quand même** (au lieu de « Fermer quand même ») pour
  quitter avec des modifications ou des transactions en attente ; pour terminer
  une transaction, **Commit** est l'action principale et **Rollback** est en
  rouge. Les boutons des fenêtres de l'historique (**Insérer**, **Copier**), de
  la recherche de table (**Ouvrir**), de la structure (**Appliquer** /
  **Supprimer**, **Fermer**) et du traitement par lot (**Exporter**,
  **Importer**, **Vider…**) sont dans la barre du bas ; ce qui manque pour
  lancer un traitement par lot est indiqué au-dessus du bouton.
- **Vider les tables** : la confirmation liste maintenant toutes les tables à
  vider (la liste défile ; elle s'arrêtait à 12).

### Corrections

- **Mise à jour sous Windows** : « Redémarrer maintenant » n'appliquait pas la
  mise à jour quand l'app avait été lancée par un double-clic sur l'exe (le
  relancement échouait avec « Descripteur non valide ») ; depuis un terminal il
  fonctionnait déjà.

## [0.16.0] - 2026-10-22

### Nouveautés

- **Complétion contextuelle** : dans les consoles, les barres `WHERE` /
  `ORDER BY` de la vue d'une table et l'éditeur de l'interface terminal, la
  complétion propose les colonnes des tables citées dans l'instruction sous le
  curseur. `alias.` donne les colonnes de cette table, les jointures préfixent
  les noms ambigus, et `INSERT INTO t (…)` et `UPDATE … SET` complètent les
  colonnes de `t`. Le type et la clé primaire sont affichés, les noms sont
  protégés selon le moteur et les colonnes se chargent en arrière-plan.
  `Ctrl+Espace` ouvre la liste, `↑` / `↓` choisissent, `Entrée` ou `Tab`
  valident, `Échap` ferme.
- **Historique des requêtes refait** (`Ctrl+Alt+E`) : un résumé par entrée avec
  la connexion, l'heure et la durée, un aperçu du SQL avec coloration, les
  boutons **Insérer** et **Copier**, et une recherche dans le SQL et le nom de la
  connexion.
- **IAM Google Cloud pour Cloud SQL** : connexion à une instance Cloud SQL
  PostgreSQL ou MySQL avec votre compte Google, sans mot de passe ni proxy.
  Choisissez **Authentification : IAM Google Cloud** dans le formulaire (à côté
  du port dans l'interface terminal) et indiquez votre **Compte Google** ;
  l'app obtient le jeton avec `gcloud` (après `gcloud auth login`), se connecte
  en TLS (au moins *Obligatoire*) et renouvelle le jeton avant son expiration.
  Le formulaire affiche le nom d'utilisateur que la base attend (l'adresse
  complète pour PostgreSQL, la partie avant `@` pour MySQL). Voir
  [IAM Google Cloud](https://github.com/Ajustor/storingUnicorns#iam-google-cloud-cloud-sql).

### Corrections

- **Historique** : un `history.json` enregistré avec un BOM était lu comme vide
  puis écrasé ; il est maintenant lu correctement.
- **Historique** : les doublons qui ne différaient que par les fins de ligne
  (CRLF / LF) sont fusionnés.
- Les caractères emoji et symboles ne s'affichent plus comme des cases.
- Les listes déroulantes et la recherche de la vue d'une table sont assez larges
  pour leur contenu.

## [0.15.1] - 2026-10-16

### Corrections

- **Azure AD interactif** : une note de tenant abîmée dans le trousseau du
  système est ignorée au lieu d'être mal lue (un tenant `../x` était lu comme
  `x`), et son adresse de connexion doit être exactement celle d'un service
  Microsoft connu.
- Une connexion Azure AD sans tenant connu qui est refusée efface aussi la note
  de son tenant.
- Les connexions sans tenant connu des clouds Azure Government et Azure Chine
  sont gardées à part de celles du cloud public.

## [0.15.0] - 2026-10-16

### Nouveautés

- **Azure AD interactif sans configuration, comme DataGrip** : plus besoin de
  tenant ni d'application. Comme les drivers SQL Server de Microsoft, l'app
  demande au serveur Azure SQL le tenant de ses utilisateurs Entra ID et se
  connecte avec l'application de ces drivers, déjà autorisée pour Azure SQL :
  votre organisation n'a plus rien à enregistrer. Seul le compte reste à
  indiquer, et il est facultatif. Voir
  [Azure AD interactif](https://github.com/Ajustor/storingUnicorns#azure-ad-interactif).

### Modifications

- Le tenant et l'ID client de l'application d'une connexion Azure AD
  interactive deviennent facultatifs et passent dans les **Options avancées**
  du formulaire (repliées, sauf s'ils sont renseignés ; `auto` dans l'interface
  terminal), pour une organisation qui bloque l'application des drivers
  Microsoft ou préfère la sienne. Le tenant `organizations` est accepté. Les
  connexions existantes gardent leur tenant et leur application.
- Les messages d'erreur de la connexion Azure AD tiennent compte de
  l'application utilisée : avec celle des drivers Microsoft, un consentement
  refusé invite à demander l'accord d'un administrateur ou à indiquer
  l'application de votre organisation.

## [0.14.0] - 2026-10-15

### Nouveautés

- **Azure SQL : connexion avec votre propre compte Entra ID, par le
  navigateur**, comme le mode *Active Directory Interactive* de SSMS, MFA
  comprise et sans installer Azure CLI. Choisissez l'authentification
  **Azure AD interactif (navigateur)**, puis saisissez le tenant de votre
  organisation (GUID ou domaine), l'ID client de l'application qu'elle a
  enregistrée dans Entra ID et, si vous le souhaitez, votre compte. La page de
  connexion s'ouvre dans le navigateur ; un bandeau permet d'en copier le lien
  (si le navigateur ne s'est pas ouvert) ou d'annuler. Les connexions
  suivantes, même après un redémarrage, se font sans navigateur tant que le
  jeton de renouvellement, gardé dans le trousseau du système, reste valable.
  « Oublier la connexion Azure AD » dans le menu de la connexion l'efface. Voir
  [Azure AD interactif](https://github.com/Ajustor/storingUnicorns#azure-ad-interactif)
  pour enregistrer l'application et créer l'utilisateur dans la base. Dans
  l'interface terminal, le lien s'affiche dans la barre d'état et `Échap`
  annule.

- Les reconnexions automatiques d'une connexion Azure AD interactive (après
  une requête interrompue, ou pour la session d'une transaction manuelle)
  n'ouvrent jamais le navigateur : quand le jeton ne peut plus être renouvelé,
  elles échouent avec « Session Azure AD expirée » jusqu'à ce que vous vous
  reconnectiez.

- **Redémarrer plus tard après une mise à jour.** Le bandeau « Version x
  prête » propose **Redémarrer maintenant** et **Plus tard** : la mise à jour
  s'applique alors à la fermeture. En attendant, la version de la barre d'état
  affiche `v0.13.0 → x` ; un clic réaffiche le bandeau. Annuler la fermeture
  (modifications ou transaction en attente) annule aussi le redémarrage.

### Modifications

- L'authentification Azure « Azure AD », qui utilise le jeton d'Azure CLI,
  s'appelle désormais **Azure CLI**. Les connexions existantes ne changent pas.
- Interface terminal : une connexion s'ouvre en arrière-plan, l'interface reste
  utilisable pendant ce temps et `Échap` l'annule.

## [0.13.0] - 2026-10-14

### Nouveautés

- **Mode de transaction manuel, comme dans DataGrip.** Le sélecteur
  **Tx : Auto / Manuel** de la barre d'outils des consoles et des onglets de
  données s'applique à toute la connexion. En **Auto**, chaque instruction est
  validée tout de suite, comme avant. En **Manuel**, requêtes et Submit
  s'accumulent dans une transaction ouverte sur une session dédiée : les
  grilles montrent déjà vos changements, et vous les validez avec **Commit**
  ou les annulez avec **Rollback**. Le nombre d'instructions en attente reste
  affiché. Un Submit en échec n'annule que lui-même, le reste de la
  transaction est conservé.

- Repasser en Auto avec une transaction en cours demande s'il faut la valider
  ou l'annuler, et quitter l'application prévient qu'une transaction est encore
  ouverte. Se déconnecter annule la transaction en cours.

### Limites connues

- MySQL : une instruction DDL (`CREATE`, `ALTER`…) valide implicitement ce qui
  la précède dans la transaction.
- SQLite : un import ou un vidage lancé depuis l'explorateur pendant une
  transaction manuelle avec écritures peut échouer avec « database is locked ».
- Pas encore disponible dans l'interface terminal.

## [0.12.0] - 2026-10-13

### Nouveautés

- **macOS : installation en une ligne dans le Terminal**, désormais la méthode
  recommandée sur Mac :
  `curl -fsSL https://ajustor.github.io/storingUnicorns/install-macos.sh | bash`.
  Le script télécharge la dernière version, vérifie son SHA-256, installe
  **storingUnicorns.app** dans `~/Apps` (où Spotlight la trouve) et ajoute la
  commande `storingUnicorns` au `PATH`. Installée ainsi, l'app n'affiche plus
  d'avertissement « app dangereuse » et n'est pas bloquée par macOS 26. Relancez
  la commande pour réinstaller ; l'app continue ensuite de se mettre à jour
  toute seule.

- **Version en cours dans la barre d'état**, tout à gauche : `v0.x.y` dans
  l'interface graphique (un clic vérifie les mises à jour, comme avant) et dans
  l'interface terminal.

### Modifications

- La page de téléchargement présente d'abord l'installation macOS par le
  Terminal. Avec le `.dmg`, glissez l'app ailleurs que dans un dossier
  « Applications » : macOS 26 y bloque les apps non notarisées.

## [0.11.0] - 2026-10-09

### Nouveautés

- **macOS : une vraie application.** `storingUnicorns-macos-arm64.dmg` contient
  **storingUnicorns.app**, à glisser dans Applications. Lancée depuis le Finder
  ou le Dock, elle reprend le `PATH` de votre shell de connexion : Azure CLI
  (`az`) est trouvé pour l'authentification Azure AD.
- **Linux : une AppImage.** `storingUnicorns-linux-x64.AppImage`, avec son icône
  et son entrée de menu, se met à jour sur place.
- **Commande `storingUnicorns` dans le `PATH`.** L'app macOS et l'AppImage
  créent au lancement un lien dans `/usr/local/bin` ou `~/.local/bin` (ajouté si
  besoin au fichier de démarrage du shell) : `storingUnicorns tui` marche depuis
  un nouveau terminal.
- **Azure SQL : identité managée affectée par l'utilisateur.** Le champ
  « ID client de l'identité » choisit l'identité à utiliser (vide = identité
  système). Sur App Service, Functions et Container Apps, seule l'identité
  système est prise en charge pour l'instant.
- **Azure SQL : cloud déduit de l'hôte.** Les serveurs Azure Government
  (`*.database.usgovcloudapi.net`) et Azure Chine (`*.database.chinacloudapi.cn`)
  obtiennent un jeton pour le bon cloud ; le cloud détecté s'affiche à côté de
  l'hôte. Un nom personnalisé (alias DNS) est traité comme le cloud public. Si
  Azure CLI est réglé sur un autre cloud, le message d'erreur indique la
  commande `az cloud set --name …` à lancer.

### Corrections

- **Azure SQL : l'authentification « Managed Identity » utilisait en réalité
  Azure CLI.** Elle interroge désormais le point de terminaison d'identité
  managée de la ressource Azure, avec un message clair quand la machine n'en a
  pas.
- **Azure SQL : le certificat du serveur est vérifié.** Les connexions Azure
  (jeton Entra ID comme authentification SQL) acceptaient n'importe quel
  certificat alors qu'un jeton ou un mot de passe est envoyé au serveur. Les
  connexions SQL Server ne changent pas.

## [0.10.0] - 2026-10-09

### Nouveautés

- **Connexions chiffrées (SSL/TLS)** pour PostgreSQL et MySQL : mode SSL
  (désactivé, préféré, obligatoire, vérification de l'autorité ou complète) et
  certificat CA optionnel. Les certificats du système sont reconnus. Le mode
  « vérification de l'autorité » contrôle encore le nom du serveur (limite de
  la bibliothèque sqlx) : le mode obligatoire chiffre sans vérifier.
- **Modèles de connexion** : MariaDB, PlanetScale, CockroachDB, TimescaleDB,
  Supabase, Neon et Redshift, avec le bon port et le bon mode SSL ; le produit
  s'affiche dans l'explorateur.
- **Coller une URL** (`postgresql://…?sslmode=require`) remplit le formulaire de
  connexion.

### Corrections

- Les mots de passe contenant `@`, `:`, `/`, `#`, `?` ou `%` fonctionnent. Un
  mot de passe saisi encodé pour contourner le problème (par exemple `p%40ss`
  pour `p@ss`) doit désormais être saisi tel quel.
- Les index et clés étrangères absents d'un serveur (CockroachDB, Redshift)
  n'empêchent plus d'afficher la table.

## [0.9.1] - 2026-10-09

Première version publiée de la 0.9 : la publication de la 0.9.0 avait échoué
sous Linux et macOS.

### Corrections

- **Mise à jour automatique derrière un proxy d'entreprise ou un antivirus** :
  elle fait confiance aux certificats du système (trousseau macOS, magasin
  Windows, certificats du système sous Linux) au lieu des seuls certificats
  intégrés au binaire.
- **Linux** : OpenSSL est intégré au binaire, qui ne dépend plus de la version
  installée sur la distribution.
- Les tests passent sous Linux et macOS (un test de l'installeur Windows
  utilisait des chemins Windows).

### Interne

- Les tests et le build tournent sur Linux, macOS et Windows à chaque pull
  request, avec une vérification que le binaire ne dépend d'aucune bibliothèque
  absente d'un système nu (Homebrew sous macOS, OpenSSL sous Linux).

## [0.9.0] - 2026-10-08

### Nouveautés

- **Interface graphique** inspirée de DataGrip, ouverte par défaut.
- **Explorateur** : plusieurs connexions ouvertes en même temps, chacune avec sa
  couleur ; schémas, tables, colonnes, clés et index.
- **Consoles SQL** : un onglet de résultat par instruction (épinglable), onglet
  « Sortie » avec le journal d'exécution, historique des requêtes (`Ctrl+Alt+E`),
  formatage (`Ctrl+Alt+L`), autocomplétion ; affichage limité à 1000 lignes.
  `Échap` annule une requête en cours sans figer l'interface.
- **Éditeur de données** : pagination, filtre `WHERE` et tri `ORDER BY`, tri par
  clic sur l'en-tête, édition directe des cellules, ajout et suppression de lignes ;
  `Submit` applique tout en une seule transaction, `Revert` annule.
- Panneau de valeur (JSON mis en forme), onglet DDL, recherche de table (`Ctrl+N`).
- Fenêtres de structure de table, d'import, d'export et de vidage, avec progression
  ligne par ligne pendant les imports.
- **Mises à jour automatiques** : l'application propose les nouvelles versions et
  s'installe toute seule ; `storingUnicorns update` fait de même en ligne de commande.
- Installation en une ligne (`curl … | sh` ou `irm … | iex`) et installateur Windows `.msi`.
- Le TUI reste disponible : `storingUnicorns tui`.

### Changements

- `storingUnicorns` sans argument ouvre désormais l'interface graphique.
  `--debug` et `--no-animations` seuls continuent de lancer le TUI.

### Corrections

- Le nombre de lignes modifiées est désormais exact : l'import CSV ne duplique
  plus les lignes déjà présentes.
- MySQL : transactions et métadonnées (clés, index) fiables.
- SQL Server : les transactions sont atomiques.
- PostgreSQL et SQL Server : décodage correct de types auparavant mal affichés.
- `NULL` est affiché comme tel, quel que soit le type de la colonne.
- Le mode debug du TUI n'exécute plus les `UPDATE` et `INSERT`.

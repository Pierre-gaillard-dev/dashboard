# 0007 — Session et appels à l'API

- Statut : Accepté

## Contexte

Côté API, l'authentification est décidée et implémentée ([owner-auth](../../../../docs/security/owner-auth.md)) : l'app obtient un ID token Google par le navigateur système, l'échange contre un jeton d'accès (15 min) et un jeton de renouvellement (30 jours glissants), puis appelle l'API avec `Authorization: Bearer`. Le client de l'API est généré ([décision 0005](0005-client-api-openapi-to-rust.md)).

Restait à décider, côté app : où vivent les identifiants du client Google, où sont gardés les jetons, comment un appel réseau cohabite avec la boucle de GTK, quelle API l'app appelle, et qui renouvelle le jeton.

## Décision

### Connexion

- Le flux reste celui d'[owner-auth](../../../../docs/security/owner-auth.md) : navigateur système, redirection vers `http://127.0.0.1:<port>` avec PKCE, puis `POST /v1/auth/google/token`.
- L'ID et le secret du client Google « Application de bureau » sont **injectés à la compilation**, depuis `apps/ubuntu/.env` (ignoré par git). Ils ne sont jamais dans le dépôt.

Une variante a été écartée : laisser l'API échanger le code auprès de Google, pour que l'app ne contienne aucun identifiant. Elle n'apporte pas de sécurité. Le secret d'un client de bureau n'est pas confidentiel pour Google : la protection vient de PKCE, de la redirection limitée au port local et du filtre sur l'email, identiques dans les deux cas. Elle coûtait deux routes publiques de plus.

### Jetons

- Le jeton de renouvellement est gardé dans le **trousseau du système** (Secret Service, GNOME Keyring sur Ubuntu), avec la crate `oo7`.
- Le jeton d'accès ne vit qu'en mémoire.

### Appels réseau

- Un **runtime tokio** tourne dans ses propres fils, démarré avec l'app. `reqwest` et le trousseau s'exécutent dessus.
- `services/` lance un appel sur ce runtime et attend son résultat depuis le fil de l'interface (`glib::spawn_future_local`). Les widgets ne voient jamais tokio.

### Adresse de l'API

- Valeur par défaut fixée à la compilation : `http://localhost:3000` en debug, la valeur de `OVERKILL_API_URL` du fichier `.env` en release.
- La variable d'environnement `OVERKILL_API_URL` la remplace au lancement.

### Session

- Un service `Session` détient les jetons. C'est un objet GObject, créé par l'application, dont la propriété `state` vaut _inconnu_ (au démarrage), _déconnecté_ ou _connecté_. Les widgets s'y lient, comme à n'importe quelle propriété ([décision 0003](0003-widgets-gobject-sans-relm4.md)).
- Un échec est exposé par son type (session expirée, compte refusé, API injoignable…), pas par une phrase : le texte appartient à l'écran.
- Lui seul **renouvelle** le jeton d'accès : au moment d'un appel, si le jeton expire dans la minute, et une fois de plus si l'API répond 401. Les renouvellements passent l'un après l'autre : l'API refuse un jeton de renouvellement déjà remplacé, y compris quand deux demandes partent ensemble.
- Si le renouvellement est refusé, la session passe à _déconnecté_ et le trousseau est vidé.
- Si l'API ou le trousseau ne répond pas au démarrage, l'état reste _inconnu_ et rien n'est oublié : la reprise peut être retentée.
- L'onglet du navigateur n'annonce la réussite qu'une fois le compte accepté par l'API.

## Conséquences

- Les identifiants Google se lisent dans le binaire. C'est accepté (voir plus haut). Les changer demande de recompiler.
- Sans trousseau actif, l'app ne peut pas retenir la connexion : elle le signale, sans repli sur un fichier.
- L'app gagne deux dépendances lourdes : `tokio` et `oo7`.
- Les autres services de données (projets, tickets) suivront le modèle de `Session` : un objet GObject qui expose son état en propriétés.
- À faire avant le premier essai réel : créer le client « Application de bureau » dans la console Google et ajouter son ID à `GOOGLE_NATIVE_CLIENT_IDS` ([google-oauth](../../../../docs/development/google-oauth.md)).
- Pas encore vérifié : la connexion avec un vrai compte Google, et si Google exige le secret pour ce type de client (sa documentation ne le dit pas, des retours de développeurs disent que oui). Le reste est testé sur un faux serveur ; l'écriture dans le trousseau l'a été pour de vrai.
- L'écran de connexion est décrit dans [connexion.md](../connexion.md) et reste à coder.

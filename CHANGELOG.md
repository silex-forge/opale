# Journal des versions d'Opale

## 0.4.1 — 2026-12-24 · « La relecture »

Les suites d'une relecture indépendante de la 0.4.0 (huit constats moyens,
treize mineurs). Tout est traité ici sauf M5, sujet du jalon suivant, et la
preuve sur carte de M1, qui en dépend ; c'est dit.

- **Rupture d'API** (dépôt non publié, aucun utilisateur) : `Scene::frame`
  ne vide plus les zones abîmées (`Scene::done` le fait, après un rendu
  réussi) ; `Draw` porte `system` ; `Tirage::Couche` porte `opaque` ; le
  trait `Carte` gagne `update` et `abandon` ; les décodeurs de réponse
  comparent l'identifiant d'objet au lieu de l'écrire ; `RingError::Layout`,
  `DecodeError::Handle`, `CarteError::Budget`, quatre refus de `Capset`.
- **Couches du système** (M2) : toujours devant les couches d'applications
  (`push`, `raise`), tirées sans mélange, noir opaque là où leur surface ne
  couvre pas leur rectangle. Une application ne recouvre jamais une fenêtre
  du système et ne se voit jamais à travers.
- **Image qui échoue** (M3) : la scène garde ses zones abîmées, `render`
  prévient la carte (`Carte::abandon`), l'image suivante recompose. Essai :
  une carte qui échoue à chacun de ses appels, écran final comparé au
  témoin.
- **Arrondis** (M1) : `fragment-couche` arrondit son produit sur huit bits
  (nœud `Floor`), pour qu'une carte réelle rende ce que rend `FausseCarte`.
  Non prouvé sur une carte à cette version.
- **`opale-vk`** (M4, m4 à m6) : liste blanche réduite aux 63 commandes
  employées ; 65 flux de référence, un par commande au moins ; 35 réponses
  de référence écrites par les encodeurs du serveur, lues par les 33
  décodeurs ; essais qui refusent une commande sans flux, un flux non
  comparé, un décodeur sans réponse. Identifiant redit par l'hôte comparé
  (`Handle`), comptes de l'hôte bornés à 1 024, longueurs données par une
  expression ou par une structure sœur contrôlées. Les 41 flux ajoutés ont
  concordé du premier coup.
- **Harnais de référence dans le dépôt** (m12) :
  `crates/opale-vk/tests/reference/harnais/` (C, jamais compilé par Cargo)
  et `regenerer.sh`, rejoué : les 23 flux d'origine sont inchangés.
- **Anneau** (M6, m1 à m3) : `FATAL` et panne mémoire définitifs,
  disposition rejugée, 400 campagnes par propriétés. Réponses : coupe à
  chaque longueur et 3 000 réponses hostiles par décodeur.
- **Nuanceurs** (M7, m10) : chaque sorte de nœud émise et relue par `naga`,
  opérandes dans l'ordre ; `link` juge l'accord des deux étages d'un
  pipeline ; `TRIANGLE` relie le nuanceur à la référence du banc.
- **Capset** (m7) : registre Vulkan 1.1 au moins, protocole Venus 3 au
  moins, plusieurs lignes de temps.
- **Mémoire de carte** (m8, m9) : budget d'octets (256 Mio par défaut),
  côté maximal de 16 384, mise à jour d'une surface par zone.
- **Essai d'identité** (m11) : `outils/opale-essai`, commun au banc à venir ;
  écrans jusqu'à 160 pixels, surfaces non prémultipliées, zones partielles,
  couches du système.
- **Banc** (m13) : lectures et écritures volatiles de la mémoire partagée.
- **CI** (M8) : limite dite au README ; rien de nouveau n'y est joué qui
  demanderait une carte.
- **Honnêteté** : les essais des corrections de l'anneau, de la scène, du
  rendu et du générateur ont été vus rouges avant le code. Ceux du capset,
  de `link`, des nœuds, des flux et des réponses ont été écrits avec ou
  après le code : ils ont été éprouvés par des défauts glissés à la main
  (19 défauts tués ; un vingtième, la borne d'un tableau de réponse retirée,
  a survécu à la campagne hostile et a donné un essai de plus, qui le tue),
  contrôle fait une fois, hors de la porte.

## 0.4.0 — 2026-12-24 · « Le premier triangle »

Quatrième jalon : la première preuve de bout en bout, sur la carte de la
machine de développement.

- **`opale-venus`** (`no_std`, sans `unsafe`, sans allocation) : le jeu de
  capacités de Venus lu et jugé (`Capset::parse`) ; l'anneau de commandes
  (`Ring`) derrière le trait de mémoire partagée `Shared`, qui refuse pour
  de bon un hôte dont `head` recule ou dépasse `tail`, dit `STATUS_FATAL`,
  et ne boucle jamais de lui-même.
- **`outils/opale-banc`** (hôte ; `std` et `libc`, décision provisoire Q3) :
  lance son `virgl_test_server --venus`, parle le protocole vtest
  (version 4), ouvre une session Venus sur l'anneau, rend un triangle avec
  les nuanceurs d'Opale, le relit par une mémoire projetée et le compare à
  une référence calculée. `./check.sh --carte` le joue.
- **Prouvé** sur l'hôte (Mesa 26.3.2, carte Intel intégrée, virglrenderer
  1.3.0) : 72 commandes Venus exécutées par le décodeur réel, deux modules
  SPIR-V d'Opale acceptés par un pilote réel, image de 256 × 256 identique
  au pixel à la référence.
- **Contrôles faits une fois à la main** : sans tirage, 8 192 pixels
  diffèrent ; sans copie, le motif posé avant le rendu est relu ; un
  pipeline inconnu met l'anneau en état `FATAL`, dit avec le journal du
  serveur.
- **Hostile et borné** : réponses vtest jugées (numéro, longueur), un seul
  descripteur par mémoire, taille vérifiée avant projection, réponses Venus
  copiées avant décodage, comptes et attentes bornés. Le seul `unsafe` du
  dépôt est dans `outils/opale-banc/src/sys.rs` (réception d'un descripteur,
  projection), chaque bloc justifié.
- **Non prouvé** : rien sur Silex ; textures, échantillonneurs et
  descripteurs ; présentation et cadence ; le trait `Carte` sur une carte
  réelle. Détail au README.
- Écarts : une commande ne dépasse pas la moitié de l'anneau ; la
  surveillance de l'anneau n'est pas demandée ; la barrière est lue par
  `vkGetFenceStatus` (l'hôte refuse les attentes bloquantes).

## 0.3.0 — 2026-12-24 · « Le plan »

Troisième jalon : la scène, le planificateur et la carte de référence.

- **`opale-scene`** (`no_std` + `alloc`, sans `unsafe`, sans dépendance) :
  couches de l'arrière vers l'avant (aplat ou surface, opacité, couche du
  système toujours opaque), zones abîmées bornées (16, puis fondues), et
  `Scene::frame` qui rend une passe par zone abîmée. Au repos, une image
  vide.
- **`opale-rendu`** : le trait `Carte`, la liste fermée des tirages
  (`Aplat`, `Couche`), le planificateur `render` qui juge l'image entière
  avant le premier appel à la carte (passes dans l'écran, tirages dans leur
  passe, surfaces rognées à ce qu'elles ont), et `FausseCarte`, carte
  logicielle stricte en entiers.
- **Identique au pixel** : 300 scènes au hasard de 60 pas, comparées après
  chaque pas à une composition simple écrite à part dans l'essai.
- **Aucun rendu au repos** : une image vide ne donne aucun appel à la carte
  (compteurs de `FausseCarte`), vérifié à chaque pas sans changement.
- Défaut trouvé par les essais avant le commit : l'union de deux rectangles
  dont l'étendue dépasse 2³² pixels rendait un rectangle vide ; elle est
  maintenant bornée.
- Contrôle par quatre défauts glissés à la main : chacun fait échouer
  l'essai de composition (fait une fois, hors porte).
- Hors de ce jalon : effets, transitions, mise à l'échelle, plusieurs
  écrans, réalisation Vulkan du trait `Carte`.
- Le générateur de hasard des essais est local à l'essai ; `gres-essai`
  (campagnes à graine rejouable) le remplacera quand le dépôt épinglera
  Grès par `dependances.toml`.

## 0.2.0 — 2026-12-24 · « La lumière »

Deuxième jalon : l'assembleur SPIR-V maison et les premiers nuanceurs.

- **`opale-nuanceur`** (`no_std`, sans `unsafe`, sans allocation, sans
  dépendance) : une représentation typée et bornée des nuanceurs (au plus
  128 nœuds en ligne droite, ni boucle ni branche), son jugement
  (`Shader::check` : références vers l'arrière seulement, types, règles de
  l'étage, bloc de constantes poussées en std430 sans recouvrement), et
  l'émetteur SPIR-V 1.0 (`spirv::emit`) à identifiants fixes.
- **Quatre nuanceurs** : `sommet-triangle`, `fragment-aplat`, `sommet-quad`,
  `fragment-couche`, avec leurs modules commités (`spv/`, de 404 à 1 124
  octets) ; un essai refuse un module qui n'est pas celui que l'émetteur
  écrit, ou un fichier de `spv/` sans nuanceur.
- **Validation** : `naga` 31 en dépendance d'essai de l'hôte seulement
  (décision provisoire Q2) lit et valide les quatre modules ; l'essai a
  d'abord échoué (échantillonneur combiné que `naga` ne lit pas :
  `InvalidId(99)`), d'où le choix ci-dessous. `spirv-val` de Khronos les
  accepte aussi (joué à la main, hors porte).
- **Sens des nuanceurs** : un interprète de la représentation, dans les
  essais, vérifie ce que chacun calcule.
- **Écart par rapport à la conception** : texture et échantillonneur
  séparés (ensemble 0 pour les textures, ensemble 1 pour l'échantillonneur
  de la passe), dit au README.
- La porte refuse toujours toute dépendance tierce normale ou de
  construction dans le produit ; `naga` n'entre que par
  `[dev-dependencies]`.
- Non prouvé à ce jalon : qu'un pilote Vulkan accepte ces modules et rende
  ce que l'interprète calcule.

## 0.1.0 — 2026-12-24 · « Le fil »

Premier jalon : l'encodage Venus, engendré.

- Dépôt créé (local, non publié), sur la forme de Grès : licence « MIT OR
  Apache-2.0 », porte `check.sh`, CI prête, lints du produit repris de Grès.
- **`opale-vk`** (`no_std`, sans `unsafe`, sans allocation, sans
  dépendance) : le flux de `VK_EXT_command_serialization` écrit à la main
  (`cs.rs` : écriture dans une tranche bornée, lecture bornée d'une réponse)
  et le sous-ensemble de Vulkan **engendré** : 80 commandes de la liste
  blanche, 41 lectures de réponse, 86 structures, 23 sortes de poignées,
  les énumérés du cœur 1.0 et 1.1.
- **`opale-gen`** (outil de l'hôte, aucune dépendance) : lecteur XML
  minimal, registre, émission par liste blanche
  (`outils/opale-gen/liste-blanche.txt`). Toute forme inconnue est une
  erreur. Un essai refuse un source commité qui n'est pas celui que le
  générateur écrit.
- **Registres épinglés** : `tiers/venus/` porte `vk.xml`,
  `VK_EXT_command_serialization.xml` et `VK_MESA_venus_protocol.xml` copiés
  de venus-protocol `c26b440a5fb6a861b7e38deeeb18aed786d3ae6b`, avec leurs
  avis (« Apache-2.0 OR MIT ») et leurs sommes, vérifiées par la porte.
- **Flux de référence** : 23 commandes comparées octet par octet aux
  encodeurs du pilote que produit le générateur de référence de
  venus-protocol. Les 23 ont concordé au premier essai. Le programme C qui
  a écrit les vecteurs est gardé hors dépôt (Rust seul) : limite dite au
  README.
- Confirmé contre le code de référence (c'était « non vérifié » dans la
  conception, § 2.4) : l'identifiant d'un objet créé est choisi par l'invité
  et part dans le paramètre de sortie ; une sortie qui n'est ni poignée ni
  compte ne part que comme pointeur présent.
- Les cinq questions ouvertes de la conception sont tranchées par leurs
  décisions par défaut, notées **provisoires** au README.
- Non prouvé à ce jalon : rien n'a encore été envoyé à un vrai serveur de
  rendu ; le décodage des réponses n'est éprouvé que sur des réponses
  écrites à la main.

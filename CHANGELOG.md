# Journal des versions d'Opale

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

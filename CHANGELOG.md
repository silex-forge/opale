# Journal des versions d'Opale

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

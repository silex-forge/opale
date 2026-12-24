# Opale

**Le moteur de rendu accéléré de Silex : la scène de composition, son rendu
par la carte graphique, et les programmes de la carte.**

Opale est une pierre du système d'exploitation
[Silex](https://github.com/silex-forge/silex), un micro-noyau à capacités
écrit en Rust. Elle est distincte de Jaspe (l'interface) et de Quartz (les
pilotes). Sous QEMU, elle parle Vulkan à l'hôte par le protocole Venus de
virtio-gpu ; ses nuanceurs sont des modules SPIR-V qu'elle assemble
elle-même. Les effets (transparence, ombre, flou) n'existent qu'en rendu
accéléré : le rendu processeur de Jaspe reste opaque et sans animation.

L'opale est une pierre qui ne vaut que par la lumière qu'elle renvoie.

**État : 0.3.0** — trois jalons : l'encodage Venus du sous-ensemble de
Vulkan dont Opale a besoin, engendré depuis les registres XML par liste
blanche et comparé octet par octet à des flux de référence ; l'assembleur
SPIR-V maison et les quatre premiers nuanceurs, validés par un lecteur
indépendant ; la scène, le planificateur derrière le trait `Carte` et la
carte logicielle de référence, identique au pixel à une composition simple.
Rien ne tourne encore sur Silex ni sur une carte réelle ; ce dépôt n'est pas
publié.

La conception complète (état des lieux, protocole Venus, architecture,
jalons O0 à O7, carte Intel) est dans le dépôt de l'assemblage :
`.superpowers/scratch/opale/conception-opale.md`.

## Décisions provisoires

Les cinq questions ouvertes de la conception (§ 6) sont tranchées par leurs
décisions par défaut. Ce sont des **décisions provisoires du coordinateur**,
pas encore confirmées par l'utilisateur ; chacune est réversible.

| N° | Question | Décision provisoire |
|---|---|---|
| Q1 | `opaled`, processus à part ou bibliothèque dans le bureau ? | processus à part |
| Q2 | `naga` pour valider les modules SPIR-V ? | oui, en dépendance d'essai de l'hôte seulement, jamais liée à un binaire de Silex |
| Q3 | `libc` pour recevoir des descripteurs de fichier sur une prise Unix ? | oui, dans l'outil vtest de l'hôte seulement, jamais dans ce qui tourne sur Silex |
| Q4 | fichiers de `i915`/`xe` marqués MIT | lus, jamais copiés |
| Q5 | cadence sous QEMU | 50 images par seconde |

## Principes

- **Rust seul**, ni C ni crate `*-sys`. Les crates du produit (`crates/`)
  sont `no_std`, `#![forbid(unsafe_code)]`, **sans dépendance tierce**.
- **Ce qui vient de l'hôte ou de la carte est hostile et borné** : toute
  réponse se lit depuis une copie privée, par un décodeur qui refuse un type
  inattendu, un compte hors borne, une taille qui ne tient pas.
- **Aucun nuanceur étranger** : les modules SPIR-V sont ceux d'Opale, figés
  à la construction.
- Les outils de l'hôte (`outils/`) ne sont jamais livrés ; eux seuls peuvent
  avoir `std` et, quand une décision le dit, une dépendance d'essai.

## Organisation du dépôt

| Chemin | Rôle | `no_std` |
|---|---|---|
| `crates/opale-vk` | sous-ensemble de Vulkan : types, structures, une fonction d'encodage par commande, le décodage des réponses. Source **engendré** (`src/genere.rs`), plus le flux écrit à la main (`src/cs.rs`). Aucune allocation | oui |
| `crates/opale-nuanceur` | nuanceurs : représentation typée et bornée (`Shader`, `Node`), son jugement (`check`), l'émetteur SPIR-V (`spirv::emit`), les nuanceurs du produit et leurs modules commités (`spv/`). Aucune allocation | oui |
| `crates/opale-scene` | la scène retenue : couches, opacité, zones abîmées ; rend par image une liste de passes et de tirages qui ne sait rien de la carte. `alloc` | oui |
| `crates/opale-rendu` | le planificateur (`render`) derrière le trait `Carte`, la liste fermée des tirages (`Aplat`, `Couche`), et `FausseCarte`, la carte logicielle de référence. `alloc` | oui |
| `outils/opale-gen` | générateur d'`opale-vk` : lecteur XML minimal, registre, émission. Hôte, aucune dépendance | non |
| `tiers/venus/` | les trois registres XML, copiés de venus-protocol à une révision épinglée, avec leurs avis de licence (`PROVENANCE.md`, `SHA256SUMS`) | — |

## `opale-vk` : engendré, pas écrit à la main

```
cargo run -p opale-gen
```

lit `tiers/venus/vk.xml`, `VK_EXT_command_serialization.xml`,
`VK_MESA_venus_protocol.xml` et la liste blanche
`outils/opale-gen/liste-blanche.txt`, et écrit
`crates/opale-vk/src/genere.rs` : les commandes de la liste (80
aujourd'hui, sur 453), les structures qu'elles atteignent (86), leurs
énumérés (cœur 1.0 et 1.1), et les seules structures admises dans une chaîne
`pNext`.

- Une forme que le générateur ne connaît pas (pointeur de pointeur, champ de
  bits, tableau à deux dimensions, pointeur dans une sortie) est une
  **erreur** : rien n'est deviné.
- Un essai (`outils/opale-gen/tests/a_jour.rs`) refuse un source commité qui
  n'est pas exactement celui que le générateur écrit.
- Le générateur Python de venus-protocol n'est pas repris.

Forme de l'API : une commande s'écrit par une fonction
(`vk_create_instance(&mut enc, drapeaux, …)`) dans une tranche bornée ; une
commande qui répond a sa fonction de lecture (`vk_create_instance_reply`).
Les noms des types et des constantes sont ceux de Vulkan ; les comptes
restent des champs explicites, et une tranche non vide dont la longueur
contredit son compte est refusée (`EncodeError::Count`) avant de partir, car
l'hôte tuerait le contexte. L'identifiant d'un objet est choisi par l'invité
et écrit dans le paramètre de sortie de la commande de création.

### Flux de référence

`crates/opale-vk/tests/reference.rs` compare l'encodage de 23 commandes,
octet par octet, à `tests/reference/vecteurs.txt`. Ce fichier a été écrit
une fois, sur l'hôte, par les encodeurs C que le générateur de référence
(`vn_protocol.py` de venus-protocol, à la révision épinglée) produit pour le
pilote, appliqués aux mêmes valeurs.

Le programme C qui l'a écrit **n'est pas dans ce dépôt** (Rust seul) : il
est gardé hors dépôt, dans le dossier de travail de l'assemblage
(`.superpowers/scratch/opale/reference/`). Les vecteurs ne sont donc pas
régénérés par la porte : c'est une limite connue, à lever si l'utilisateur
admet un outil C de l'hôte hors produit.

Ce que ces vecteurs prouvent : pour ces 23 commandes et ces valeurs, les
octets sont ceux du pilote de référence. Ce qu'ils ne prouvent pas : le
décodage des réponses (seulement éprouvé sur des réponses écrites à la main,
jusqu'au jalon du banc vtest), ni les 57 autres commandes (mêmes règles,
non comparées).

## Nuanceurs : un assembleur SPIR-V maison

Aucun compilateur de nuanceurs dans la chaîne. Un nuanceur est une suite de
nœuds en ligne droite (`opale_nuanceur::Node`) : chaque nœud calcule une
valeur à partir de nœuds déjà écrits, sans boucle ni branche, si bien que
son coût ne dépend pas des valeurs traitées. `Shader::check` juge la
description (références, types, règles de l'étage, disposition std430 du
bloc de constantes poussées) ; `spirv::emit` écrit le module SPIR-V 1.0 dans
une tranche bornée, avec des identifiants fixes, sans table ni allocation.

C'est la représentation qui se réutilisera pour une carte sans pilote
Vulkan, pas le SPIR-V.

| Nuanceur | Étage | Rôle |
|---|---|---|
| `sommet-triangle` | sommets | les trois sommets du premier triangle, d'après le rang du sommet, sans tampon |
| `fragment-aplat` | fragments | `Aplat` : la couleur du bloc de constantes poussées |
| `sommet-quad` | sommets | un quadrilatère en bande : rectangle et rectangle de texture pris du bloc |
| `fragment-couche` | fragments | `Couche` : la texture (prémultipliée) fois l'opacité |

Les modules commités (`crates/opale-nuanceur/spv/*.spv`) sont exactement ce
que l'émetteur écrit : un essai le vérifie, et
`OPALE_REGENERER=1 cargo test -p opale-nuanceur` les réécrit.

Preuves :

- **forme** : `naga` (dépendance d'essai de l'hôte seulement, décision
  provisoire Q2) lit et valide chaque module, y trouve le point d'entrée du
  bon étage, et refuse un module abîmé ; `spirv-val` de Khronos
  (`--target-env vulkan1.1`), joué à la main sur l'hôte le 2026-12-24, les
  accepte aussi (il n'est pas dans la porte : ce serait un outil C) ;
- **sens** : un petit interprète de la représentation, dans les essais,
  vérifie ce que chaque nuanceur calcule (les trois coins du triangle, les
  quatre coins et coordonnées du quadrilatère, texture fois opacité).
  L'interprète juge la description, pas le SPIR-V émis : que le module
  calcule la même chose n'est prouvé que par le rendu réel (jalon du banc).

Écart par rapport à la conception : texture et échantillonneur sont
**séparés** (textures dans l'ensemble 0, l'échantillonneur de la passe dans
l'ensemble 1) au lieu d'un échantillonneur combiné. Le lecteur SPIR-V de
`naga` ne lit pas les échantillonneurs combinés ; et la séparation sert la
règle de la conception (au plus proche au repos, bilinéaire pendant une
transition) : on change d'échantillonneur sans toucher aux textures.

## Scène, planificateur et carte de référence

`opale_scene::Scene` retient des couches posées de l'arrière vers l'avant
(un rectangle, un aplat ou une surface, une opacité) et ce qui a changé.
`Scene::frame` rend une passe par zone abîmée — la zone repart du fond, puis
reçoit les tirages des couches qui la touchent, rognés — et l'oublie. Au
repos l'image est vide et `opale_rendu::render` **n'appelle pas la carte** :
aucun rendu, aucun réveil.

`render` ne croit pas la scène sur parole : une passe hors de l'écran ou un
tirage hors de sa passe font refuser l'image entière avant le premier appel
à la carte ; une surface inconnue ou plus petite que sa couche ne donne que
ce qu'elle a, jamais des pixels pris hors d'elle.

Le trait `Carte` est tout ce qu'Opale demande à une carte : garder des
surfaces, ouvrir une passe sur une zone, y jouer des tirages d'une liste
fermée, montrer l'image. `FausseCarte` le réalise en entiers (couleurs
prémultipliées, « source par-dessus », arrondi au plus proche) et refuse
tout appel hors de son moment ou hors bornes.

Bornes : 64 couches, 16 zones abîmées (au-delà, fondues dans leur rectangle
englobant), 64 surfaces, 8 192 pixels de côté.

Preuve : sur 300 scènes au hasard de 60 pas chacune (couches posées,
déplacées, retirées, passées devant, opacité et contenu changés, surfaces
redessinées, surfaces absentes ou trop petites, pas sans changement), l'écran
de `FausseCarte`, rendu par les seules zones abîmées, est comparé après
chaque pas à une composition simple de toute la scène, écrite à part dans
l'essai (pour chaque pixel : le fond, puis chaque couche). Identique au
pixel. Quatre défauts glissés à la main (ancienne place d'une couche déplacée
non abîmée, arrondi du mélange faussé, décalage de la source d'une couche
rognée oublié, passage devant qui n'abîme rien) font chacun échouer
l'essai ; ce contrôle par défauts glissés a été fait une fois, à la main, il
n'est pas dans la porte.

Ce jalon ne porte que la composition sans effet : ni transition, ni
matériau, ni rognage à pans, ni mise à l'échelle, ni plusieurs écrans. Le
trait `Carte` n'a pas encore de réalisation Vulkan.

## Vérifier

```
./check.sh            # tout ce qui ne demande pas de carte
```

Sommes des fichiers tiers, format, dépendances (rien de tiers dans le
produit, pas de `build.rs`), en-têtes (`no_std`, `forbid(unsafe_code)`),
clippy `-D warnings`, construction pour `x86_64-unknown-none`, essais,
documentation. Sur une machine partagée, lancer dans un cgroup à mémoire
plafonnée.

Écart avec Grès : la porte commune de Grès (`outils/porte.py`) n'admet pas
encore de dépendance d'essai de l'hôte ; Opale a donc sa porte, courte, en
attendant que la porte commune sache l'exprimer.

## Licence

« MIT OR Apache-2.0 » (`LICENSE-MIT`, `LICENSE-APACHE`). Les registres XML de
`tiers/venus/` gardent leurs avis (Khronos, Google ; « Apache-2.0 OR MIT »).

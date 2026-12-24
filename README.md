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

**État : 0.4.1** — quatre jalons, relus (0.4.1 : les suites d'une relecture
indépendante de la 0.4.0, section « Relecture de la 0.4.0 »), dont la première preuve de bout en bout :
un triangle rendu par la carte de la machine à travers Venus, relu, et
identique au pixel à sa référence (voir « Le banc »). Avant lui : l'encodage
Venus engendré depuis les registres XML ; l'assembleur SPIR-V maison et
quatre nuanceurs ; la scène, le planificateur derrière le trait `Carte` et la
carte logicielle de référence. Rien ne tourne encore sur Silex : le banc est
un outil de l'hôte, et le planificateur n'est pas encore relié à une carte
réelle. Ce dépôt n'est pas publié.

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
| `crates/opale-venus` | transport de Venus : jeu de capacités jugé (`capset`), anneau de commandes en mémoire partagée face à un hôte hostile (`ring`), derrière le trait `Shared`. Aucune allocation, aucun `unsafe` | oui |
| `outils/opale-banc` | banc de l'hôte : protocole vtest, session Venus, premier triangle. `std` et `libc` ; le seul `unsafe` du dépôt, dans son module `sys` | non |
| `outils/opale-essai` | scènes au hasard et composition de référence, communes aux essais d'`opale-rendu` et au banc. Hôte, dépendance d'essai | non |
| `outils/opale-gen` | générateur d'`opale-vk` : lecteur XML minimal, registre, émission. Hôte, aucune dépendance | non |
| `tiers/venus/` | les trois registres XML, copiés de venus-protocol à une révision épinglée, avec leurs avis de licence (`PROVENANCE.md`, `SHA256SUMS`) | — |

## `opale-vk` : engendré, pas écrit à la main

```
cargo run -p opale-gen
```

lit `tiers/venus/vk.xml`, `VK_EXT_command_serialization.xml`,
`VK_MESA_venus_protocol.xml` et la liste blanche
`outils/opale-gen/liste-blanche.txt`, et écrit
`crates/opale-vk/src/genere.rs` : les commandes de la liste (63
aujourd'hui, sur 453 : celles qu'Opale emploie, chacune avec son flux de
référence), les structures qu'elles atteignent, leurs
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
l'hôte tuerait le contexte — y compris quand le compte est une expression
du registre (`codeSize / 4`, `(rasterizationSamples + 31) / 32`) ou le
membre d'une structure sœur (`pAllocateInfo->commandBufferCount`).
L'identifiant d'un objet est choisi par l'invité et écrit dans le paramètre
de sortie de la commande de création.

Les réponses viennent de l'hôte : elles sont hostiles. Un décodeur de
réponse ne lit que dans la copie qu'on lui donne, refuse une réponse courte
(`Short`), d'une autre commande (`Type`), un tableau plus grand que la place
de l'appelant ou un compte de plus de 1 024 (`Count`), et un identifiant
d'objet que l'hôte aurait changé (`Handle`) : l'hôte ne peut que redire
celui de l'invité, comme chez le pilote de référence.

### Flux de référence

`crates/opale-vk/tests/reference.rs` compare l'encodage de **chacune des 63
commandes** de la liste blanche (65 flux, deux commandes ayant une variante),
octet par octet, à `tests/reference/vecteurs.txt` : ce que produisent, pour
les mêmes valeurs, les encodeurs C que le générateur de référence
(`vn_protocol.py` de venus-protocol, à la révision épinglée) écrit pour le
pilote. `tests/reponses.rs` fait lire par chacun des 33 décodeurs de
réponse les octets de `tests/reference/reponses.txt` (35 réponses), écrits
par les encodeurs de réponse que le même générateur écrit **pour le
serveur** ; les structures sont jugées champ par champ.

Deux essais ferment la liste : une commande de la liste blanche sans flux,
un flux qu'aucun essai ne compare, un décodeur sans réponse de référence
font échouer la porte. Une commande n'entre donc dans la liste qu'avec sa
preuve.

Le harnais C est dans le dépôt, à côté des vecteurs
(`tests/reference/harnais/`), avec `tests/reference/regenerer.sh
<venus-protocol>` qui rejoue tout — génération des en-têtes de référence,
compilation, comparaison aux fichiers du dépôt. Il lui faut `python3` avec
`mako` et un compilateur C : il n'est **pas** joué par la porte ni par
l'intégration continue, et Cargo ne le compile jamais. Il a été rejoué le
2026-12-24 : les 23 flux de la 0.1.0 en sont sortis inchangés.

En hostile, chaque décodeur reçoit sa réponse de référence coupée à chaque
longueur (toujours `Short`), une réponse d'une autre commande, puis 3 000
réponses abîmées ou tirées au hasard (campagne déterministe) : jamais de
panique, et jamais un identifiant d'objet changé.

Ce que ces flux prouvent : pour ces commandes et ces valeurs, les octets
sont ceux du pilote de référence, et les réponses du serveur de référence
sont lues juste. Ce qu'ils ne prouvent pas : d'autres valeurs (chaînes
`pNext` autres que les deux de la liste, tableaux vides là où ils sont
pleins ici), ni qu'un serveur réel les accepte — c'est l'affaire du banc.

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
- **numéros et ordre des opérandes** : chaque sorte de nœud est émise dans
  un nuanceur minimal, relue par `naga`, et l'opération voulue y est
  retrouvée avec ses opérandes dans l'ordre (`tests/noeuds.rs`). Six défauts
  glissés à la main (numéro d'instruction faux, opérandes échangés) font
  chacun échouer l'essai ; contrôle fait une fois, hors de la porte ;
- **accord des étages** : `link` juge qu'un fragment ne lit que des
  emplacements que le sommet écrit, du même type, et que les deux étages
  lisent le même bloc de constantes ; les trois pipelines du produit
  (`PIPELINES`) sont jugés ;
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
reçoit les tirages des couches qui la touchent, rognés. Les zones restent
abîmées jusqu'à `Scene::done`, appelé après un rendu réussi : une image que
la carte n'a pas pu rendre est redonnée telle quelle. Au repos l'image est
vide et `opale_rendu::render` **n'appelle pas la carte** : aucun rendu,
aucun réveil.

**Couches du système.** Une couche du système est toujours devant toutes
les couches d'applications (`push` et `raise` rangent chaque couche devant
celles de sa sorte seulement) et rien ne se voit à travers elle : ses pixels
sont tirés sans mélange, et là où sa surface ne couvre pas son rectangle
(surface plus petite, ou que la carte n'a pas encore) un noir opaque est
tiré. Une application ne peut ni recouvrir une fenêtre du système, ni se
montrer à travers.

`render` ne croit pas la scène sur parole : une passe hors de l'écran ou un
tirage hors de sa passe font refuser l'image entière avant le premier appel
à la carte ; une surface inconnue ou plus petite que sa couche ne donne que
ce qu'elle a, jamais des pixels pris hors d'elle. Si la carte échoue en
cours d'image, `render` l'en prévient (`Carte::abandon` : la passe ouverte
est fermée, la carte peut recommencer une image) ; la scène n'ayant rien
oublié, l'image suivante recompose les mêmes zones depuis le fond.

Le trait `Carte` est tout ce qu'Opale demande à une carte : garder des
surfaces (entières, ou une zone à la fois : `update`), ouvrir une passe sur
une zone, y jouer des tirages d'une liste fermée, montrer l'image,
abandonner. `FausseCarte` le réalise en entiers (couleurs prémultipliées,
« source par-dessus », arrondi au plus proche) et refuse tout appel hors de
son moment ou hors bornes.

**Arrondis.** `FausseCarte` arrondit deux fois une couche translucide :
texel fois opacité, puis mélange. Une carte réelle n'arrondit qu'à
l'écriture ; pour qu'elle donne les mêmes pixels, le nuanceur
`fragment-couche` arrondit lui-même son produit sur huit bits
(`floor(x × 255 + 0,5) / 255`, nœud `Floor`) avant le mélange. Un produit
de deux octets divisé par 255 ne tombe jamais sur un demi : l'arrondi du
mélange est alors le même des deux côtés. Que la carte réelle rende bien
les mêmes pixels est l'affaire du banc (jalon 0.5.0) : ce n'est **pas
prouvé** à la 0.4.1.

Bornes : 64 couches, 16 zones abîmées (au-delà, fondues dans leur rectangle
englobant), 64 surfaces, 16 384 pixels de côté, et un **budget de mémoire de
carte** (256 Mio par défaut, écran et surfaces compris) : ce qui ne tient
pas est refusé (`CarteError::Budget`) avant toute allocation.

Preuve : sur 300 scènes au hasard de 60 pas chacune (`outils/opale-essai` :
couches posées, déplacées, retirées, passées devant, opacité et contenu
changés, surfaces redessinées en entier ou par zone, surfaces absentes, trop
petites ou non prémultipliées, couches du système, écrans jusqu'à 160
pixels, pas sans changement), l'écran de `FausseCarte`, rendu par les seules
zones abîmées, est comparé après chaque pas à une composition simple de
toute la scène, écrite à part (pour chaque pixel : le fond, puis chaque
couche). Identique au pixel. Ce que cela prouve : *le rendu par zones
abîmées égale la composition complète*, avec la même arithmétique ; cela ne
dit rien du rastériseur de Jaspe ni d'une carte réelle.

Autres essais : rien ne se voit à travers une couche du système (surface
transparente, trop petite, absente) ; une carte qui échoue à n'importe
lequel de ses appels ne fait rien perdre (l'écran final est celui du
témoin) ; le budget ; la mise à jour par zone.

Quatre défauts glissés à la main à la 0.3.0 (ancienne place d'une couche
déplacée non abîmée, arrondi du mélange faussé, décalage de la source d'une
couche rognée oublié, passage devant qui n'abîme rien) faisaient chacun
échouer l'essai ; ce contrôle n'est pas dans la porte.

Ce jalon ne porte que la composition sans effet : ni transition, ni
matériau, ni rognage à pans, ni mise à l'échelle, ni plusieurs écrans. Le
trait `Carte` n'a pas encore de réalisation Vulkan.

## Le transport : `opale-venus`

`capset::Capset::parse` lit les 160 octets que l'hôte annonce et refuse,
avant toute commande, ce qu'Opale ne sait pas servir : format de fil autre
que 1, registre Vulkan plus ancien que 1.1, `VK_EXT_command_serialization`
absente, `VK_MESA_venus_protocol` plus ancienne que la version 3 (la plus
ancienne éprouvée), une seule ligne de temps, pas de mémoire partagée, mode
« mémoire de l'invité ». Opale n'exige aucune extension ; le masque se lit
par `has_extension`.

`ring::Ring` est l'anneau de commandes (disposition de Mesa : `head` à 0,
`tail` à 64, `status` à 128, tampon à 192 ; une disposition écrite à la
main est refusée). Opale écrit ses commandes et avance `tail` ; l'hôte
avance `head`. `head` et `status` sont hostiles : `head` ne recule jamais
et ne dépasse jamais `tail`, sinon l'anneau est perdu (`Hostile`) ;
`STATUS_FATAL` le perd aussi (`Fatal`), même si l'hôte retire le bit ; une
écriture en mémoire partagée qui échoue de même (`Memory`). Un anneau perdu
le reste, et rien n'y est plus écrit. L'anneau ne boucle jamais de
lui-même : attendre de la place ou une exécution est l'affaire de
l'appelant, qui borne son attente. La mémoire est derrière le trait `Shared`
(mots atomiques, copies bornées) : la crate n'a pas d'`unsafe`.

Preuve par propriétés (`tests/anneau.rs`) : 400 campagnes déterministes
(graine dans le message d'échec) tirent des suites de commandes, de lectures
honnêtes de l'hôte (n'importe où entre `head` et `tail`), de changements
d'état, et finissent par un mensonge ou un renoncement. À chaque pas :
`pending ≤ taille du tampon`, « plein » exactement quand la place manque,
les octets à leur place tour du tampon compris, aucune écriture hors du
tampon sinon le mot `tail` écrit en dernier, une commande dite exécutée
quand `head` l'a passée et pas avant ; à la fin : le mensonge est toujours
vu, et plus rien n'est écrit.

Limites : une commande ne dépasse pas la moitié du tampon (pas de
téléversement par `vkExecuteCommandStreamsMESA`) ; la surveillance de
l'anneau (`VkRingMonitorInfoMESA`) n'est pas demandée. La zone de réponse,
les délais et les identifiants d'objets sont encore tenus par le banc
(`outils/opale-banc/src/venus.rs`, `std`) et non par cette crate : c'est un
écart à la conception, levé au jalon suivant.

## Le banc : premier triangle sur la carte de la machine

```
./check.sh --carte                         # la porte, puis le banc
cargo run -p opale-banc -- triangle        # le banc seul
```

`opale-banc` lance un `virgl_test_server --venus` à lui (prise et journal
dans `target/opale-banc/`, arrêté à la fin ; pas de `sudo`), lui parle le
protocole vtest, et joue ce que jouera `opaled` : jeu de capacités, contexte
Venus, anneau et zone de réponse en mémoire partagée, puis instance, carte,
périphérique, image de 256 × 256 en `B8G8R8A8_UNORM`, passe de rendu,
nuanceurs `sommet-triangle` et `fragment-aplat` d'`opale-nuanceur`, pipeline
au mélange prémultiplié, tirage, copie vers un tampon dont la mémoire est
projetée chez le client, attente bornée de la barrière, relecture.

**Ce qui est prouvé** (le 2026-12-24, sur l'hôte de développement : Mesa
26.3.2, carte Intel intégrée « Intel(R) Graphics (ARL) », virglrenderer
1.3.0, vtest version 4, protocole Venus 3) :

- les quelque 70 commandes Venus (le compte varie avec le nombre de
  lectures de la barrière) encodées par `opale-vk` et portées par l'anneau
  d'`opale-venus` sont acceptées et exécutées par le décodeur Venus réel de
  l'hôte (`virgl_render_server`), et ses réponses sont lues par les
  décodeurs engendrés ;
- les deux modules SPIR-V émis par `opale-nuanceur` sont acceptés par un
  pilote Vulkan réel et calculent ce que leur description dit (trois
  sommets choisis par leur rang, couleur lue à l'octet 32 du bloc de
  constantes poussées) ;
- l'image relue est **identique au pixel** (65 536 pixels) à une référence
  calculée : fond `ff336699`, 8 192 pixels de triangle `ffff8000`. Aucun
  centre de pixel n'est sur une arête et les couleurs sont exactes sur
  8 bits (deux essais le vérifient) : la comparaison exacte est légitime ;
- le banc voit ce qu'il doit voir quand cela va mal, vérifié une fois à la
  main : sans `vkCmdDraw`, 8 192 pixels diffèrent ; sans la copie, le motif
  `5a5a5a5a` posé avant le rendu est relu ; avec un pipeline inconnu, l'hôte
  met l'anneau en état `FATAL`, le banc le dit et cite le journal du serveur
  (« failed to look up object »).

**Ce qui n'est pas prouvé** :

- rien sur Silex : vtest tient la place de virtio-gpu, de Quartz et du
  noyau ; le transport réel (`quartz-gpud`, fenêtre de l'hôte) n'existe pas ;
- `sommet-quad` et `fragment-couche` n'ont pas été joués sur la carte
  (validés seulement par `naga` et `spirv-val`) : ni texture, ni
  échantillonneur, ni jeu de descripteurs, ni téléversement ;
- le trait `Carte` n'a pas de réalisation Vulkan : le planificateur et la
  scène ne sont pas reliés au banc ;
- la présentation (balayage), la cadence, la durée d'une image ;
- l'anneau plein, le tour des positions et l'hôte menteur ne sont vus que
  par les essais unitaires, pas contre le serveur réel ;
- une seule machine, une seule carte, un seul pilote ;
- **le bout en bout n'est pas dans l'intégration continue** : `--carte`
  demande `virgl_test_server` et une carte avec son pilote Vulkan. La
  CI joue tout ce qui s'en passe (flux et réponses de référence, anneau
  par propriétés, réponses hostiles, scène, nuanceurs relus par `naga`) ;
  les 63 commandes, l'anneau face à un vrai hôte et les nuanceurs sur une
  vraie carte ne sont protégés d'une régression que par `./check.sh
  --carte`, lancé à la main sur la machine de travail avant chaque version.
  Un hôte à rendu logiciel dans la CI n'a pas été retenu : la machine de
  travail n'a pas de pilote Vulkan logiciel pour éprouver une telle
  configuration, et une CI non éprouvée ne prouverait rien ;
- les objets Vulkan ne sont pas détruits un à un : le contexte est fermé
  d'un coup, et le serveur le remarque dans son journal.

Tout ce qui vient du serveur est jugé : numéro et longueur de chaque
réponse vtest, capset d'au plus 1 Kio, un descripteur et un seul par
mémoire (les autres sont fermés), taille du fichier vérifiée avant sa
projection, réponses Venus copiées hors de la mémoire partagée avant d'être
décodées, comptes annoncés bornés (8 cartes, 16 familles de files, 64 Mio
par allocation), attentes bornées (10 s par lecture, 60 s par commande,
30 s pour la barrière). Limite dite : un serveur qui rétrécirait un fichier
déjà projeté tuerait l'outil (SIGBUS) ; sur Silex la mémoire partagée vient
du noyau.

## Relecture de la 0.4.0

Une relecture indépendante de la 0.4.0 a rendu huit constats moyens et
treize mineurs ; la 0.4.1 les traite. Où chacun est traité :

| Constat | Suite |
|---|---|
| M1, carte de référence et carte réelle divergentes sur une couche translucide | le nuanceur arrondit son produit (`Floor`) ; preuve sur la carte : jalon 0.5.0, dit non prouvé d'ici là |
| M2, couche du système | toujours devant, tirée sans mélange, noir opaque là où elle n'a rien ; `raise` ne la dépasse pas |
| M3, image qui échoue | `Scene::frame` n'oublie rien, `Scene::done` après succès, `Carte::abandon` |
| M4, commandes sans preuve | liste blanche réduite aux 63 commandes employées, un flux par commande, une réponse de référence par décodeur, essais qui ferment la liste |
| M5, session dans le banc | **non traité ici** : c'est le sujet du jalon 0.5.0 (le transport d'`opale-vulkan`), dit en limite |
| M6, propriétés et fuzzing | campagne par propriétés de l'anneau, campagne hostile des réponses |
| M7, nœuds jamais émis | chaque sorte de nœud émise et relue, opérandes compris |
| M8, bout en bout hors CI | dit ci-dessus |
| m1 à m3, anneau | `FATAL` et panne mémoire définitifs, disposition rejugée |
| m4 à m6, générateur | identifiant redit par l'hôte comparé, comptes bornés, longueurs par expression contrôlées |
| m7, capset | registre, protocole, lignes de temps jugés |
| m8, mémoire de carte | budget d'octets, côté maximal de la conception |
| m9, téléversement entier | `Carte::update` par zone |
| m10, noms d'essais | la référence du triangle lit les sommets du nuanceur (`TRIANGLE`) ; `link` |
| m11, essai d'identité | écrans plus grands, surfaces non prémultipliées, zones partielles, couches du système |
| m12, vecteurs non régénérables | harnais et script dans le dépôt |
| m13, `Mapping::read` | lectures et écritures volatiles |

## Vérifier

```
./check.sh            # tout ce qui ne demande pas de carte
./check.sh --carte    # en plus : le banc, sur la carte de l'hôte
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

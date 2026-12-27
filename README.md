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

**État : 0.14.0** — Opale reçoit d'un bureau sa scène et ses surfaces, les
compose sous QEMU, et la carte porte l'image à l'écran sans le processeur ; le
bureau peut peindre lui-même dans une mémoire que la carte lit, sans copie à
envoyer (tableau dans `CHANGELOG.md`).

## Ce qu'elle fait

- **Une scène de couches** : fenêtres, panneaux, pointeur ; seules les zones
  qui ont changé sont recomposées, et rien n'est tiré sous un aplat opaque.
- **Des effets** : transparence, ombre portée, verre dépoli.
- **Une image exacte** : la carte et une composition de référence, calculée
  en entiers, donnent les mêmes pixels, sans tolérance.
- **Le système d'abord** : ses couches passent devant, une part de la mémoire
  lui est réservée, et une application ne peut ni l'imiter dans la bande de
  confiance ni l'en priver.
- **Un service de Silex**, `opaled` : il rend dans la mémoire de la carte, le
  pilote de Quartz en prend une copie et l'affiche. `opaled` n'a jamais
  l'écran ; s'il meurt, le bureau garde le chemin 2D.
- **Une scène confiée** : le bureau garde ses tampons, copie ce qui a changé
  dans une mémoire prêtée en lecture seule, et décrit ses couches ; une scène
  mal faite est refusée entière.
- **Tout oublier** : au verrouillage, une demande recouvre et rend tout ce que
  le bureau a confié, sans fermer la séance ; elle ne se dit faite que si
  chaque chose l'est.
- **Vulkan sans bibliothèque** : l'encodage Venus et les nuanceurs SPIR-V
  sont produits par Opale, sans dépendance tierce.

## Ses limites

- **Rien n'a été essayé sur une carte réelle** depuis Silex : tout passe par
  QEMU et la carte de l'hôte. Il n'y a pas de pilote de carte réelle.
- **L'image livrée de Silex ne donne à aucun moteur de rendu l'accès à la
  carte.** Opale ne tourne que dans les scénarios d'essai de Quartz.
- **« Tout oublier » s'arrête à ce qu'Opale peut écrire** : elle ne peut rien
  prouver de ce que l'hôte garde de son côté.
- **Un moteur qui triche peut écrire pendant la copie** : le pilote refuse de
  montrer une image reprise, il ne peut pas empêcher de l'écrire. Un tel
  moteur ne mêle que ses propres images.
- **La fenêtre de mémoire du pilote s'use** : une plage confiée ne ressert
  qu'à la relance du pilote, faute de pouvoir la retirer (le noyau ne le
  permet pas encore). Épuisée, chaque séance est refusée et l'écran garde le
  chemin 2D.
- **Pas de cadence tenue** ni de synchronisation avec l'affichage, une seule
  taille d'écran essayée. Le bureau de Silex ne s'en sert pas encore : seul un
  bureau d'essai lui a confié une scène.
- **Oublier, c'est recouvrir** : les pages rendues à l'hôte ne sont effacées
  que par ce qu'Opale y écrit.

La suite de ce document est le détail, partie par partie ; les relectures
indépendantes sont dans `docs/relectures.md`, l'histoire dans `CHANGELOG.md`.

## Choix de conception

| Question | Choix |
|---|---|
| `opaled`, processus à part ou bibliothèque dans le bureau ? | processus à part |
| `naga` pour valider les modules SPIR-V ? | en dépendance d'essai de l'hôte seulement, jamais liée à un binaire de Silex |
| `libc` pour recevoir des descripteurs de fichier sur une prise Unix ? | dans l'outil de l'hôte seulement |
| fichiers des pilotes libres marqués MIT | lus, jamais copiés |
| cadence visée sous QEMU | 50 images par seconde |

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
| `crates/opale-vulkan` | la carte Vulkan : le trait `Carte` réalisé par des commandes Venus au-dessus d'un `Transport` ; écran, textures, sept pipelines, budget de mémoire, remise en ordre après un refus de l'hôte, carte perdue après une commande sans réponse | oui (`alloc`) |
| `crates/opale-venus` | transport de Venus : jeu de capacités jugé (`capset`), anneau de commandes en mémoire partagée face à un hôte hostile (`ring`), derrière le trait `Shared`. Aucune allocation, aucun `unsafe` | oui |
| `crates/opale-silex` | ce qu'Opale fait sur Silex, hors de ce qui touche le noyau : le porteur des commandes Venus au-dessus du pilote graphique (`porteur`), la première image (`premiere`), le protocole d'`opaled` (`image`), la scène confiée (`confiee`), le coffre d'une séance et son oubli (`coffre`) et le client d'essai qui la dicte (`dictee`). `alloc` | oui |
| `silex/` | ce qui tourne sur Silex, dans un espace de travail à part (il dépend de Quartz et de Basalte) : `opaled`, le service de rendu, `opale-presente`, le détenteur de l'écran du banc, et `opale-memoire`, les accès à une mémoire partagée, la peinture dans une mémoire prêtée et le tas qui s'efface, essayés sur l'hôte et sous Miri. `unsafe` seulement dans `opale-memoire`, `opaled/src/partage.rs`, `presente/src/partage.rs` (la projection de la mémoire prêtée) et aux points d'entrée | cible nue |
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
`crates/opale-vk/src/genere.rs` : les commandes de la liste (64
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

`crates/opale-vk/tests/reference.rs` compare l'encodage de **chacune des 64
commandes** de la liste blanche (66 flux, deux commandes ayant une variante),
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
| `fragment-flou-lignes` | fragments | première passe d'un tour du flou : neuf échantillons le long de la ligne, écartés du pas donné, bornés au rectangle, somme pondérée arrondie sur 8 bits |
| `fragment-flou-colonnes` | fragments | seconde passe du flou : la même chose le long de la colonne |
| `fragment-ombre` | fragments | `Ombre` : du noir dont l'alpha vient de la distance aux bords du rectangle porteur, sans texture |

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
  lisent le même bloc de constantes ; les cinq pipelines du produit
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
la carte n'a pas pu rendre est redonnée telle quelle. `done` ne vide que si
rien n'a été abîmé depuis la dernière image demandée : un dégât marqué
pendant qu'une image est à la carte n'est pas perdu (l'image suivante
refait aussi les anciennes zones). Au repos l'image est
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
mélange est alors le même des deux côtés. Le banc l'a vérifié sur la carte
de la machine (voir « Le banc ») : identique au pixel, tolérance 0.

Bornes : 64 couches, 16 zones abîmées (au-delà, fondues dans leur rectangle
englobant), 64 surfaces, 8 verres floutés par image, 16 384 pixels de côté,
et un **budget de mémoire de carte** (256 Mio par défaut, écran et surfaces
compris) : ce qui ne tient pas est refusé (`CarteError::Budget`) avant
toute allocation. Un remplacement qui échoue garde l'ancienne surface, sur
les deux cartes, **où qu'il échoue** : budget, mémoire refusée par l'hôte,
copie des pixels. Sur la carte Vulkan l'ancienne image n'est retirée qu'une
fois la nouvelle en place avec ses pixels ; le temps du remplacement l'hôte
tient donc les deux (au plus une surface au-delà du budget, brièvement).

**La part du système.** Des applications qui saturent leurs bornes ne
privent pas le système des siennes : sur 64 couches, 8 ne peuvent être
occupées que par des couches du système (`SYSTEM_LAYERS`) ; sur 64 surfaces
de carte, 8 que par des surfaces du système (`SYSTEM_SURFACES`) ; et
une part du budget d'octets est gardée aux surfaces du système, que les
applications n'entament pas (la part non dépensée reste gardée, et se
reconstitue quand le système rend une surface). Cette part existe **sans
qu'on la demande** : un huitième de ce que l'ouverture de la carte laisse
du budget (`opale_rendu::default_reserve`, sur les deux cartes) ;
`set_system_reserve(octets)` la change, **avant la première surface** —
agrandie après coup, elle ne reprend rien aux applications. Règle commune
aux deux cartes (`opale_rendu::seat`, `opale_rendu::room`), essayée carte
saturée : l'invite du système se téléverse et se tire encore.

### Ce qu'une application ne peut pas faire au système

- **Dessiner dans une couche du système.** Les identifiants de surface ont
  deux moitiés : `SurfaceId::system(rang)` (à partir de `0x8000_0000`) pour
  le système, le reste pour les applications. Une couche du système ne
  montre qu'un aplat ou une surface du système ; une couche d'application
  jamais une surface du système (`SceneError::ForeignSurface`, à la pose
  comme au changement de contenu).
- **Nommer la surface ou la couche d'une autre, ni celles du système.**
  `opale_scene::registre::Registre` traduit (client, numéro du client) en
  `SurfaceId` et en `LayerId` : les identifiants ne sont jamais dans la
  moitié du système, jamais réemployés ; un numéro qu'un client n'a pas
  ouvert ne désigne rien, quelle que soit la valeur envoyée — il ne peut ni
  retirer ou déplacer l'invite du système ou la fenêtre d'un autre, ni
  occuper d'avance un identifiant. Quotas par client et bornes d'ensemble,
  pour les surfaces et pour les couches ; un client qui part rend tout
  (`Depart`). Les deux moitiés s'épuisent (`Exhausted`) plutôt que de
  rendre deux fois un identifiant.
  **Un identifiant d'application ne sort que d'un registre.** `SurfaceId`
  et `LayerId` n'ont aucun constructeur public pour la moitié des
  applications (seulement `::system(rang)`) ; une `Scene` ou une `Carte` ne
  peut donc pas recevoir un identifiant d'application qui ne sorte pas d'un
  registre, et le futur service `opaled` n'a aucun moyen d'y passer tel
  quel le nombre d'un message. Ce que cela ne garantit **pas** : qu'il n'y
  ait qu'un registre. `Registre::new` est public et `ClientId` se construit
  librement : un second registre refabrique les mêmes identifiants (les
  aides des essais s'en servent), et rien ne lie un identifiant au registre
  qui l'a délivré. De même `LayerId::system(rang)` et
  `SurfaceId::system(rang)`, publics, peuvent heurter un rang rendu par
  `system_layer` ou `system`. Aucune application n'atteint ce code : c'est
  celui du service, qui doit tenir **un seul registre** (il n'est pas
  clonable) et prendre les rangs du système d'une seule façon. Les essais, la campagne au hasard
  et le banc passent par un registre, faute d'autre chemin. Une couche
  porte son client (`LayerId::owner`), et la scène refuse une couche dont
  la marque « du système » contredit l'identifiant
  (`SceneError::ForeignLayer`). Limite, dite : le registre dit *à qui* est
  un objet ; c'est le service qui donne le `ClientId` d'après le point
  d'appel, et qui n'applique à une couche que les demandes de son client —
  la scène, elle, exécute ce que le service lui demande.
- **Imiter l'invite de phrase secrète sans que cela se voie.** Une
  application peut dessiner ce qu'elle veut *chez elle* — aucune règle de
  composition ne l'empêche, et Opale ne juge pas des pixels. Le système
  tient donc un **indicateur de confiance** : `Scene::set_trust_band(lignes)`
  réserve le haut de l'écran, où **rien d'une application n'est jamais
  tiré** — ni couche, même plein écran, ni verre dépoli (qui ne lit ni
  n'écrit la bande). Seuls le fond et les couches du système s'y voient ; le
  bureau y allume sa marque quand, et seulement quand, une invite du
  système a le clavier. L'imitation peut copier l'invite, pas allumer la
  marque. La composition de référence du banc recalcule la bande à part, et
  la campagne au hasard la fait varier.

Limites, dites : la bande ne protège que qui la regarde (c'est une affaire
d'ergonomie, demandée à Jaspe : OJ-8) ; une séquence de touches réservée au
système serait plus forte et reste à décider ; la marque elle-même et le
routage du clavier sont au bureau, pas à Opale.

**Verres : à chacun sa part.** Au plus 8 verres floutés par image
(`MAX_BLURS`) et **2 par client** (`MAX_BLURS_PER_CLIENT`), de l'arrière
vers l'avant ; les autres sont tirés sans flou. Une application qui pose
tous les verres qu'elle peut ne prive plus les autres. Un verre qu'une
couche devant lui recouvre en entier d'un aplat opaque ne compte pas
(limite : caché par plusieurs couches réunies, il compte encore — leur
union n'est pas calculée). Autre limite : la part est par `ClientId`, et
l'identité vient du service. Quatre identités prennent les huit flous : si
le service donne un `ClientId` par connexion et non par application, une
application qui ouvre quatre connexions prive encore les autres. C'est au
service de borner les identités par application (OJ-9). Une couche posée,
retirée, déplacée, passée devant ou changée refait les verres qui gagnent
ou perdent ainsi leur flou, même hors de sa zone. La composition de référence recompte ces règles
à part, sans rien demander à la scène ; la valeur 2 est une proposition
(OJ-9).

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

### Transparence et verre dépoli

**Transparence par couche.** Chaque couche a une opacité de 0 à 255 qui
multiplie ses pixels prémultipliés avant le mélange « source par-dessus ».
La référence et le nuanceur `fragment-couche` arrondissent ce produit de la
même façon (au plus proche, une fois) ; c'est jugé à tolérance 0 depuis la
0.5.0, et la campagne compte désormais les tirages translucides qu'elle
joue.

**Verre dépoli** (`Material::Blur`). Une couche d'application peut porter
ce matériau : avant son contenu, ce que l'écran porte **dans son rectangle
visible** est remplacé par son flou. C'est le tirage `Flou` du trait
`Carte`, défini au pixel :

- noyau gaussien de neuf points, poids `1 8 28 56 69 56 28 8 1` sur 255
  (`opale_rendu::FLOU`) ; leur somme est 255, donc une couleur unie reste
  exactement elle-même ;
- **trois tours** (0.12.0 ; un seul avant), les neuf points écartés de 1, 2
  puis 4 pixels (`opale_rendu::PAS_DU_FLOU`) : les variances s'ajoutent
  (2 + 8 + 32), l'écart type est de 6,5 pixels ;
- deux passes par tour : le long des lignes, puis le long des colonnes du
  résultat ;
- chaque passe arrondit au plus proche sur 8 bits : `(somme + 127) / 255` ;
- rien n'est lu hors du rectangle : ses bords sont prolongés. Un verre ne
  laisse donc rien voir de ce qui l'entoure, et son image ne dépend que de
  ce qu'il recouvre.

Une couche d'opacité 0 ne floute rien ; une couche du système refuse le
matériau. Le rayon est fixe (28 pixels au plus de part et d'autre) : pas de
flou réglable, pas de flou à échelle réduite.

**Zones abîmées et verre.** Un flou lit autour de chaque pixel : une zone
abîmée qui touche un verre est élargie à tout le rectangle visible du
verre, et les zones qui partagent un verre sont fondues, jusqu'à point
fixe (`Scene::frame`). Chaque verre touché est ainsi entièrement dans une
seule passe, qui repart du fond : un flou ne relit jamais des pixels déjà
floutés. Sans cet élargissement, la campagne au hasard échoue (contrôle
fait à la main, par mutation).

**Tolérance : 0, et pourquoi.** La somme d'une passe est un entier (poids
entiers fois octets) ; divisée par 255, elle est à au moins 1/510 de tout
demi-entier. Le nuanceur calcule cette somme en flottants avec une erreur
mesurée sous 1/5100 (essai de l'interprète), puis arrondit lui-même
(`floor(x + 0,5)`) : l'arrondi ne dépend ni de la carte ni de sa
conversion en 8 bits. Les deux passes du flou écrivent sans mélange, et
l'image intermédiaire est en 8 bits comme l'écran : la seconde passe lit
exactement ce que la référence lit.

**Ombre portée** (`Layer::shadow`, 0.11.0). Une couche peut porter une
ombre : noire, de la forme de son rectangle, descendue de `drop` pixels,
tirée juste derrière elle et **seulement hors de son rectangle** (quatre
morceaux au plus) — une fenêtre translucide ne s'assombrit donc pas de sa
propre ombre. C'est le tirage `Ombre`, défini au pixel
(`opale_rendu::degrade`) :

- le dégradé est large de 16, 32 ou 64 pixels (`Reach`), à cheval sur le
  bord : `t` va de 0, une demi-portée dehors, à 1, une demi-portée dedans ;
- le long de chaque axe, `f = t² (3 − 2t)`, sur 256, arrondi au plus proche ;
- l'alpha est `force × f(x) × f(y)`, arrondi au plus proche ; la force est
  multipliée par l'opacité de la couche.

La portée est une puissance de deux et la distance un nombre entier de
pixels : chaque valeur avant un arrondi est une fraction qui tient dans un
flottant de 32 bits. Le nuanceur calcule donc **exactement** les entiers de
la référence, sans texture ni passe de plus. Tout déplacement, changement
d'ordre ou d'opacité abîme la couche **et** son ombre.

Ce qu'une ombre ne fait jamais : assombrir une couche du système (elles
sont tirées après toutes les applications) ni la bande de confiance. Elle
assombrit en revanche les autres applications derrière elle. Limites : coins
carrés (la forme d'une fenêtre aux coins coupés n'est pas connue de la
scène), noir seulement.

### Cadence : ne recomposer que ce qui est abîmé

- Au repos, l'image est vide et la carte n'est pas appelée.
- Une passe par zone abîmée. Deux zones dont le rectangle englobant ne
  coûte **pas plus de pixels** qu'elles deux sont fondues, jusqu'à point
  fixe : des zones éloignées restent deux petites passes (jamais leur
  englobant), une zone contenue dans une autre disparaît. Deux zones qui se
  recouvrent **en partie** (en croix, par exemple) restent deux passes si
  leur englobant coûterait plus : leur intersection est alors recomposée
  deux fois, à l'identique — c'est le prix choisi, et c'est pourquoi une
  passe qui garde l'image déclare sa dépendance envers la précédente (voir
  « La carte Vulkan »).
  Au-delà de 16 zones retenues, elles sont fondues dans leur englobant.
- Dans une passe, rien n'est tiré de ce que recouvre entièrement un aplat
  opaque (alpha 255, opacité 255) placé plus haut, ni le flou de cet aplat
  s'il est un verre. Une surface n'est jamais tenue pour opaque : la scène
  ne connaît pas ses pixels (un indicateur d'opacité déclaré par le client
  serait à juger avant d'être cru ; il n'existe pas).

Essais (`crates/opale-scene/tests/cadence.rs`) : coût exact d'un petit
changement, deux changements éloignés, recouvrants, en croix, en chaîne ;
400 jeux de zones au hasard (tout ce qui est abîmé est couvert, aucune
paire de passes ne se fondrait sans surcoût, jamais plus cher que les
demandes prises une à une) ; l'occultation. L'identité au pixel des 300
scènes au hasard tient avec ces deux économies.

Ce que la scène ne porte pas : ni transition, ni rognage à pans, ni mise à
l'échelle, ni plusieurs écrans.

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

`session::Session` tient le reste d'une session Venus, toujours sans `std` :
elle déclare l'anneau à l'hôte, annonce la zone de réponse avant chaque
commande à réponse et y écrit d'abord un type de commande impossible (une
réponse d'avant ne passe jamais pour la nouvelle), copie la réponse hors de
la mémoire partagée, choisit les identifiants d'objets (jamais nuls, jamais
deux fois), réveille l'hôte endormi (au plus une fois par délai
d'endormissement ; aussi quand l'anneau est plein, sans quoi il ne lirait
jamais) et borne chaque attente deux fois : par l'horloge du porteur et par
les pauses demandées, pour qu'une horloge figée ou qui recule ne rende
aucune attente infinie ni ne l'écourte. Le porteur (`session::Carrier`) ne
fournit que les deux mémoires, l'horloge, une pause et le passage d'une
commande hors de l'anneau : sur l'hôte c'est le banc (vtest), sur Silex ce
sera le pilote de transport. 21 essais face à un porteur d'essai dont l'hôte
lit, tarde, dort, se tait, renonce ou ment, sans attendre pour de vrai.

Limites : une commande ne dépasse pas la moitié du tampon (pas de
téléversement par `vkExecuteCommandStreamsMESA`) ; la surveillance de
l'anneau (`VkRingMonitorInfoMESA`) n'est pas demandée ; après un délai
dépassé, la session ne sait pas si l'hôte exécutera plus tard la commande
restée dans l'anneau.

## La carte Vulkan : `opale-vulkan`

`CarteVulkan` réalise le trait `Carte` par des commandes Venus, au-dessus
d'un `Transport` (octets de commande, octets de réponse, projection d'une
mémoire de la carte, identifiants). `no_std` avec `alloc`, sans `unsafe`.

- **Écran** : une image `B8G8R8A8_UNORM` (c'est `0xAARRGGBB` en mémoire),
  gardée d'une image à l'autre. Une passe du planificateur est une passe de
  rendu sur sa zone ; son fond est un quadrilatère sans mélange, opaque quoi
  que dise la scène.
- **Tirages** : un quadrilatère de quatre sommets (`sommet-quad`), rectangle
  et rectangle de texture dans le bloc de constantes poussées. Six
  pipelines : fond (sans mélange), `Aplat` et `Couche` (« source
  par-dessus », prémultiplié), `Couche` d'une **couche du système** (sans
  mélange, masque d'écriture rouge-vert-bleu, l'alpha de l'écran reste
  opaque), et les deux passes du flou.
- **Surfaces** : une image par surface, téléversée par un tampon de
  transfert projeté ; `update` ne copie que la zone donnée et garde le reste
  de l'image ; l'échantillonneur est au plus proche. Une surface n'est connue
  qu'une fois ses pixels sur la carte : un téléversement qui échoue ne laisse
  pas une surface au contenu quelconque.
- **Budget** : les octets de carte (écran, relais du flou, tampon de
  transfert, surfaces) sont comptés comme l'hôte les annonce et bornés ; ce
  qui ne tient pas est refusé avant d'être alloué, et un hôte qui annonce
  moins que les pixels est refusé aussi. Le relais compte au dernier
  contrôle de l'ouverture (un tampon de transfert annoncé plus grand que
  demandé ne fait plus dépasser le budget). Le plus grand côté est celui
  d'Opale (16 384) ou celui de la carte s'il est plus petit. Un
  remplacement de surface sonde d'abord la nouvelle image : refusé pour le
  budget, il garde l'ancienne.
- **Dimensionner le budget sur l'écran.** Écran, relais et tampon de
  transfert coûtent chacun largeur × hauteur × 4 octets. À 3840 × 2400 :
  3 × 36 864 000 = 110,6 Mo ; d'un budget de 256 Mio (268,4 Mo) il reste
  157,8 Mo, soit **quatre** surfaces plein écran — la cinquième fenêtre
  maximisée est refusée. Le budget par défaut convient jusqu'à 1920 × 1200
  environ ; au-delà il doit être choisi d'après l'écran. Une surface plus
  grande que le tampon de transfert est refusée (`Size`) : il n'y a pas de
  téléversement par bandes ; et un téléversement recopie d'abord toute la
  surface sur le tas (une copie de plus, bornée par le tampon).
- **Synchronisation, d'après la spécification** (relue le 2026-12-24,
  docs.vulkan.org) :
  - une passe qui **garde** l'image (`LOAD`) lit ce qu'une passe précédente
    a écrit, sans changement de disposition entre les deux : il n'y a donc
    pas de dépendance implicite (chapitre « Render Pass », « Render Pass
    Creation », `VkSubpassDependency` : la dépendance implicite depuis
    `VK_SUBPASS_EXTERNAL` n'existe que s'il y a une transition automatique
    depuis `initialLayout`). La passe déclare donc `EXTERNAL → 0`,
    `COLOR_ATTACHMENT_OUTPUT` des deux côtés, écriture → lecture et
    écriture (« Render Pass Load Operations » : `LOAD` est un accès
    `COLOR_ATTACHMENT_READ` à l'étage `COLOR_ATTACHMENT_OUTPUT`). Cela
    couvre deux passes sur des zones qui se recouvrent, et le retour du
    flou dans l'écran ;
  - la relecture pose une barrière de l'écriture de cible vers
    `TRANSFER_READ` avant la copie, et `TRANSFER_WRITE → HOST_READ` sur le
    tampon après : lever une barrière de file (`VkFence`) ne rend pas les
    écritures visibles à l'hôte (chapitre « Synchronization and Cache
    Control », « Fences », note ; « Access Types » : `HOST_READ` à l'étage
    `HOST`).
  Sans ces déclarations le comportement n'était pas défini, même si la
  carte du banc rendait juste.
- **Refus de l'hôte** (un `VkResult` d'échec, **sauf
  `VK_ERROR_DEVICE_LOST`**) : l'hôte a répondu, son état est connu. La carte tient cet état (enregistrement, passe, travail
  soumis) d'après ses seules réponses ; rien ne commence avant que
  `abandon` ait remis l'hôte en ordre — elle s'y remet d'elle-même au
  prochain appel — et ce qu'une création arrêtée en route a laissé est
  détruit. Un `vkEndCommandBuffer` refusé clôt l'enregistrement (le tampon
  est invalide, on ne le clôt pas deux fois).
- **Carte perdue** (`CarteError::Lost`, `CarteVulkan::lost`) : une commande
  restée **sans réponse lisible** — délai dépassé, réponse refusée par son
  décodeur, attente de la barrière dépassée — laisse l'état de l'hôte
  inconnu : la commande a pu être exécutée, le travail soumis tourne
  peut-être encore. Plus **aucune** commande ne part alors, jamais : ni
  réenregistrement d'un tampon peut-être en cours, ni destruction, ni
  fermeture. **`VK_ERROR_DEVICE_LOST`**, d'où qu'il vienne (réponse d'une
  commande, lecture de la barrière), perd la carte de la même façon : le
  périphérique de l'hôte ne rendra plus rien. `fault()` garde la cause première (un délai dépassé reste un
  `Timeout`, distinct de `Lost`, que rendent les appels suivants). Le
  porteur détruit le contexte entier et en rouvre un.
- **Échéances : l'opération entière, pas la seule barrière.** Une image
  (de sa première passe à la barrière levée), un téléversement, une mise à
  jour, un oubli, une relecture, une remise en ordre (`abandon`, qui a la
  sienne), la fermeture (la sienne aussi, même avec une image ouverte) :
  chacun a `OPERATION_DEADLINE_MICROS` (2 s) ; l'ouverture a
  `OPEN_DEADLINE_MICROS` (10 s : elle compile sept pipelines). Ce qui est
  compté est **le temps passé à attendre l'hôte** : la durée de chaque
  échange, lue à l'horloge du transport (`Transport::now`) avant et après,
  plus les pauses de l'attente de la barrière (comptées même si l'horloge
  est figée). Le temps que l'appelant laisse filer entre deux appels — une
  image ouverte, fermée sans être remise, reprise plus tard — n'est pas à
  la charge de l'hôte et ne perd pas la carte (0.7.3). Échéance dépassée :
  carte perdue (`Timeout`). **Le pire cas exact** : l'hôte retient une
  opération l'échéance plus *un* échange en cours, que la carte ne peut pas
  interrompre — c'est au porteur de le borner, et le trait `Transport`
  l'exige par écrit (une valeur courte pour un compositeur). Le banc donne
  5 s par commande : au pire 7 s pour une image face à un hôte qui se
  tait ; une image abandonnée puis remise en ordre, ou un appel sur une
  carte en désordre (remise en ordre puis opération), cumulent deux
  échéances. Un hôte qui répond à chaque commande juste sous le délai du
  porteur ne tient plus la carte indéfiniment : la deuxième réponse
  tardive la perd. Avec une horloge figée, les échanges ne sont plus
  mesurés : seul le délai du porteur borne chacun.
- **Oubli d'une surface** : `forget` ne détruit jamais une image dont le
  travail enregistré ou soumis se sert encore. La surface cesse d'exister
  tout de suite pour l'appelant ; son image est rendue — et son budget avec
  — une fois ce travail fini. Sans travail en cours, elle est recouverte
  avant d'être détruite ; pendant une image, elle ne l'est pas. Un oubli
  refusé par l'hôte se voit (`CarteVulkan::sound`).
- **Une ouverture qui échoue ne nettoie pas** : ce qui était déjà créé chez
  l'hôte n'est pas détruit. Le porteur détruit le contexte entier avant de
  réessayer ; rouvrir sur la même session ferait fuir ces objets.
- **Hôte hostile** : chaque réponse passe par les décodeurs engendrés ;
  comptes, tailles et attentes sont bornés.

- **Flou** : une seconde image de la taille de l'écran, le **relais**
  (comptée au budget, jugée contre ce que l'écran en a laissé). Sur un
  tirage `Flou`, la passe de l'écran est fermée ; `fragment-flou-lignes`
  écrit le rectangle dans le relais en lisant l'écran ;
  `fragment-flou-colonnes` l'écrit dans l'écran en lisant le relais, dans
  la passe rouverte, qui continue. Une barrière rend lisible ce que chaque
  passe vient d'écrire. Neuf échantillons au plus proche, bornés aux
  centres des texels de bord du rectangle. Six pipelines en tout.

Essais sans carte (joués par l'intégration continue) : un hôte d'essai
**docile** répond ce qu'un hôte Venus répondrait (réponses de référence
d'`opale-vk`) et juge l'ordre des commandes comme Vulkan le demande ; la
carte y est éprouvée image entière, puis avec trois pannes armées à
**chaque** rang d'appel :

- l'hôte **refuse** (`VkResult` d'échec) : la carte s'en remet, l'image
  suivante est valide, rien ne fuit ;
- la commande reste **sans réponse**, exécutée ou non (les deux cas) : la
  carte est perdue, et l'hôte d'essai vérifie qu'il ne reçoit plus rien ;
- la réponse est **abîmée** de quelques octets (trois graines par rang, sur
  toute la vie d'une carte : ouverture, téléversements, images à flou,
  relecture, fermeture) : jamais de panique, jamais de commande hors de son
  moment.

Pour l'ouverture, chacun de ses appels échoue une fois et rend la cause du
transport (l'essai compte autant de pannes que d'appels) : aucun ne s'arrête
plus à la première réponse. L'hôte docile refuse aussi un tirage qui lirait
l'image qu'il écrit, une passe qui garde une image écrite sans dépendance
déclarée, une copie vers le tampon sans barrière, une soumission après une
copie sans barrière vers la lecture par l'hôte, et la destruction d'une
image dont le travail en cours se sert. Ces essais jugent ce que la carte
**demande** ; ce qu'elle **dessine** est jugé par le banc, sur une vraie
carte.

## Le banc : la carte de la machine, à travers Venus

```
./check.sh --carte                              # la porte, puis tout le banc
cargo run --release -p opale-banc -- tout       # le banc seul
cargo run --release -p opale-banc -- triangle | anneau | composition [scènes] | cadence
```

`opale-banc` lance un `virgl_test_server --venus` à lui (prise et journal
dans `target/opale-banc/`, arrêté à la fin ; pas de `sudo`), lui parle le
protocole vtest, et y ouvre une session d'`opale-venus` dont il n'est que le
porteur : deux mémoires partagées, l'horloge, une pause, le passage d'une
commande hors de l'anneau. Trois essais :

- **`triangle`** : instance, carte, périphérique, image de 256 × 256, passe
  de rendu, nuanceurs `sommet-triangle` et `fragment-aplat`, tirage, copie,
  relecture ; comparé à une référence calculée depuis les sommets du
  nuanceur.
- **`anneau`** : l'anneau d'`opale-venus` et sa session contre le serveur
  réel. *Plein* : un anneau de 4 096 octets est rempli cinq fois pendant que
  l'hôte dort (ses réveils retenus), puis une commande de plus est écrite :
  la session trouve l'anneau plein, réveille l'hôte, attend et continue ;
  les positions font cinq fois le tour du tampon. *Refus* : une commande
  sur des objets inconnus met l'anneau en état `FATAL` ; la session le dit
  et n'écrit plus rien. *Menteur* : le serveur réel ne ment pas ; c'est le
  banc qui écrit un `head` faux (au-delà de `tail`, puis en arrière) dans la
  mémoire **réellement partagée** avec le serveur endormi. La session le
  refuse pour de bon et n'écrit rien. Cet essai prouve le refus du client
  sur une vraie session ; il ne dit rien d'un serveur malveillant.
- **`composition`** : les scènes au hasard d'`opale-essai` — les mêmes
  graines que pour `FausseCarte` — composées par `CarteVulkan` sur la carte,
  l'écran relu après chaque pas et comparé à la composition de référence.

**Ce qui est prouvé** (le 2026-12-24, sur l'hôte de développement : Mesa
26.3.2, carte graphique intégrée,
virglrenderer 1.3.0, vtest version 4, protocole Venus 3) :

- **depuis la 0.11.0, la campagne joue aussi des ombres** : 300 scènes,
  7 234 pas sans rien à rendre, 11 454 tirages translucides, 30 561 tirages
  d'ombre et 4 238 flous, écart 0 ; rejouée à la 0.12.0 avec les flous de
  trois tours : 898 500 commandes Venus en 82 s, écart 0 ;
- **composition identique au pixel, tolérance 0, transparences et flous
  compris** (0.6.0) : 300 scènes de 60 pas (dont 9 419 pas sans rien à
  rendre, qui ne coûtent aucune commande), 41 747 700 pixels relus, plus
  grand écart d'un canal : 0. Parmi les tirages : 11 455 translucides et
  5 204 flous en deux passes (3 189 668 pixels floutés). Environ 632 000
  commandes Venus, 90 s, charge moyenne de la machine 10,8. Contrôle fait
  à la main : en laissant le flou lire un texel au-delà de son rectangle,
  la première scène échoue à son 18e pas. À la 0.7.0, l'occultation
  retire les tirages cachés : la même campagne joue 11 062 tirages
  translucides et 5 073 flous, toujours à écart 0. À la 0.7.1 la campagne
  change (bande de confiance au hasard, surfaces du système, au plus huit
  verres floutés, tentatives de surface étrangère) : 300 scènes, 8 683 pas
  sans rien à rendre, les mêmes 41 747 700 pixels relus, 10 390 tirages
  translucides, 4 664 flous (2 358 355 pixels floutés), environ 672 000
  commandes Venus en 70 s, écart 0. À la 0.7.2 la campagne change encore
  (identifiants délivrés par un registre à six clients, deux verres
  floutés par client, verres cachés non comptés, couches à marque
  contrefaite) : 300 scènes, 8 704 pas sans rien à rendre, 41 747 700
  pixels relus, 9 840 tirages translucides, 4 210 flous (2 189 677 pixels
  floutés), environ 668 000 commandes Venus en 79 s, écart 0. À la 0.7.3 la campagne
  pose en plus des aplats opaques sur les verres et concentre les verres
  sur deux clients (c'est ce qui lui fait voir le défaut R1) : 300 scènes,
  8 845 pas sans rien à rendre, 9 813 tirages translucides, 3 664 flous
  (2 028 064 pixels floutés), environ 654 000 commandes Venus en 76 s,
  écart 0. Les scènes portent des couches
  translucides, des
  surfaces non prémultipliées, absentes ou trop petites, des mises à jour
  par zone, des couches du système, des écrans jusqu'à 160 pixels ;
- **l'arrondi du nuanceur est ce qui rend l'identité possible** : sans lui
  (contrôle fait une fois à la main), la deuxième scène diffère d'un niveau
  sur un canal dès son cinquième pas (`ff0b9584` pour `ff0b9585`) — l'écart
  que la relecture de la 0.4.0 avait calculé. Avec lui, aucune tolérance
  n'est nécessaire sur cette carte ;
- `sommet-quad` et `fragment-couche`, textures, échantillonneur au plus
  proche, jeux de descripteurs, téléversements entiers et par zone, les
  sept pipelines : joués sur une vraie carte, et justes au pixel ;
- le triangle : 65 536 pixels identiques à la référence (fond `ff336699`,
  8 192 pixels `ffff8000`) ; aucun centre de pixel n'est sur une arête et
  les couleurs sont exactes sur 8 bits (deux essais le vérifient) ;
- l'anneau plein, le tour des positions, le refus de l'hôte et le `head`
  menteur, contre le serveur réel ;
- les 63 commandes de la liste blanche ne sont pas toutes jouées par le
  banc : celles qu'il joue sont acceptées par le décodeur Venus réel
  (`virgl_render_server`) et leurs réponses lues par les décodeurs
  engendrés.

**Une mémoire de carte projetée n'est pas cohérente d'elle-même.** Constat
du banc : sur cette carte (processeur et carte ne partagent pas le dernier
niveau de cache), le tampon de transfert, projeté par son descripteur comme
une mémoire ordinaire à cache, rendait parfois l'image d'**avant** : 13 à 54
relectures fausses sur 300, d'une exécution à l'autre. Le banc chasse donc
les caches du processeur (`clflush` entre deux `mfence`) avant de lire et
après avoir écrit une mémoire de la carte : 0 relecture fausse. Le pilote
Vulkan de l'hôte fait de même pour ses propres projections. Sur Silex, la
projection d'une mémoire de carte devrait être sans cache, ou chassée de même :
c'est écrit dans les demandes à Quartz et à Basalte. Depuis la 0.13.3, `opaled`
l'écrit sans passer par les caches (`Fenetre::verser`) et ne les chasse plus
qu'avant de lire.

**Une seconde cause possible, écartée par la mesure (0.7.1).** Jusqu'à la
0.7.0 la relecture se faisait sans la barrière de mémoire
`TRANSFER_WRITE → HOST_READ` que la spécification exige : cela aurait pu
expliquer les mêmes relectures fausses. La barrière ajoutée, l'expérience a
été refaite avec la purge des caches coupée (`OPALE_SANS_PURGE=1`) : **4
séries sur 4 échouent dès la première scène** (pixel périmé au pas 29, 3, 6
et 3) ; purge rétablie, écart 0. La barrière manquait, mais elle n'était pas
la cause : le constat tient, et les demandes aussi.

### Cadence : la durée d'une image

**Mesure au calme (0.12.0, 2026-12-25)** : charge moyenne 0,8 à 0,9 sur une
minute, trois tours ; médianes des trois tours, carte intégrée,
1280 × 800, 200 images par régime :

| Régime | Pixels recomposés | Commandes Venus | Médiane | 95e centile |
|---|---|---|---|---|
| le pointeur bouge | 399 | 27 | 2,05 ms | 2,44 – 2,47 ms |
| une fenêtre redessine 64 × 64 | 4 096 | 39 | 4,23 – 4,26 ms | 5,01 – 5,08 ms |
| tout l'écran abîmé (verre de la barre compris) | 1 024 000 | 74 | 2,84 – 2,87 ms | 3,06 – 3,12 ms |
| une fenêtre de 480 × 360 se déplace | 176 781 | 27 | 2,65 – 2,66 ms | 2,85 – 2,93 ms |
| la même, avec son ombre | 235 277 | 37 | 2,77 – 2,79 ms | 2,95 – 2,96 ms |
| la même, en verre dépoli | 176 781 | 70 | 2,86 – 2,89 ms | 3,03 – 3,07 ms |

L'**ombre** ajoute donc environ 0,12 ms et le **verre** environ 0,22 ms à
l'image de la fenêtre qui se déplace, vus du client. Ce n'est pas le temps
de calcul de la carte seule : la barrière était relue toutes les 1,5 ms
(depuis la 0.13.3, après 20 µs, puis de moins en moins souvent) et le
transport domine. Mémoire de carte : aucune de plus pour l'ombre ; le verre
se sert du relais que la carte ouvre de toute façon (une image de la taille
de l'écran, 4 000 Kio en 1280 × 800). Le bureau d'essai tient 31 696 Kio en
tout, avant comme après les effets. Rien de cela ne vaut pour Silex.

Mesures précédentes, sur une machine chargée :

`opale-banc cadence` joue un bureau de 1280 × 800 (fond, une fenêtre
opaque, une fenêtre translucide, une barre en verre dépoli, un pointeur)
dans trois régimes de 200 images, chacune chronométrée de la modification
de la scène jusqu'à la barrière levée par la carte. La même suite est jouée
sur la carte logicielle : l'écran final de chaque régime est identique au
pixel. Mesure du 2026-12-24, carte intégrée :

| Régime | Pixels recomposés | Commandes Venus | Médiane | 95e centile | Min. – max. |
|---|---|---|---|---|---|
| le pointeur bouge | 399 | 27 | 1,93 ms | 3,17 ms | 1,87 – 4,03 ms |
| une fenêtre redessine 64 × 64 (téléversement compris) | 4 096 | 39 | 3,92 ms | 5,67 ms | 3,43 – 7,27 ms |
| tout l'écran abîmé (flou de la barre compris) | 1 024 000 | 46 | 3,22 ms | 4,18 ms | 2,06 – 5,25 ms |

Mesure de la 0.7.3, troisième tour de la comparaison ci-dessous (le nombre
de commandes par image n'a pas changé depuis la 0.7.0).

**L'écart de la 0.7.2 n'est pas dans le code.** La 0.7.2 avait mesuré
3,47 ms de médiane pour l'écran entier, contre 2,68 ms à la 0.7.1. Les
exécutables de la 0.7.1 et de la 0.7.3 ont été rejoués en alternance, trois
tours, dans les mêmes conditions (`scratch/opale/ab/ab.log`) :

| Médiane, trois tours | 0.7.1 | 0.7.3 |
|---|---|---|
| le pointeur bouge | 1,98 / 1,99 / 2,04 ms | 1,99 / 1,98 / 1,93 ms |
| une fenêtre redessine | 3,97 / 4,01 / 4,30 ms | 4,46 / 4,01 / 3,92 ms |
| tout l'écran abîmé | 3,55 / 3,34 / 3,31 ms | 3,63 / 3,38 / 3,22 ms |

La 0.7.1 rejouée aujourd'hui donne elle-même 3,3 à 3,6 ms pour l'écran
entier : les deux versions ne se distinguent pas, et la différence d'un
tour à l'autre dépasse celle d'une version à l'autre. Les 2,68 ms de la
0.7.1 tenaient à l'état de la machine ce jour-là. **Ce que cette mesure ne
dit pas** : elle devait être prise à charge basse (moins de 3) ; après 45
minutes d'attente la charge n'était descendue qu'à 6,2 (d'autres travaux
occupaient la machine, hors de ma main), et la comparaison a été jouée à
cette charge. La mesure au calme est celle de la 0.12.0, plus haut. **Charge de la machine
pendant la mesure** : charge moyenne 6,2 à 6,6 (1 min), 7,4 (5 min), 8,3 (15 min)
sur une machine de travail occupée par d'autres tâches ; le banc lui-même
était borné à trois cœurs. Ces durées sont donc
pessimistes et bruitées ; ce sont des mesures, pas des seuils, et la porte
n'en juge aucune.

Ce qu'elles disent, honnêtement :

- les médianes et les 95es centiles tiennent dans les 20 ms d'une image à
  50 par seconde (décision provisoire Q5), sur ce banc, sous cette charge ;
  **pas tous les maximums, d'une mesure à l'autre** : à la 0.7.0 (charge
  moyenne 8,7 à 12,9) deux mesures du même jour avaient donné pour l'écran
  entier des médianes de 3,51 et 7,62 ms, et pour la seconde un 95e centile
  de 15,24 ms et un maximum de 20,29 ms ; à la 0.7.1, une mesure jouée
  pendant que la machine compilait autre chose a vu une image du régime
  « pointeur » à 19,60 ms (médiane 1,97 ms). La dispersion tient à la
  machine, pas au rendu ; rien n'est garanti sur le pire cas ;
- **la durée ne suit pas le nombre de pixels** : recomposer 399 pixels ou
  1 024 000 coûte du même ordre. Sur ce banc l'image est dominée par les
  allers-retours du transport (chaque commande à réponse est attendue ;
  la barrière était relue toutes les 1,5 ms jusqu'à la 0.13.2), pas par le remplissage, que
  cette carte fait en bien moins d'une milliseconde. Le gain des zones
  abîmées se lit dans la colonne des pixels — donc en énergie et en bande
  passante mémoire — pas dans celle des millisecondes ;
- le régime « fenêtre » est le plus lent parce qu'un téléversement est une
  soumission de plus, attendue elle aussi ;
- rien de cela ne vaut pour Silex : vtest n'est pas virtio-gpu, et la
  cadence réelle dépendra du transport de Quartz et de l'échange à la
  trame. Ce qui se transposera : le nombre de commandes et de pixels par
  image.

Pistes notées, non faites : grouper les commandes sans réponse et n'attendre
qu'à la présentation ; attendre la barrière par notification plutôt que par
relecture.

**Ce qui n'est pas prouvé** :

- rien sur Silex : vtest tient la place de virtio-gpu, de Quartz et du
  noyau ; le transport réel (`quartz-gpud`, fenêtre de l'hôte) n'existe pas ;
- l'identité au pixel n'est établie que sur **une** carte et **un** pilote.
  Le mélange d'une carte est en flottants ou en virgule fixe selon le
  matériel : une autre carte peut différer d'un niveau, et il faudra alors
  dire la tolérance. Le banc prend la tolérance en paramètre ;
- la présentation (balayage) et une cadence tenue dans le temps : le banc
  mesure la durée d'une image, il n'y a ni échange à la trame ni horloge
  d'affichage (c'est l'affaire de Quartz, voir les demandes) ;
- deux effets, le verre dépoli à rayon fixe et l'ombre à coins carrés : ni transition, ni flou
  réglable, ni mise à l'échelle (donc pas d'échantillonneur bilinéaire) ;
- les couches de validation de Vulkan ne sont pas dans la porte : elles ne
  sont pas installées sur la machine de travail, et le banc de la 0.7.2 a
  été joué une fois sous une copie ancienne trouvée sur place (voir
  « Sous la couche de validation ») ;
- un serveur malveillant : le `head` menteur est écrit par le banc ;
- **le bout en bout n'est pas dans l'intégration continue** : `--carte`
  demande `virgl_test_server` et une carte avec son pilote Vulkan. La CI
  joue tout ce qui s'en passe : flux et réponses de référence, anneau par
  propriétés, session face à un porteur d'essai, réponses hostiles, scène,
  nuanceurs relus par `naga`, et la carte Vulkan face à un hôte d'essai
  docile qui juge l'ordre de ses commandes. Ce que la carte dessine, et
  l'anneau face à un vrai hôte, ne sont protégés d'une régression que par
  `./check.sh --carte`, lancé à la main sur la machine de travail avant
  chaque version. **Il n'y a pas de mode sans carte du banc**, et c'est
  dit plutôt que simulé : la machine de travail n'a que les pilotes Vulkan
  de sa carte (aucun pilote logiciel installé, et en installer un demande
  des droits que ce travail n'a pas) ; un mode « rendu logiciel » ne
  pourrait donc être éprouvé nulle part avant d'être confié à la CI, et
  une CI non éprouvée ne prouverait rien. Le banc refuse d'ailleurs de
  dire « réussi » sur une carte non matérielle (« NON PROUVÉ »), sur zéro
  scène, ou sur un nombre de scènes illisible.

Tout ce qui vient du serveur est jugé : numéro et longueur de chaque
réponse vtest, capset d'au plus 1 Kio, un descripteur et un seul par
mémoire (les autres sont fermés), taille du fichier vérifiée avant sa
projection, réponses Venus copiées hors de la mémoire partagée avant d'être
décodées, comptes annoncés bornés, mémoire de carte bornée par un budget,
attentes bornées (10 s par lecture vtest, 5 s par commande ; une échéance
à l'horloge par opération entière : 2 s dans la carte, 10 s pour son
ouverture ; 30 s pour la barrière du triangle du banc, qui n'emploie pas
la carte ; plus au pire l'échange en cours). Les lectures et écritures de mémoire partagée sont volatiles. Le
seul `unsafe` du dépôt est dans `outils/opale-banc/src/sys.rs`. Limite
dite : un serveur qui rétrécirait un fichier déjà projeté tuerait l'outil
(SIGBUS) ; sur Silex la mémoire partagée vient du noyau.

## Sous la couche de validation

`vulkaninfo` ne connaît aucune couche `VK_LAYER_KHRONOS_validation` sur la
machine de travail, et en installer une demande des droits que ce travail
n'a pas. Une copie se trouvait pourtant sur place, dans les fichiers d'un
client de jeux : la couche 1.3.284 (plus ancienne que le Vulkan 1.4 de la
carte ; la copie 1.3.224 d'un autre paquet ne se charge pas, il lui manque
un symbole de SPIRV-Tools). Sans rien installer, un manifeste qui la
désigne et un lanceur du serveur qui pose `VK_LAYER_PATH`,
`VK_INSTANCE_LAYERS` et un journal par processus l'ont chargée **dans le
serveur de rendu**, là où les commandes Venus deviennent des appels Vulkan.

`opale-banc tout` de la 0.7.2 sous la couche : RÉUSSI, écart 0, et trois
sortes d'erreurs seulement, toutes à la liaison de mémoire :
`VUID-VkExportMemoryAllocateInfo-handleTypes-00656`,
`VUID-vkBindImageMemory-memory-02728`, `VUID-vkBindBufferMemory-memory-02726`.
Elles viennent du serveur, pas des commandes d'Opale : virglrenderer ajoute
lui-même `VkExportMemoryAllocateInfo` (dma-buf) à toute allocation d'un
type de mémoire visible de l'hôte (`vkr_device_memory.c`), pour pouvoir en
faire un blob, alors que l'image n'a pas été créée pour l'export ; sur
cette carte tous les types de mémoire sont visibles de l'hôte, Opale ne
peut pas l'éviter. Aucune erreur de passe, de disposition d'image, de
barrière, de descripteurs ni de pipeline.

**Témoin** : la 0.7.1 jouée de la même façon (20 scènes) donne en plus
`VUID-VkRenderPassBeginInfo-renderPass-00904` — la passe incompatible avec
son tampon d'image, constat N1 de la relecture. La couche voit donc bien
les commandes d'Opale, et la 0.7.2 n'a plus cette erreur.

Limites : une seule exécution, hors porte et hors CI ; une couche de 2024
qui ne connaît pas Vulkan 1.4 ; la couche répète peu un même message, les
comptes ne disent donc pas combien d'appels sont en cause, seulement
lesquelles des règles ; la validation de synchronisation
(`VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION`) n'était pas
activée : l'ordre lecture par nuanceur → écriture de cible reste jugé par
la seule image rendue.

## La première image sur Silex

Depuis la 0.8.0, Opale rend une image **sur Silex**, par le chemin
complet : `opaled` (service de Silex) → protocole de l'accélération du
pilote graphique de Quartz (`quartz_wire::accel`) → virtio-gpu → Venus chez
l'hôte → la carte de l'hôte, et retour.

```
presente ──(1) image ? + mémoire──▶ opaled ──(2) bonjour, blobs, anneau──▶ quartz-gpud ──▶ carte
   ▲                                   │   (3) commandes Venus : anneau dans un blob partagé avec l'hôte
   │                                   │   (4) relecture de l'écran rendu
   └──(5) pixels dans la mémoire──────┘
presente ──(6) copie dans l'image de balayage, présentation (chemin 2D)──▶ quartz-gpud
```

- **`opaled` n'a pas l'écran.** Le pilote ne donne l'accélération qu'au
  service que son manifeste nomme, et lui refuse l'écran ; l'écran est à
  un autre (`presente` sur le banc, Jaspe demain). L'image passe donc de
  l'un à l'autre par une mémoire que le détenteur de l'écran paie et
  confie (`opale_silex::image` : une demande, une issue).
- **256 octets suffisent hors de l'anneau.** Seules la déclaration de
  l'anneau (`vkCreateRingMESA`) et ses réveils passent par un message au
  pilote ; toutes les autres commandes sont écrites dans un anneau de
  128 Kio, dans un blob que l'hôte lit directement (`porteur`).
- **Rien n'attend hors de l'anneau.** Le pilote ne répond à une soumission
  qu'une fois ses octets exécutés, et ferme la session après une seconde :
  un contexte occupé retiendrait, à la création suivante, toute la file de
  la carte virtuelle, l'écran avec (mesuré, scénario `gpu-opale-retenu`).
- **La fenêtre du pilote** (256 Mio sur le banc) se range bout à bout, et une
  plage ressert une fois reprise : à la fin d'une session, le pilote retire
  lui-même chaque mémoire qu'il a confiée (`memory_revoke`, Quartz 0.41.0).
  `opaled` les projette donc en l'acceptant (`ACCESS_REVOCABLE`), et rend les
  siennes avant de dire « au revoir ».
- **Une mémoire reprise sous `opaled` le tue, et c'est voulu** : pilote mort, ou
  client qui reprend ce qu'il a prêté. Y toucher est une faute de page ; rien
  ne la prévient, ne l'attrape ni ne recommence, `init` la dit, le pilote montre
  son image neutre. Reprise sans qu'il y touche, elle est oubliée pour de bon,
  et le journal dit sa poignée déjà morte (`opaled: memory handle already dead`),
  sans en deviner la cause.
- **Qui tient le point d'appel d'`opaled` peut le tuer**, autant de fois qu'il
  veut : prêter une mémoire, la reprendre pendant qu'il la lit ou l'écrit. En
  séance, tout autre appelant est refusé (`STATUS_BUSY`) avant que sa mémoire
  soit projetée ; hors séance, une image seule suffit, et `init` cesse de
  relancer un service qui meurt trop. **Seul le bureau doit donc détenir ce point
  d'appel** : il ne nuit alors qu'à lui-même, et l'écran garde le chemin 2D.
- **Une session est rendue à coup sûr** (`cloture::tenir`) : « au revoir »
  (`OP_BYE`) rend aussi le contexte, et n'en rouvre pas ; `STATUS_OK`
  n'est dit qu'une fois la fermeture confirmée par le pilote ; sans cette
  preuve le service meurt, et son témoin de vie fait rendre le reste.
- **Tout est jugé** : taille exacte et droits de chaque poignée de blob,
  taille et droits de la mémoire du client, états et délais du pilote. Un
  refus est rendu à qui a demandé l'image ; il ne tue pas le service.
- **Sans accélération**, `opaled` le dit et `presente` compose la même
  image par la carte logicielle : l'écran est identique, au pixel.

### Une séance : l'image reste sur la carte

La voie ci-dessus relit l'image ; elle reste celle d'une image isolée.
Depuis la 0.9.0, `opaled` tient aussi une **séance** (`OP_OPEN`, `OP_DRAW`,
`OP_CLOSE`) où aucun pixel ne passe par le processeur :

```
opaled ── rendu ──▶ écran Vulkan ── copie des zones en retard ──▶ sortie (blob, 1 de 2)
opaled ── OP_BLOB_OFFER (taille, pas de ligne) ──▶ quartz-gpud
presente ── OP_DRAW ──▶ opaled ;  presente ── OP_SHOW_BLOB (zones) ──▶ quartz-gpud
quartz-gpud ── copie par la carte ──▶ son image cachée ── bascule ──▶ écran
```

- **Deux copies, toutes deux par la carte.** Montrer le blob directement
  marche aussi (essayé), mais laisserait au moteur de rendu une image à
  l'écran qu'il peut changer sans que personne présente : sa mémoire Vulkan
  ne peut pas lui être retirée. Le pilote en prend donc une copie privée,
  des seules zones changées.
- **L'image quitte l'écran avec son offre** : séance fermée ou moteur mort,
  le pilote montre son image neutre, noire, et le détenteur de l'écran
  présente la sienne.
- **À qui est la séance** (`garde`) : à qui l'a ouverte, qui joint un témoin
  de vie ; mort, elle est fermée dans la seconde au
  repos, à la fin de la demande en cours sinon. Les autres reçoivent
  `STATUS_BUSY`. Vivant mais muet pendant trente secondes, il la perd aussi, et
  l'écran avec : un bureau immobile dit `OP_KEEP` de temps en temps. Sans
  horloge, la séance se ferme, puis le service finit pour être relancé :
  aucune attente n'est sans échéance.
- **Une sortie lue n'est pas réécrite** (`remises`) : chaque image a une
  génération, et l'appelant dit avec `OP_DRAW` si l'une d'elles a été montrée
  ou laissée ; cela ne rend qu'elle, et l'image suivante va dans n'importe
  quelle sortie libre. Un refus faute de sortie ne change rien. Les zones d'une image partent de la
  dernière **montrée**. Une sortie est remise au pilote après chaque image, et
  reprise (`OP_BLOB_TAKE`) avant d'être réécrite : entre les deux, le pilote
  refuse de la montrer. Rien n'empêche un moteur qui triche d'écrire pendant la
  copie ; il ne mêle que ses propres images.
- **La scène vient du client** (`OP_TRANSFER`, `OP_SURFACE`, `OP_UPDATE`,
  `OP_FORGET`, `OP_SCENE`) : il copie les zones changées dans une mémoire
  qu'il paie et prête en lecture seule, `opaled` les copie sur la carte puis
  juge sa copie. 64 surfaces et 64 couches au plus ; octets annoncés à
  l'ouverture (huit écrans, entre 64 et 256 Mio), dont un huitième au système
  seul. Un refus dit son motif et ne change rien. Entre deux bandes
  d'une copie, `opaled` regarde l'heure et le client : passé trois secondes, ou
  client mort, il s'arrête et finit la séance ; la bande commencée va à son
  terme, bornée par l'échéance de la carte.
- **Peindre soi-même** (`OP_SHARE`, `OP_DAMAGE`, `OP_UNSHARE`) : deux tampons dans
  une mémoire de la carte, prêtés au client. La carte copie les zones dites dans
  l'image privée de la surface, et ne dessine que celle-ci : écrire pendant la
  copie ne gâte que sa propre surface, jusqu'à la prochaine zone dite. Ni les
  surfaces du système, ni les protégées. La mémoire est reprise par le noyau,
  confirmée, puis effacée par la carte avant de resservir ; le client n'y écrit
  que par `opale_memoire::Pretee`, qui survit à la reprise.
- **Tout oublier** (`OP_WIPE`, `Coffre::oublier`) : une seule fonction, qui
  parcourt tout ce qui peut porter un pixel confié, même si quelque chose
  refuse. Les sorties sont reprises au pilote, qui refuse alors de les
  montrer ; la mémoire de transfert est retirée, le noyau disant chaque page
  traitée, comme toute projection d'avant dont le retrait n'était pas
  confirmé, reprise ici ; une poignée de client que le noyau n'a pas dite
  fermée interdit pour toujours de dire « fait » ; surfaces, écran, relais, échange et sorties sont recouverts, les
  commandes effacées de l'anneau. `STATUS_OK` ne vient qu'après tout cela ;
  sinon `STATUS_DEVICE`, ce qui reste, et la séance finit. Une projection qui
  reste fait mourir le service, sa fin étant ce qui la retire.
- **Rien à ne pas oublier** : après l'oubli, la séance et la scène sont
  neuves, construites de rien ; dans la carte, chaque champ est nommé et classé
  (`inventaire`), et ceux dits sans pixel le sont par leur type. Un champ de
  plus ne se compile donc pas sans qu'on dise ce qu'il devient. Que ce qui est
  dit recouvert le soit, le compilateur ne le prouve pas : les essais le
  relisent. Et le tas d'`opaled` met à zéro tout bloc qu'on lui rend, copies
  abandonnées sur une erreur comprises.
- **Ce que l'oubli ne garantit pas** : ce que l'hôte garde de son côté (ses
  tampons de commandes, ses caches, ses propres copies, la mémoire de carte
  qu'il réemploie : Opale recouvre ses images, elle ne voit pas les pages) ;
  la pile et les registres d'`opaled`, où passent un bloc de lecture et des
  couleurs ; une séance **finie sans qu'on le demande** (muette, remplacée,
  moteur mort) : images, échange, anneau et sorties sont rendus à l'hôte sans
  être recouverts, et le noyau remet à zéro les pages qu'il redonne ; l'image
  déjà à l'écran, qui y reste jusqu'à ce que son détenteur présente autre chose.
  Fermer (`OP_CLOSE`) efface d'abord comme « tout oublier », et son issue dit si
  tout l'a été.
- **Une issue se relit** jusqu'à la demande suivante, un refus immédiat ne
  l'efface pas : qui a cessé de l'attendre ne la perd pas.
- L'écran, son relais, l'échange et les deux sorties tiennent 24 223 Kio en
  1280 × 800 ; les surfaces s'y ajoutent.
- **Quota d'`opaled` : 48 Mio** (jamais 32, la taille de son tas). Par calcul,
  au pire : 32 Mio de tas, 0,35 Mio de programme, 0,25 Mio de pile (hypothèse
  haute) et environ 110 tables de pages, soit 0,43 Mio : 33 Mio et un peu. Les
  tables couvrent 2 Mio chacune : 66 pour deux transferts de 64 Mio, l'ancien
  et le nouveau pendant un remplacement ; 17 pour le tas ; 5 pour l'échange ;
  le reste pour l'anneau, le programme et les niveaux supérieurs. Elles sont
  prises à la projection et rendues au retrait. Quota épuisé à ce moment : la
  mémoire est refusée.

### Construire et jouer

```
silex/construire.sh                  # opaled, opale-presente (cible nue)
cargo run --release -p opale-banc -- premiere   # la référence, sur l'hôte
cargo run --release -p opale-banc -- oubli      # « tout oublier », relu sur la carte
```

`silex/construire.sh` rapporte d'abord Quartz et Basalte aux révisions épinglées
(`outils/quartz.sh`), et refuse toute dépendance prise ailleurs
(`outils/arbres.sh`) : aucun arbre voisin n'entre dans la construction.

Dans un arbre de Quartz à cette révision :

```
QUARTZ_OPALE=<opale>/silex/target/x86_64-unknown-none/release scripts/services.sh opale
QUARTZ_OPALE_REFERENCE=<opale>/target/opale-banc/premiere-1280x800.ppm \
    python3 scripts/essai-pilotes.py target/essai/opale/esp <dossier> gpu-opale
```

### Ce qui est prouvé (2026-12-24, QEMU avec Venus, une machine)

- `gpu-opale` : l'écran de Silex, capturé, est **identique au pixel**
  (1 024 000 pixels) à l'image que le banc de l'hôte fait rendre par la
  carte de la machine (`opale-banc premiere`), elle-même identique à la
  référence calculée sans carte ; environ 180 commandes Venus (le compte
  varie avec les attentes), toutes par l'anneau
  sauf sa déclaration.
- `gpu-opale-sans` : sur une carte sans accélération, la même capture, par
  la carte logicielle.
- `gpu-opale-bureau` (2026-12-25, binaires `OPALE_ESSAI=bureau`, référence
  `opale-banc bureau`) : six images d'un bureau (fond, trois fenêtres dont
  une translucide et une qui sort de l'écran, panneau et invite du système),
  montrées par les deux sorties tour à tour, chacune **identique au pixel**
  à sa référence ; le moteur écrit ensuite dans ses deux sorties sans que
  personne présente, l'écran ne change pas ; séance fermée, puis moteur
  mort avec son image à l'écran : écran neutre, puis l'image 2D que son
  détenteur présente, identique. Depuis la 0.13.0, tout ce bureau est confié
  par le protocole ; au milieu, un « tout oublier » : l'ancienne image refusée
  par le pilote, l'écran 2D présenté sans attendre l'issue, une image du
  moteur toute noire, puis le bureau confié de nouveau ; les trois comparées
  au pixel (Quartz 0.40.2).
- `opale-banc oubli` (2026-12-26, carte de la machine) : des couleurs témoins
  sont vues dans les deux sorties, l'écran, le relais du flou et l'anneau ;
  aussitôt après l'oubli, sans rien dessiner, aucune n'y est plus, et une
  surface recréée est transparente.
- Le tas (`silex/memoire/tests/oubli.rs`, sur l'hôte) : après une séance et un
  oubli, aucun bloc, tenu ou rendu, ne porte un pixel ou une couleur confiés ;
  sans l'effacement, le même essai les retrouve.

- `silex/essais/reprise.py` (2026-12-26, binaires `OPALE_ESSAI=reprise`,
  `opaled` livré, Quartz 0.41.0) : le client reprend la mémoire qu'il a prêtée.
  Sans que le moteur y touche, « tout oublier » répond fait et la même séance
  montre l'image suivante ; juste avant une lecture, le moteur meurt sans un mot
  de plus, l'écran passe à l'image neutre puis à l'image 2D, comparées au pixel.
- `silex/essais/mesure.py` (2026-12-26, binaires `OPALE_ESSAI=mesure`) : ce que
  coûtent, vus du bureau, une copie, un dessin et une présentation, en
  1360 × 768 et 3840 × 2160, par copie et en partagé, morceau par morceau puis
  d'un bout à l'autre sur la même scène. Aucun seuil ; trois images sont jugées
  au pixel (après la copie, après le partage, après des tampons redemandés),
  sauf avec `MESURE_SANS_RELECTURE=1`, qui ôte la relecture de l'écran par
  l'hôte. Chiffres dans `CHANGELOG.md` (0.13.3, 0.14.0).
- `silex/essais/partage.py` (2026-12-27, binaires `OPALE_ESSAI=mort`, Quartz
  0.42.0) : un client hostile d'une surface partagée (zones et tampons faux,
  surface protégée, mémoire confiée plus loin, rafale de zones, écriture pendant
  la copie avec l'image suivante jugée au pixel, tampons rendus puis écrits et
  redemandés 48 fois, trop de partages), puis la mort du moteur pendant qu'il
  peint : il vit.

### Ce qui ne l'est pas

- Qu'une écriture du client soit tombée à l'instant même où la carte copie : l'essai
  vise ce moment sans le voir.
- Une mémoire reprise **pendant** la lecture elle-même, et le moteur relancé
  ensuite par `init`, ne sont pas joués.

- Pas de cadence tenue ni de synchronisation avec l'affichage ; une seule
  taille ; la scène est celle d'un bureau d'essai, pas encore celle de Jaspe.
- `opaled` ne vérifie pas que l'hôte rend sur une carte matérielle (le
  banc de l'hôte, lui, le vérifie).
- Une commande du pilote sans réponse après une seconde condamne la session, et
  tout est repris quand la carte répond enfin. `opaled` rend alors
  `STATUS_DEVICE` sans plus toucher à l'anneau, sauf dans un cas : si c'est le
  réveil de l'hôte qui a tardé pendant qu'une texture se décrit, il écrit encore
  ses destructions (`CarteVulkan::texture`). Que la reprise tombe dans ce court
  instant, et il meurt au lieu de répondre ; rien n'est dit fait à tort. Établi
  en lisant le code, jamais vu.
- `opaled` sert quiconque tient un point d'appel vers lui (à ne donner qu'au
  bureau, voir plus haut), un à la fois, et ne détruit pas ses blobs un à un :
  la fermeture de la session rend tout.
- La fermeture non confirmée, le demandeur mort en séance, la séance
  remplacée et la fenêtre épuisée sont essayés dans leurs décisions
  (`tests/service.rs`), pas joués sur Silex.
- Les services de `silex/` n'ont pas d'essai d'hôte ; leur logique jugée
  est dans `opale-silex` (porteur, protocole, clôture, garde, remises,
  délais, projections, scène confiée, coffre) et dans `opale-memoire`, qui en
  ont.
- Rien derrière IOMMU, rien sur le matériel réel.

## Vérifier

```
./check.sh            # tout ce qui ne demande pas de carte
./check.sh --carte    # en plus : le banc, sur la carte de l'hôte
```

Sommes des fichiers tiers, liste des licences tierces à jour
(`LICENCES-TIERCES.md`, engendrée par `outils/licences.sh`), format,
dépendances (rien de tiers dans le
produit, pas de `build.rs`), en-têtes (`no_std`, `forbid(unsafe_code)`),
clippy `-D warnings`, construction pour `x86_64-unknown-none`, essais,
documentation ; pour `silex/` : `unsafe` cantonné, format, et clippy et
construction contre Quartz et Basalte aux révisions épinglées (`quartz.rev`,
`dependances.toml`, rapportées par `outils/quartz.sh`, jamais commitées). Sur une machine partagée, lancer dans un cgroup à mémoire
plafonnée.

Écart avec Grès : la porte commune de Grès (`outils/porte.py`) n'admet pas
encore de dépendance d'essai de l'hôte ; Opale a donc sa porte, courte, en
attendant que la porte commune sache l'exprimer.

## Licence

« MIT OR Apache-2.0 » (`LICENSE-MIT`, `LICENSE-APACHE`). Ce qui vient de
venus-protocol (`tiers/venus/`, un en-tête du harnais de référence) garde ses avis (Khronos, Google ; « Apache-2.0 OR MIT »).

# Journal des versions d'Opale

## 0.14.0 — 2026-12-27 · « Peindre soi-même »

Sujet sensible (mémoire de la carte ouverte au bureau, faute de page rattrapée,
effacement). À prendre avec Quartz 0.42.0 et Basalte 0.39.0. La copie marche
comme avant ; un bureau qui ne demande rien de neuf ne voit aucun changement.

Une image **d'un bout à l'autre** : du premier pixel que le bureau copie hors de
sa mémoire à la réponse du pilote qui la montre. Des deux côtés la même scène (une
couche opaque plein écran), la même zone et les mêmes pixels neufs à chaque image ;
les composer n'est pas compté. Médianes de chacun des trois tours, en
millisecondes, sous QEMU avec Venus, **sans relecture de l'écran par l'hôte**
(voir plus bas) ; des ordres de grandeur, pas des seuils :

| | copie | partagée |
|---|---|---|
| 3840 × 2160, tout l'écran change | 64 à 68 | 15 à 16 |
| 3840 × 2160, une zone de 256 × 24 | 1,1 à 1,5 | 0,9 à 1,2 |
| 1360 × 768, tout l'écran change | 9,7 à 10,1 | 2,8 à 2,9 |
| 1360 × 768, une zone de 256 × 24 | 1,0 à 1,1 | 0,8 |

Le gain est grand quand beaucoup change, faible pour une petite zone. En
3840 × 2160, partager une surface plein écran prend 17 à 21 ms, rendre ses tampons
8 à 9 (26 au pire). Avec la relecture, montrer coûte 2 ms de plus en 1360 × 768 et
10 en 3840 × 2160, des deux côtés.

- **Surfaces partagées** (`OP_SHARE`) : le client reçoit deux tampons dans une
  mémoire de la carte et y peint. Il dit les zones repeintes (`OP_DAMAGE`,
  répondu aussitôt) ; la carte les copie elle-même dans l'image privée de la
  surface au début de l'image suivante, et ne dessine que celle-ci. Les zones
  sont jugées dans `opaled`, puis encore par la carte ; 64 en attente et 16
  surfaces partagées au plus. Refusé, ou service plus ancien : la copie.
- **Rendre et redemander** (`OP_UNSHARE`) : une surface recouverte rend ses
  tampons, son image reste. En 3840 × 2160 **une seule surface plein écran est
  partagée à la fois** : la séance en tient 192 Mio, dont un peu plus de 158 dans
  ce cas. Les autres passent par la copie, sans erreur.
- **Jamais partagées** : les surfaces du système, et celles créées avec `PROTEGEE`.
  C'est au bureau de le dire : `opaled` ne sait pas ce que montre une fenêtre.
- **Reprise** : oubli, « tout oublier », tampons rendus, fin de séance. Le noyau
  l'ôte à tous et le confirme, la carte efface, puis détruit. Pas confirmée, la
  carte est tenue pour perdue et la séance finit.
- **Survivre à la reprise** (`opale_memoire::Pretee`) : y écrire après est une faute
  de page. La seule routine qui y peint se la fait rendre par le noyau
  (`thread_set_fault_handler`) et dit `Refus::Reprise`. Elle vérifie que la faute
  vient d'elle **et** qu'elle est dans la projection prêtée ; toute autre, des
  pixels du bureau absents par exemple, arrête le processus. Le noyau en dit
  l'adresse si la page manque ; une écriture refusée sur une page lisible arrête
  le processus sans la dire.
- **Le client reçoit lire, écrire et projeter**, pas le droit de confier plus loin.
- **Le modèle du client** (`silex/presente/src/partage.rs`) : l'issue est jugée au
  mot près d'après la surface demandée (`image::partagee`), la poignée fermée
  même sur un refus, la projection faite et retirée en boucle, sa plage mise de
  côté si le noyau ne confirme pas le retrait.
- **Fermer efface** : `OP_CLOSE` fait d'abord ce que fait « tout oublier », et ne
  répond `OK` que si tout est effacé. Une séance muette, remplacée ou dont le
  moteur meurt ne l'est toujours pas.
- **Oublier efface toujours** : une surface oubliée ou remplacée pendant une image
  était détruite sans être recouverte. Elle l'est maintenant à la fin de l'image,
  avec sa mémoire partagée, avant d'être détruite. De même pour les tampons rendus
  (`OP_UNSHARE`), détruits jusqu'ici même si leur effacement était refusé. Tant que
  la carte refuse de recouvrir, rien n'est détruit et elle ne sert plus.
- **Des zéros visibles avant d'être prêtés** : une barrière vers l'hôte suit
  l'effacement d'une mémoire partagée. Un prêt auquel le pilote ne répond pas
  perd la carte, au lieu de passer pour un refus.
- **Essais neufs** : `silex/essais/partage.py` (`OPALE_ESSAI=mort`), un client
  hostile puis la mort du moteur pendant qu'il peint ; la faute rattrapée jouée
  aussi sur l'hôte, par un vrai signal, tous registres brouillés.
- **Mesurer sans l'hôte** : `egl-headless`, l'affichage du banc, relit tout l'écran à
  chaque image (2 ms en 1360 × 768, 10 ms en 3840 × 2160). `mesure.py` garde
  ce mode, où il juge trois images (après la copie, après le partage, après des
  tampons redemandés et repeints d'une couleur neuve), et gagne
  `MESURE_SANS_RELECTURE=1`, où il n'en juge aucune ; il dit lequel a servi. Les
  chiffres des versions d'avant sont **avec** relecture. La médiane d'une série
  paire est la plus haute des deux mesures centrales.

## 0.13.3 — 2026-12-26 · « Copier sans attendre »

Sujet sensible (mémoire partagée avec la carte, tailles venues du bureau). Rien
ne change pour le bureau ni dans le protocole. À prendre avec Quartz 0.41.1 et
Basalte 0.39.0 ; sous QEMU, il faut `+invtsc` pour que ce noyau tienne ses
échéances fines.

Ordres de grandeur, sous QEMU avec Venus, sur une machine occupée, un à trois
tours ; pas des seuils. Médianes, en millisecondes :

| | 0.13.2, Basalte 0.38.1 | 0.13.2, Basalte 0.39.0 | 0.13.3, Basalte 0.39.0 |
|---|---|---|---|
| copier 1 Mio, 1360 × 768 | 24 à 39 | 11 | 1,8 à 3,0 |
| copier 32 Mio, 3840 × 2160 | non mesuré | 545 | 52 |
| copier une zone de 256 × 24, 1360 × 768 | 6,6 à 16 | 3,1 | 0,8 à 1,0 |
| redessiner cette zone | 10 à 20 | 2,3 | 0,4 |
| redessiner tout l'écran, 3840 × 2160 | non mesuré | 8,9 | 8,6 |

- **Écriture directe dans la mémoire de la carte** (`Fenetre::verser`) : par mots
  de huit octets et sans passer par les caches, au lieu d'octet par octet puis
  d'une chasse de chaque ligne.
- **Pixels convertis par blocs**, et non par un appel de copie pour chacun.
- **Trois allers-retours avec l'hôte par copie au lieu de cinq** : remettre la
  barrière avec le début de l'enregistrement, la lire avec la soumission. Seules
  des commandes qui restent valides si la précédente est refusée sont groupées ;
  chaque résultat est jugé, et un refus laisse la carte utilisable comme avant.
  Un périphérique perdu, dit par l'une ou l'autre, l'emporte sur tout refus.
- **L'attente de la carte commence par 20 µs**, doublées jusqu'à 1,5 ms, au lieu
  de 1,5 ms d'emblée. L'échéance d'une opération ne change pas.
- Essais neufs : bornes, alignements et longueurs de l'écriture directe,
  largeurs, pas et décalages d'une copie, refus de chaque commande d'un groupe,
  réponse manquante d'un groupe, nombre d'allers-retours.
- La barrière de la carte reste levée entre deux travaux : l'essai qui bloque
  l'hôte (`OPALE_ESSAI=bloque`) la remet donc lui-même, et dit si c'est fait.
- Banc de mesure `silex/essais/mesure.py`, construction `OPALE_ESSAI=mesure` ;
  absent de la construction livrée. Il refuse de mesurer si le noyau ne tient
  pas d'échéances fines ; ses deux binaires portent une marque d'essai, qu'une
  clé ne doit pas contenir.

## 0.13.2 — 2026-12-26 · « Un clone neuf suffit »

Aucun changement de comportement. La 0.13.1, poussée mais non étiquetée (sa CI
était rouge), est reprise ici : lire son entrée ci-dessous.

- **`check.sh` rapporte Quartz et Basalte avant tout `cargo` dans `silex/`**
  (`outils/quartz.sh`, puis `outils/arbres.sh`). Le contrôle du format venait
  avant, et lisait des manifestes absents d'un clone neuf. La révision de Basalte
  reste celle que Quartz épingle ; Opale ne la répète pas.

## 0.13.1 — 2026-12-26 · « Ce qui est prêté se reprend »

Sujet sensible (mémoire partagée, mort du service). À prendre avec Quartz 0.41.0
et Basalte 0.38.1 : ce pilote ne confie rien à une Opale plus ancienne.

- **`opaled` accepte qu'on lui reprenne une mémoire** (`ACCESS_REVOCABLE`) : celles
  du pilote, qui l'exige, et celle qu'un client lui prête.
- **Reprise sous lui, il meurt d'y toucher**, et `init` le dit : rien ne prévient la
  faute, ne l'attrape ni ne recommence. Ces accès sont écrits en assembleur : en
  Rust, lire une page absente est un comportement indéfini.
- **Reprise sans qu'il y touche, elle est oubliée** : sa poignée déjà morte ne
  compte plus comme une fermeture refusée, qui interdisait pour toujours de dire
  « oublié » et finissait par tuer le service. Le journal dit
  la poignée morte, sans en deviner la cause.
- **Un témoin de vie repris vaut la mort de son client** : la séance se ferme
  (règle de Quartz 0.41.0).
- **Opale ne se construit plus que contre ses épingles** : `silex/` prend Quartz et
  Basalte dans `target/quartz`, où `outils/quartz.sh` les rapporte ; le lien
  `silex/quartz` et `silex/lier.sh`, qui permettaient un arbre voisin,
  n'existent plus, et `outils/arbres.sh` refuse toute dépendance hors du dépôt.
- Essai `silex/essais/reprise.py`, sur le banc de Quartz.

## 0.13.0 — 2026-12-26 · « La scène confiée »

Sujet sensible (mémoire prêtée par un client, contenu effacé au verrouillage,
ce que l'écran montre). `opaled` ne dessine plus un bureau d'essai : il reçoit
la scène et les surfaces de qui tient l'écran.

- **Surfaces** (`OP_SURFACE`, `OP_UPDATE`, `OP_FORGET`) : le client copie les
  zones changées dans une mémoire de transfert (`OP_TRANSFER`), projetée en
  lecture seule ; Opale copie d'abord, juge ensuite.
- **Scène** (`OP_SCENE`) : remplacée d'un bloc ou refusée entière, avec le rang
  de la couche fautive. Une couche du système reste devant ; une couche ne
  cite que les surfaces de son propriétaire.
- **Tout oublier** (`OP_WIPE`), sans fermer la séance : une seule fonction
  (`Coffre::oublier`) parcourt tout ce qui peut porter un pixel confié —
  sorties, mémoire de transfert, surfaces, écran, relais, échange, commandes de
  l'anneau — et ne dit « fait » que si chaque chose l'est ; sinon l'issue nomme
  ce qui reste et la séance finit. Une projection non retirée, ou une poignée
  de client non fermée, fait mourir le service.
- **Le tas d'`opaled` s'efface en rendant** (`opale-memoire`) : aucune copie de
  passage n'y survit. Une surface oubliée est recouverte avant d'être détruite,
  une surface neuve est transparente.
- **Budget** calculé pour l'écran et annoncé à l'ouverture : exactement ce qui
  peut servir.
- **Copie surveillée** : une zone longue à copier s'arrête entre deux bandes
  passé trois secondes, ou si son client meurt, et finit la séance ; la bande
  commencée va à son terme.
- **Refus** : tout ce qui se juge sans lire la mémoire prêtée ni demander à la
  carte est refusé aussitôt, et l'issue d'avant se relit encore. Des octets
  joints à une demande la font refuser.
- `opale-banc oubli` : l'oubli relu sur la carte, avant tout autre dessin.
- **Rien de neuf** : `OP_DRAW` le dit et ne prend aucune sortie.
- **Une issue se relit** jusqu'à la demande suivante ; un refus dit son motif.
- **Générations épuisées** : la séance ferme au lieu de recommencer à 1.
- Le bureau d'essai passe du côté du client (`dictee`), par le même protocole.
- **Quota d'`opaled`** : 48 Mio, calcul dans le README.
- Quartz 0.40.2 épinglé.

## 0.12.4 — 2026-12-26 · « Un clone suffit »

Aucun changement de comportement.

- **Construction depuis un clone neuf** : `quartz.rev` et `dependances.toml`
  épinglent Quartz, et Basalte par lui ; `outils/quartz.sh` les rapporte. La
  porte et la CI construisent désormais aussi `opaled` et le présentateur.
- **Porte** : dépendances git vérifiées par l'outil de Grès, rien de personnel
  dans les fichiers suivis, verrou de `silex/` respecté (`--locked`).
- **Provenance** : `vn_ring.h`, en-tête du harnais de référence, vient de
  venus-protocol (MIT) ; c'est écrit.
- **README** : ce qu'Opale fait et ses limites d'abord ; les relectures passent
  dans `docs/relectures.md`.

## 0.12.3 — 2026-12-26 · « Un refus ne prend rien »

Sujet sensible (ce que l'écran montre, mémoire partagée). Suites de la
relecture de la 0.12.2. Demande le pilote de Quartz de la même passe.

- **Demande refusée faute de sortie** : elle ne change plus aucun état. Une
  image va dans n'importe quelle sortie libre ; rendre la plus récente suffit,
  même si l'autre est encore lue.
- **Contexte de la carte rendu entre deux séances** : « au revoir » (`OP_BYE`)
  ferme la session sans en rouvrir une vide.
- **Attente au repos** : une heure au bout des nombres ne donne plus une
  attente sans fin.

## 0.12.2 — 2026-12-26 · « Rien n'attend sans fin »

Sujet sensible (ce que l'écran montre, mémoire partagée). Suites de la
relecture de la 0.12.1. Demande le pilote de Quartz de la même passe.

- **Horloge en panne** : elle ne suspend plus la surveillance du témoin de
  vie. La séance se ferme, puis `opaled` finit pour être relancé. Plus aucune
  réception sans échéance, au repos non plus.
- **Propriétaire vivant mais muet** : sa séance est fermée après trente
  secondes, sans attendre une autre ouverture ; `OP_KEEP` garde celle d'un
  bureau immobile. Rupture du protocole provisoire : une séance n'est plus
  prenable par un autre.
- **Un acquittement ne rend que son image** : la précédente peut être encore
  lue. Les générations ne se comparent plus : leur rebouclage est sans effet.
- **Remise et restitution** : une sortie est remise au pilote après chaque
  image et reprise avant d'être réécrite.
- **Projection refusée en route** : la plage d'adresses est rendue.
- **Image sans changement** : composée quand même, d'un pixel ; une sortie ne
  porte plus deux générations.
- **Fenêtre du pilote** : `opaled` ne finit plus quand elle s'épuise, sa mort
  ne la rendant plus. Le décompte (`cloture::Usure`) et son échéance, qu'un
  flot de messages repoussait, sont retirés.

## 0.12.1 — 2026-12-25 · « Ce qui est ouvert se referme »

Sujet sensible (ce que l'écran montre, mémoire partagée). Suites d'une
relecture indépendante de la 0.12.0 : douze constats, douze corrigés.

- **Séance abandonnée** : elle est à qui l'a ouverte, avec un témoin de vie
  joint à `OP_OPEN` ; son propriétaire mort, elle est fermée dans la seconde ;
  après dix secondes de silence, un autre peut la remplacer (`garde`).
- **Fermeture confirmée** : `STATUS_OK` seulement après la réponse du pilote ;
  sans elle, `opaled` meurt et le pilote rend tout (`cloture`). L'image isolée
  rend aussi sa session.
- **Projections retirées jusqu'à la dernière page** : un retrait partiel est
  repris ; incertain, la plage ne ressert jamais. Les plages rendues
  resservent, et les sorties ne sont plus projetées (`projection`,
  `Pilote::export`).
- **Remise et restitution des sorties** : générations et acquittement dans
  `OP_DRAW` ; `CarteVulkan::output_ready` et `release_output` ; une sortie lue
  n'est pas réécrite. Offerte après sa première copie seulement.
- **Zones** : une image laissée n'efface plus ce qu'elle avait changé.
- **`open_outputs`** : budget jugé avant toute création ; après un refus en
  route, plus d'autre essai jusqu'à la fermeture.
- **Quota de flous** gardé aussi pour une image faite sans la scène.
- **Délais** : horloge en panne, échéance comprise, nombre de tours borné
  (`delai`).
- **Fenêtre du pilote** : `opaled` finit entre deux sessions quand elle est
  presque épuisée, pour être relancé.
- Bureau d'essai sur un écran très bas ; ombre d'une couche aux coordonnées
  extrêmes.
- Rupture du protocole provisoire : `OP_OPEN` et `OP_DRAW` (`image`). Le
  pilote de Quartz doit être celui de la même passe.

## 0.12.0 — 2026-12-25 · « Un verre vraiment dépoli »

- **Flou plus large** : le verre dépoli (`Material::Blur`) floute en trois
  tours au lieu d'un, les neuf points écartés de 1, 2 puis 4 pixels
  (`opale_rendu::PAS_DU_FLOU`) ; l'écart type passe de 1,4 à 6,5 pixels, un
  texte de fenêtre n'est plus lisible au travers. Les nuanceurs n'ont pas
  changé : le pas est une constante poussée (`Tirage::Flou::pas`). Aucune
  mémoire de carte de plus.
- Quotas inchangés : 2 verres par client, 8 par image.
- **Le bureau d'essai a son verre** : la fenêtre translucide floute ce
  qu'elle recouvre.
- Le banc de cadence déplace aussi une fenêtre en verre dépoli. Mesuré au
  calme : 2,66 ms par image sans effet, 2,78 avec l'ombre, 2,88 avec le
  verre (médianes, carte de l'hôte).

## 0.11.0 — 2026-12-25 · « Une ombre portée »

- **Ombre portée** (`Layer::shadow`, `Scene::set_shadow`, tirage `Ombre`,
  nuanceur `fragment-ombre`) : noire, dégradé de 16, 32 ou 64 pixels, tirée
  derrière la couche et seulement hors de son rectangle, pâlie avec elle.
  Aucune texture, aucune passe de plus, aucune mémoire de carte.
- **Exacte** : le nuanceur calcule les mêmes entiers que la carte
  logicielle, tolérance 0 ; la campagne au hasard joue des ombres et la
  composition de référence les calcule à part.
- **Zones abîmées** : poser, déplacer, pâlir, passer devant ou retirer une
  couche refait aussi ce que son ombre couvrait.
- L'ombre d'une application n'assombrit jamais une couche du système ni la
  bande de confiance.
- `MAX_DRAWS` passe de deux à six tirages par couche.
- Le bureau d'essai a ses ombres ; le banc de cadence déplace une fenêtre
  sans puis avec ombre.

## 0.10.0 — 2026-12-25 · « Un bureau, enfin »

- **Le bureau d'essai devient un bureau** (`opale-silex`, `bureau.rs`) : un
  fond, trois fenêtres de trois applications (deux opaques, une
  translucide ; une sort de l'écran), puis le système devant tout, dans
  l'ordre des couches de Jaspe 0.76.0 : panneau, et une invite par moments.
  Les identifiants viennent du registre, un client par fenêtre.
- **Six images**, chacune ne refaisant que ce qui a changé : une fenêtre
  translucide se déplace, une autre passe devant, une ligne change dans la
  troisième (7 146 pixels sur 1 024 000), l'invite paraît, une fenêtre pâlit
  et passe devant les autres, sous l'invite.
- **Jugées au pixel** contre la carte logicielle, sur la carte de l'hôte
  (`opale-banc bureau`) et sur l'écran de Silex (`gpu-opale-bureau`).

## 0.9.0 — 2026-12-25 · « L'écran sans le processeur »

- **Sorties de la carte** (`opale-vulkan`, `sorties.rs`) : la carte copie
  l'image finie dans des tampons linéaires exportés vers l'hôte, chacun ne
  recevant que les zones qui lui manquent (la sienne et celles qu'il a
  manquées). Deux sorties tournent. Aucun pixel ne passe par le processeur.
- **Séance** (`opale_silex::image` : ouvrir, dessiner, fermer ;
  `silex/opaled/src/seance.rs`) : la carte reste ouverte d'une image à
  l'autre, et chaque sortie est offerte au pilote graphique
  (`OP_BLOB_OFFER`). Le détenteur de l'écran la fait montrer
  (`OP_SHOW_BLOB`).
- **L'écran ne change qu'à une présentation** : le pilote de Quartz prend de
  l'image offerte une copie privée, faite par la carte. Ce qu'`opaled` écrit
  ensuite dans une sortie ne se voit pas.
- **`Bureau`** (`opale-silex`) : une scène d'essai de quatre images, une
  fenêtre qui se déplace, comparée au pixel à la carte logicielle par
  `opale-banc bureau` et par le scénario `gpu-opale-bureau` de Quartz.
- `opale_scene::gather` est publique (les sorties tiennent leur retard avec
  la même règle que la scène) ; `Scene::repaint` refait tout l'écran.
- Un tampon que l'hôte annonce plus petit que demandé est refusé, et c'est
  essayé.

## 0.8.1 — 2026-12-25 · « La commande qui attend »

- **Binaires d'essai** (`OPALE_ESSAI=bloque silex/construire.sh`) pour les
  scénarios `gpu-opale-bloque` et `gpu-opale-retenu` du banc de Quartz :
  son image rendue, `opaled` soumet hors de l'anneau une vraie attente
  Venus (`vkWaitForFences`, trois secondes) puis demande un blob ;
  `opale-presente` présente l'écran sans relâche et dit l'appel le plus
  lent. Les deux portent la marque `QUARTZ-TEST-BUILD`. Les binaires livrés
  ne changent pas.
- **Mesuré** : l'attente retient QEMU entier trois secondes à la création
  de blob suivante, et tuait le pilote graphique ; corrigé dans Quartz.
- **Contrat écrit** (`Pilote::submit`, README) : rien de ce qui attend ne
  se soumet hors de l'anneau ; une session range une fois la fenêtre.

## 0.8.0 — 2026-12-24 · « La première image »

Opale rend une image sur Silex, par le chemin complet : service de Silex,
pilote graphique de Quartz, virtio-gpu, Venus, carte de l'hôte.

- **`opale-silex`** (nouvelle crate, `no_std`, sans `unsafe`) : `porteur`,
  le `Transport` au-dessus du pilote graphique (trait `Pilote` : créer un
  blob, soumettre 256 octets, l'heure, une pause) — l'anneau de Venus et la
  zone de réponse sont deux blobs partagés avec l'hôte, seule la
  déclaration de l'anneau passe hors de l'anneau ; `premiere`, la première
  image (une surface au milieu d'un fond uni) et sa référence calculée ;
  `image`, le protocole **provisoire** par lequel le détenteur de l'écran
  demande l'image dans une mémoire qu'il confie.
- **`silex/opaled`** : le service de rendu. Client de
  `quartz_wire::accel` version 2 (bonjour avec témoin de vie, issues
  redemandées, blobs dont la poignée est jugée : taille exacte, droits) ;
  il n'a pas l'écran. Mémoire partagée par mots atomiques et octets
  volatils, caches chassés pour la mémoire de la carte (`partage.rs`, le
  seul `unsafe`).
- **`silex/opale-presente`** : programme d'essai qui tient l'écran par le
  chemin 2D, demande l'image, la présente ; sans accélération, il compose
  la même image par la carte logicielle.
- **`opale-banc premiere`** : la même image rendue par la carte de l'hôte,
  comparée à la référence calculée, écrite en PPM : la référence de la
  capture de Silex.
- **Prouvé** sous QEMU avec Venus (scénarios `gpu-opale` et
  `gpu-opale-sans` du banc de Quartz) : écran de Silex identique au pixel
  à la référence, avec et sans accélération ; environ 180 commandes Venus.
- **Non prouvé** : balayage d'un blob, barrières, cadence, scène de
  Jaspe, IOMMU, matériel réel (README, « La première image sur Silex »).
- Porte : `unsafe` de `silex/` cantonné, format, clippy et construction
  quand le lien vers Quartz est posé ; `--carte` joue `premiere`.
- TDD : les essais du porteur et du protocole ont précédé les services ;
  les services eux-mêmes n'ont que les scénarios du banc, écrits avec eux
  et verts au premier passage (aucun rouge vu sur eux).

## 0.7.3 — 2026-12-24 · « Le verre qui hérite »

Suite de la relecture de `e3e60e7..e0e009f` (N1 à N4 et M3 fermés ; un
constat moyen introduit par la 0.7.2, quatre mineurs) : tout est traité.
Rupture d'interface : `Registre` n'est plus `Clone`.

- **R1, flou hérité sans dégât** (régression de la 0.7.2) : poser un aplat
  opaque sur un verre le sort du compte des flous ; le verre qui prend sa
  part (le suivant du même client, ou le neuvième) est désormais refait —
  `Scene::push` relève les verres floutés avant de placer la couche, puis
  abîme ceux qui changent. Les autres appels qui changent l'ordre,
  l'opacité, la zone, le contenu ou le matériau d'une couche, et la bande
  de confiance, le faisaient déjà (revus un à un). La campagne au hasard
  pose maintenant des aplats opaques sur les verres et concentre les verres
  sur deux clients : elle voit ce défaut à elle seule.
- **Échéance d'image** : seul le temps passé à attendre l'hôte est compté
  (durée de chaque échange, pauses de la barrière) ; une image fermée sans
  être remise, puis reprise plus tard, ne perd plus la carte.
- **Part de flou par `ClientId`** : limite écrite (quatre identités
  prennent les huit flous ; au service de borner les identités par
  application, OJ-9).
- **« Seule fabrique »** : texte corrigé — un identifiant d'application ne
  sort que d'un registre, mais rien n'empêche un second registre ; le
  service n'en tient qu'un, il n'est plus clonable.
- **Essais** : fermeture avec une image ouverte ; `ForeignLayer` jugé à la
  pose seulement (la branche inatteignable d'`update` est retirée).
- Essais vus rouges avant les correctifs de R1 et de l'échéance ; mutants
  des gardes touchées tous tués.

## 0.7.2 — 2026-12-24 · « La seule fabrique »

Suite de la seconde relecture indépendante (`e3e60e7` : 4 constats moyens,
7 mineurs, aucun grave) : tout est traité. Ruptures d'interface :
`SurfaceId` et `LayerId` n'ont plus de champ ni de constructeur public pour
les applications (`raw()`, `::system(rang)`, registre) ; `Registre::new`
prend des `Bornes`, `leave` rend un `Depart`, `system` rend un `Result` ;
`SceneError::ForeignLayer` ; `FENCE_DEADLINE_MICROS` devient
`OPERATION_DEADLINE_MICROS`, avec `OPEN_DEADLINE_MICROS`.

- **N1, compatibilité des passes** (régression du correctif de M1) : la
  dépendance `EXTERNAL → 0` est déclarée sur la passe d'effacement comme
  sur la passe `LOAD` ; elles redeviennent compatibles entre elles, donc
  avec les tampons d'image et les pipelines créés pour l'une ou l'autre.
  L'hôte docile juge la compatibilité au début de passe et à la liaison
  d'un pipeline.
- **N2, dégât perdu** : un dégât contenu dans une zone déjà abîmée, marqué
  entre `frame` et `done`, n'est plus effacé par `done` ; la bande de
  confiance et l'invite posées à ce moment sont dessinées.
- **N3, périphérique perdu** : `VK_ERROR_DEVICE_LOST` perd la carte
  (`lost()`), d'une réponse comme de la lecture de la barrière.
- **N4, à qui sont les couches** : le registre traduit, borne et rend aussi
  les couches (`open_layer`, `layer`, `close_layer`, `system_layer`) ; un
  identifiant de couche porte son client. Le registre devient la **seule
  fabrique** des identifiants d'application : une scène ne se construit
  qu'à travers lui. `Scene` refuse une couche dont la marque contredit
  l'identifiant.
- **M3, échéances** : une échéance par opération entière (image,
  téléversement, mise à jour, oubli, relecture, remise en ordre, fermeture :
  2 s ; ouverture : 10 s), lue après chaque échange ; le trait `Transport`
  demande au porteur de borner chaque échange ; le banc passe de 60 s à 5 s
  par commande.
- **Mineurs** : réserve d'octets du système non nulle d'office (un huitième
  de ce que l'ouverture laisse, les deux cartes) ; l'ancienne surface
  gardée si son remplacement échoue où que ce soit ; 2 verres floutés par
  client, et un verre sous un aplat opaque ne compte plus ;
  `Registre::system` s'épuise au lieu de rendre deux fois le rang 0 ;
  commentaires recollés ; limite du jugement de l'hôte docile écrite.
- **Couche de validation Vulkan** : `opale-banc tout` joué une fois sous
  `VK_LAYER_KHRONOS_validation` (copie 1.3.284 trouvée sur la machine, sans
  rien installer) : réussi, trois sortes d'erreurs de liaison de mémoire,
  toutes dues à l'export que le serveur ajoute lui-même ; la 0.7.1 en
  témoin montre en plus l'erreur de N1. Détail et limites au README.
- Essais vus rouges avant chaque correctif, sauf la garde `ForeignLayer`,
  la fermeture et l'oubli bornés (écrits avec le code, validés par
  mutation) ; mutants des nouvelles gardes tous tués, un équivalent dit
  (l'ouverture d'échéance dans `finish`, toujours précédée d'une autre).

## 0.7.1 — 2026-12-24 · « Ce que la relecture a trouvé »

Suite de la relecture indépendante de `c2db00d..252b343` (8 constats
moyens, 10 mineurs, aucun grave) : tout est traité. Ruptures d'interface :
`CarteError::Lost`, `Cause::Lost`, `Transport::now`, `SceneError::ForeignSurface`
et `OutOfScreen`, part des couches et des surfaces réservée au système.

- **M1, synchronisation des passes** : la passe qui garde l'image (`LOAD`)
  déclare sa dépendance `EXTERNAL → 0` (écriture de cible → lecture et
  écriture) ; sans elle, deux passes sur des zones qui se recouvrent et le
  retour du flou étaient non définis pour Vulkan. Références de la
  spécification au README. L'hôte d'essai docile juge désormais la
  synchronisation (9 essais vus rouges avant le correctif).
- **M2, M3, M5, carte perdue** : une commande restée sans réponse lisible
  (délai, réponse refusée, attente de barrière dépassée) perd la carte —
  plus aucune commande ne part, ni réenregistrement, ni destruction, ni
  fermeture ; `fault()` garde la cause première, les appels suivants
  rendent `Lost`. L'attente de la barrière a une échéance à l'horloge du
  transport (`FENCE_DEADLINE_MICROS`, 2 s) et compte ses pauses. `forget`
  ne détruit plus une image que le travail en cours emploie : elle est
  rendue après. Un refus de l'hôte (`VkResult`) reste récupérable.
- **M4, hôte hostile** : les pannes sont armées sur l'hôte docile à chaque
  rang — chaque appel de l'ouverture (sans réponse, exécuté ou non ; refus),
  réponse abîmée à chaque rang de la vie d'une carte.
- **M6, part du système** : 8 couches sur 64, 8 surfaces de carte sur 64 et
  une réserve d'octets (`set_system_reserve`) hors d'atteinte des
  applications ; règle commune aux deux cartes (`opale_rendu::seat`,
  `room`).
- **M7** : au plus 8 verres floutés par image (`MAX_BLURS`) ; les suivants
  sont tirés sans flou ; un verre qui gagne ou perd son flou est refait.
- **M8, confiance** : surfaces du système dans une moitié réservée des
  identifiants (`SurfaceId::system`), jamais montrées par une couche
  d'application ni l'inverse ; registre des surfaces par client
  (`opale_scene::registre`) ; **bande de confiance**
  (`Scene::set_trust_band`) où rien d'une application n'est jamais tiré.
  Conception écrite au README et dans la demande OJ-8 à Jaspe, limites
  comprises.
- **Mineurs** : relais compté au dernier contrôle du budget ; barrières de
  relecture (cible → `TRANSFER_READ`, tampon → `HOST_READ`) ;
  `vkEndCommandBuffer` refusé clôt l'enregistrement ; ouverture qui échoue
  documentée ; remplacement refusé pour le budget garde l'ancienne surface ;
  `Scene::done` ne perd plus un dégât marqué après `frame` ; phrases
  fausses du README corrigées ; contrat d'ordre de `Shared` écrit ;
  dimensionnement du budget à 3840 × 2400 dit ; essai creux retiré.
- **Mesure refaite après les barrières** : sans purge des caches du
  processeur, 4 séries sur 4 de la composition échouent encore dès la
  première scène ; les demandes OQ-7 et OB-5 tiennent. Variable
  `OPALE_SANS_PURGE=1` du banc pour rejouer l'expérience.
- **Lu en plus** (générateur, source engendré, corps du banc), et corrigé :
  le triangle du banc bornait son attente par un compte d'essais et
  relisait sans barrière vers l'hôte ; deux soustractions sur des mots de
  l'hôte pouvaient déborder ; `composition 0` disait « réussi » ; une
  réponse annonçant des entrées sans en porter était admise pour qui les
  attendait, comme un tableau de poignées plus court que demandé (refusés ;
  `genere.rs` régénéré).
- **Licences** : `LICENCES-TIERCES.md`, engendré par `outils/licences.sh`
  depuis `Cargo.lock`, tenu à jour par la porte. Avis d'origine ajouté à
  `vn_cs.h` du harnais.
- **Bout en bout hors CI** : pas de mode sans carte ; dit au README, avec
  la raison.

## 0.7.0 — 2026-12-24 · « La cadence »

Septième jalon : ne recomposer que ce qui est abîmé, et mesurer ce que
coûte une image sur la carte.

- **Planificateur** (`Scene::frame`) : deux zones abîmées dont le rectangle
  englobant ne coûte pas plus de pixels qu'elles deux sont fondues, jusqu'à
  point fixe, avec l'élargissement aux verres ; des zones éloignées restent
  deux passes.
- **Occultation** : dans une passe, rien n'est tiré sous un aplat opaque
  qui recouvre toute la zone, ni le flou de cet aplat. Une surface n'est
  jamais tenue pour opaque.
- **Banc** : `opale-banc cadence` — bureau de 1280 × 800, trois régimes de
  200 images (pointeur, carré de fenêtre, écran entier), durée par image
  (minimum, médiane, 95e centile, maximum), pixels et commandes par image,
  charge moyenne de la machine lue avant et après ; écran final de chaque
  régime identique au pixel à la carte logicielle ; une image au repos ne
  coûte aucune commande. `tout` le joue aussi.
- Mesure du jour (charge moyenne 12,9) : médianes de 2,3 ms (pointeur),
  4,6 ms (fenêtre) et 3,5 ms (écran entier). La durée ne suit pas le nombre
  de pixels : le transport du banc domine. Une seconde mesure donne pour
  l'écran entier 7,6 ms de médiane et un maximum de 20,3 ms : la dispersion
  est forte, aucun pire cas n'est garanti. Dit au README.
- Essais écrits avant le code et vus rouges (5 sur 8 de
  `tests/cadence.rs`) ; 9 mutants, un survivant, un essai de plus. L'essai
  de sûreté de la carte logicielle compte 6 appels par image au lieu de 8 :
  ses trois zones ne font plus qu'une passe.

## 0.6.0 — 2026-12-24 · « Le verre dépoli »

Sixième jalon, le premier effet : transparence par couche, puis flou
gaussien séparable en deux passes, avec une référence logicielle. Sur la
carte de la machine, la tolérance reste 0.

- **Scène** : `Material::Blur` sur une couche d'application
  (`Scene::set_material`, refusé pour une couche du système) ; le tirage
  `Source::Blur` précède le contenu de la couche. Une zone abîmée qui
  touche un verre visible est élargie à tout son rectangle, et les zones
  qui partagent un verre sont fondues : un verre est toujours entier dans
  une seule passe.
- **Trait `Carte`** : tirage `Flou { dst }`, défini au pixel — neuf points
  (`FLOU` : 1 8 28 56 69 56 28 8 1 sur 255), lignes puis colonnes, chaque
  passe arrondie au plus proche, bords du rectangle prolongés.
  `MAX_DRAWS` passe à deux tirages par couche.
- **Carte logicielle** : le flou en entiers, jugé contre un témoin écrit à
  part (60 écrans au hasard), sur un pixel isolé, une couleur unie, et un
  rectangle entouré de rouge qui doit rester noir.
- **Nuanceurs** : `fragment-flou-lignes` et `fragment-flou-colonnes` (96
  nœuds, engendrés par une fonction constante), relus par `naga` comme les
  autres ; l'interprète d'essai les compare à la somme entière et mesure
  l'erreur des flottants avant l'arrondi.
- **`opale-vulkan`** : image relais (au budget), ses descripteurs et ceux
  de l'écran, deux pipelines sans mélange, barrières entre les passes.
  L'hôte docile apprend à refuser un tirage qui lit l'image qu'il écrit ou
  une image écrite sans barrière ; un échec à chaque rang d'une image à
  flou ne laisse rien d'ouvert.
- **Campagne** (`opale-essai`) : une couche d'application sur cinq est un
  verre, le matériau change au hasard, la référence floute par un témoin
  écrit à part ; le bilan compte flous, pixels floutés et tirages
  translucides, et l'essai exige qu'il y en ait.
- **Banc** : `composition` joue ces mêmes scènes sur la carte ; écart 0,
  flous et transparences compris. Contrôle : en laissant le flou lire un
  texel hors de son rectangle, la première scène échoue.
- Essais écrits avant le code ; vus rouges : les quatre essais du flou
  face à l'hôte docile. Les autres ont été validés par mutation (scène,
  nuanceurs, carte Vulkan : 4 mutants survivants, 2 essais ajoutés, un
  mutant équivalent).

## 0.5.0 — 2026-12-24 · « La scène sur la carte »

Cinquième jalon : la scène et le planificateur composent sur la carte de la
machine, et l'image est celle de la référence, au pixel.

- **`opale-vulkan`** (nouvelle crate, `no_std` avec `alloc`, sans
  `unsafe`) : `CarteVulkan`, le trait `Carte` réalisé par des commandes
  Venus au-dessus d'un `Transport`. Écran gardé d'une image à l'autre,
  une image par surface, téléversement entier ou par zone, échantillonneur
  au plus proche, quatre pipelines (fond, `Aplat`, `Couche`, `Couche` d'une
  couche du système : sans mélange, masque rouge-vert-bleu), budget de
  mémoire compté comme l'hôte l'annonce, côté maximal de la carte, objets
  détruits un à un à la fermeture.
- **Après un échec** : la carte tient l'état de l'hôte d'après ses seules
  réponses, ne commence rien tant qu'il n'est pas remis en ordre
  (`abandon`, rejoué d'elle-même), détruit ce qu'une création arrêtée en
  route a laissé, et ne garde jamais une surface dont les pixels ne sont pas
  arrivés.
- **`opale_venus::session`** (constat M5 de la relecture) : la zone de
  réponse, les délais, les réveils de l'hôte et les identifiants d'objets
  quittent le banc pour `opale-venus`, sans `std`. Horloge injectée ;
  chaque attente bornée par l'horloge **et** par les pauses demandées. Le
  banc n'est plus que le porteur.
- **Défaut corrigé** (trouvé par un essai écrit avant le code) : devant un
  anneau plein et un hôte endormi, la session attendait sans le réveiller,
  jusqu'au délai.
- **Défaut corrigé** (trouvé par l'hôte d'essai docile) : une image dont la
  création s'arrêtait en route n'était jamais détruite.
- **Banc** : `opale-banc composition [scènes]`, `anneau`, `tout` ;
  `./check.sh --carte` joue tout.
- **Prouvé sur la carte de la machine** (carte intégrée, Mesa 26.3.2,
  virglrenderer 1.3.0) : 300 scènes de 60 pas, les graines de la carte
  logicielle, 41 747 700 pixels relus, **tolérance 0, écart 0** (constat M1
  de la relecture) ; sans l'arrondi du nuanceur, la deuxième scène diffère
  d'un niveau dès son cinquième pas. Anneau plein (cinq tours du tampon),
  refus de l'hôte et `head` menteur contre le serveur réel.
- **Constat** : une mémoire de carte projetée par son descripteur n'est pas
  cohérente d'elle-même sur cette carte (13 à 54 relectures fausses sur
  300) ; le banc chasse les caches du processeur autour de chaque accès
  (0 sur 300). À porter sur Silex : écrit dans les demandes à Quartz et à
  Basalte.
- **Essais sans carte**, joués par la CI : un hôte d'essai docile (réponses
  de référence, ordre des commandes jugé comme Vulkan le demande) ; échec du
  transport à chaque rang d'une image et d'un téléversement ; 21 essais de
  la session face à un hôte qui lit, tarde, dort, se tait, renonce ou ment.
- **Honnêteté** : les essais de la session et de la carte ont été écrits
  avant leur code, mais n'ont été vus rouges que par absence du code, sauf
  trois (anneau plein sans réveil, image jamais détruite, passe d'ouverture
  comptée). Ils ont donc été éprouvés par des défauts glissés à la main :
  33 défauts, 7 survivants, qui ont donné 7 essais de plus ; tous tués
  ensuite. Contrôle fait une fois, hors de la porte.
- **Non prouvé** : rien sur Silex ; une seule carte et un seul pilote ; pas
  d'effet, pas de présentation, pas de cadence.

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
- **Prouvé** sur l'hôte (Mesa 26.3.2, carte intégrée, virglrenderer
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

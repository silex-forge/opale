# Relectures indépendantes d'Opale

Ce que chaque relecture a trouvé, et ce qui en a été fait. Les plus récentes
sont dans `CHANGELOG.md`. « Ci-dessus » et « voir » renvoient au `README.md`.

## Relecture de la 0.4.0

Une relecture indépendante de la 0.4.0 a rendu huit constats moyens et
treize mineurs ; la 0.4.1 les traite, sauf M5 et la preuve sur carte de M1,
traités à la 0.5.0. Où chacun est traité :

| Constat | Suite |
|---|---|
| M1, carte de référence et carte réelle divergentes sur une couche translucide | le nuanceur arrondit son produit (`Floor`) ; prouvé sur la carte à la 0.5.0 : 300 scènes, tolérance 0 |
| M2, couche du système | toujours devant, tirée sans mélange, noir opaque là où elle n'a rien ; `raise` ne la dépasse pas |
| M3, image qui échoue | `Scene::frame` n'oublie rien, `Scene::done` après succès, `Carte::abandon` |
| M4, commandes sans preuve | liste blanche réduite aux 63 commandes employées, un flux par commande, une réponse de référence par décodeur, essais qui ferment la liste |
| M5, session dans le banc | traité à la 0.5.0 : `opale_venus::session` (zone de réponse, délais par horloge injectée, réveils, identifiants) ; le banc n'est plus que le porteur |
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

## Relecture de la 0.7.0

Une relecture indépendante de `c2db00d..252b343` a rendu huit constats
moyens et dix mineurs, aucun grave ; la 0.7.1 les traite tous.

| Constat | Suite |
|---|---|
| M1, aucune dépendance entre passes qui gardent la même image | `VkSubpassDependency` `EXTERNAL → 0` sur la passe `LOAD`, références de la spécification ci-dessus ; l'hôte docile refuse une passe sans elle (9 essais vus rouges) |
| M2, délai dépassé et état cru | carte perdue : plus aucune commande, jamais ; pannes « sans réponse » armées à chaque rang, exécutées ou non |
| M3, attente de barrière non bornée | échéance à l'horloge du transport (2 s) et pauses comptées ; essais à horloge qui avance, lente, figée |
| M4, hôte hostile arrêté à la première réponse | pannes armées sur l'hôte docile à chaque appel de l'ouverture et de la vie d'une carte |
| M5, `forget` détruit une texture en usage | image mise de côté, rendue après le travail ; l'hôte docile refuse la destruction d'une image en usage |
| M6, système privé de ses couches ou de ses pixels | 8 couches, 8 surfaces et une réserve d'octets hors d'atteinte des applications |
| M7, flous non bornés | 8 verres floutés par image, les suivants tirés sans flou |
| M8, imitation, propriété des surfaces | surfaces du système à part, registre par client, bande de confiance ; limites dites |
| 1, relais oublié au dernier contrôle | compté ; essai du tampon annoncé plus grand |
| 2, relecture sans barrières | barrières ajoutées, puis mesure refaite : le constat des relectures fausses demeure sans purge des caches (voir « Le banc ») |
| 3, `vkEndCommandBuffer` refusé | clôt l'enregistrement |
| 4, ouverture qui échoue | dit dans la documentation de `new` et ici |
| 5, remplacement refusé après destruction | la nouvelle image est sondée avant de retirer l'ancienne |
| 6, `Scene::done` efface tout | ne vide que si rien n'a été abîmé depuis `frame` |
| 7, phrases fausses | zones en croix, six pipelines, 16 384, documentation du flou à sa place |
| 8, contrat de `Shared` | ordre écrit : octets avant `tail`, `tail` avant la lecture de `status`, cohérence séquentielle |
| 9, écran 3840 × 2400 | arithmétique du budget et limites du téléversement dites ci-dessus |
| 10, essai creux | retiré ; la cause gardée est jugée face à l'hôte docile |
| ancien M8, bout en bout hors CI | pas de mode sans carte ; dit, avec la raison |

Ce que la relecture n'avait pas lu, lu depuis (générateur, source engendré,
corps du banc) : quatre défauts trouvés et corrigés — le triangle du banc
attendait sa barrière par un compte d'essais et relisait sans barrière vers
l'hôte ; deux soustractions du banc sur des mots écrits par l'hôte pouvaient
déborder ; `composition 0` disait « réussi » sans un pixel comparé ; et une
réponse qui annonce N entrées sans en porter aucune était admise même pour
qui les attendait (refusée désormais, comme un tableau de poignées plus
court que demandé).

## Relecture de la 0.7.1

Une seconde relecture indépendante (`e3e60e7`) a rendu quatre constats
moyens et sept mineurs, aucun grave ; la 0.7.2 les traite tous.

| Constat | Suite |
|---|---|
| N1, régression de M1 : passe d'effacement incompatible avec les tampons d'image | la dépendance `EXTERNAL → 0` est déclarée sur **les deux** passes (« Render Pass Compatibility » : les dépendances ne sont pas exceptées) ; l'hôte docile juge la compatibilité à `vkCmdBeginRenderPass` et à `vkCmdBindPipeline` ; confirmé par la couche de validation (erreur 00904 en 0.7.1, absente en 0.7.2) |
| N2, dégât dans une zone déjà abîmée perdu entre `frame` et `done` | tout dégât non vide compte, avant le test d'inclusion ; les deux cas du relecteur en essai (zone incluse ; bande de confiance et invite) |
| N3, `VK_ERROR_DEVICE_LOST` traité en refus | perd la carte, `lost()` vrai, plus aucune commande |
| N4, couches sans propriétaire, registre hors du chemin réel | `LayerId` et `SurfaceId` sans constructeur public hors système : un identifiant d'application ne sort que d'un registre ; couches traduites, bornées, rendues au départ ; `ForeignLayer` |
| M3 (reste), 2 s pour la barrière seule | échéance par opération entière, lue après chaque échange ; ouverture et fermeture comprises ; contrat de délai écrit au trait `Transport` ; pire cas dit |
| 1, réserve d'octets nulle par défaut | un huitième de ce que l'ouverture laisse, d'office, sur les deux cartes |
| 2, aucun délai demandé au porteur | écrit au trait ; banc à 5 s par commande |
| 3, remplacement qui échoue après la sonde | l'ancienne surface n'est retirée qu'une fois la nouvelle en place ; essai à chaque rang de refus |
| 4, flous : premier servi, verres cachés comptés | 2 par client, 8 en tout ; un verre sous un aplat opaque ne compte pas |
| 5, `Registre::system` sature | `Exhausted` ; surfaces et couches |
| 6, commentaires décollés | recollés (échéance, `texture`/`room`, hôte docile) |
| 7, l'hôte docile ne juge pas la compatibilité | il la juge ; l'ordre lecture → écriture reste hors de son jugement, c'est écrit |

## Relecture de la 0.7.2

La relecture de `e3e60e7..e0e009f` a fermé N1 à N4 et M3, et rendu un
constat moyen introduit par la 0.7.2 et quatre mineurs ; la 0.7.3 les
traite.

| Constat | Suite |
|---|---|
| R1, poser une couche donne le flou à un autre verre sans l'abîmer | `push` relève les verres floutés avant de placer la couche, puis refait ceux qui changent ; les autres chemins (retrait, changement, passage devant, bande de confiance) le faisaient déjà, revus un à un |
| 1, l'échéance d'image compte le temps de l'appelant | seul le temps passé à attendre l'hôte est compté |
| 2, part de flou par `ClientId` | limite écrite ici et dans OJ-9 : au service de borner les identités par application |
| 3, « seule fabrique » dit trop fort | texte corrigé ; `Registre` n'est plus clonable |
| 4, deux trous d'essai | fermeture avec une image ouverte essayée ; `ForeignLayer` jugé à la pose seulement, la branche inatteignable retirée |

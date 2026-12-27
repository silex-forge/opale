//! La carte Vulkan face à un hôte d'essai docile : il répond ce qu'un hôte
//! Venus répondrait (réponses de référence d'`opale-vk`, identifiants
//! redits), garde chaque commande, et juge leur ordre comme Vulkan le
//! demande (enregistrement, passe, soumission, barrière). Ce que la carte
//! **dessine** se juge sur une vraie carte, par le banc ; ici, ce qu'elle
//! **demande**.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use std::cell::RefCell;
use std::rc::Rc;

use opale_rendu::{Abime, Carte, CarteError, Partagee, RenduError, Tirage, render};
use opale_scene::{Content, Layer, LayerId, Material, Rect, Scene, SurfaceId};
use opale_vk::*;
use opale_vulkan::{CarteVulkan, Cause};

mod commun;
use commun::{Docile, Panne, word};

const STAGING: usize = 64 * 1024;
const BUDGET: u64 = 16 << 20;

fn open(host: &mut Docile) -> CarteVulkan<&mut Docile> {
    CarteVulkan::new(host, 32, 32, STAGING, BUDGET).unwrap()
}

fn layer(id: u32, rect: Rect, content: Content, system: bool) -> Layer {
    Layer {
        // L'identifiant est de la moitié que dit la marque.
        id: if system { LayerId::system(id) } else { lid(id) },
        rect,
        content,
        opacity: 255,
        system,
        material: Material::None,
        shadow: None,
    }
}

/// Une scène : un aplat d'application, une surface d'application, une
/// surface du système.
fn scene() -> Scene {
    let mut scene = Scene::new(32, 32, 0xFF10_2030);
    scene
        .push(layer(
            1,
            Rect::new(0, 0, 20, 20),
            Content::Fill(0x8040_0000),
            false,
        ))
        .unwrap();
    scene
        .push(layer(
            2,
            Rect::new(4, 4, 8, 8),
            Content::Surface(sid(1)),
            false,
        ))
        .unwrap();
    scene
        .push(layer(
            3,
            Rect::new(16, 16, 8, 8),
            Content::Surface(SurfaceId::system(2)),
            true,
        ))
        .unwrap();
    scene
}

/// Les mots (activation, masque) de l'état de mélange d'un pipeline : la
/// suite « ONE, ONE_MINUS_SRC_ALPHA, ADD, ONE, ONE_MINUS_SRC_ALPHA, ADD »
/// n'apparaît qu'une fois dans sa création.
fn blend_of(pipeline: &[u8]) -> (u32, u32) {
    let all: Vec<u32> = (0..pipeline.len() / 4).map(|i| word(pipeline, i)).collect();
    let at: Vec<usize> = (1..all.len() - 7)
        .filter(|i| all[*i..*i + 6] == [1, 7, 0, 1, 7, 0])
        .collect();
    assert_eq!(at.len(), 1);
    (all[at[0] - 1], all[at[0] + 6])
}

#[test]
fn the_card_opens_and_plays_a_frame_in_a_valid_order() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
    carte
        .upload(SurfaceId::system(2), 8, 8, &[0xFF00_00FF; 64])
        .unwrap();
    let mut scene = scene();
    let stats = render(&mut carte, &scene.frame()).unwrap();
    scene.done();
    assert_eq!((stats.passes, stats.draws, stats.skipped), (1, 3, 0));
    let pixels = carte.pixels().unwrap();
    assert_eq!(pixels.len(), 32 * 32);
    carte.close().unwrap();
    assert!(!host.recording && !host.in_pass && !host.running);
    // Trois passes (celles qui effacent l'écran et le relais du flou à
    // l'ouverture, celle de l'image), quatre tirages : le fond, puis les
    // trois couches.
    assert_eq!(
        host.of(VK_COMMAND_TYPE_vkCmdBeginRenderPass_EXT, 0).len(),
        3
    );
    assert_eq!(host.of(VK_COMMAND_TYPE_vkCmdDraw_EXT, 0).len(), 4);
    // Tout ce qui a été créé est détruit.
    for (made, destroyed) in [
        (
            VK_COMMAND_TYPE_vkCreateImage_EXT,
            VK_COMMAND_TYPE_vkDestroyImage_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkAllocateMemory_EXT,
            VK_COMMAND_TYPE_vkFreeMemory_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkCreateImageView_EXT,
            VK_COMMAND_TYPE_vkDestroyImageView_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT,
            VK_COMMAND_TYPE_vkDestroyPipeline_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkCreateShaderModule_EXT,
            VK_COMMAND_TYPE_vkDestroyShaderModule_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkCreateDevice_EXT,
            VK_COMMAND_TYPE_vkDestroyDevice_EXT,
        ),
        (
            VK_COMMAND_TYPE_vkCreateInstance_EXT,
            VK_COMMAND_TYPE_vkDestroyInstance_EXT,
        ),
    ] {
        assert_eq!(
            host.of(made, 0).len(),
            host.of(destroyed, 0).len(),
            "{made}"
        );
    }
}

#[test]
fn a_system_layer_is_drawn_without_blending_and_keeps_the_screen_opaque() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[0x8000_8000; 64]).unwrap();
    carte
        .upload(SurfaceId::system(2), 8, 8, &[0x4000_0040; 64])
        .unwrap();
    let scene = scene();
    render(&mut carte, &scene.frame()).unwrap();
    drop(carte);
    // Le pipeline lié pour chaque tirage, dans l'ordre : fond, aplat,
    // couche d'application, couche du système.
    let bound: Vec<u64> = host
        .of(VK_COMMAND_TYPE_vkCmdBindPipeline_EXT, 0)
        .iter()
        .map(|c| u64::from_le_bytes(c[c.len() - 8..].try_into().unwrap()))
        .collect();
    assert_eq!(bound.len(), 4);
    let blend: Vec<(u32, u32)> = bound
        .iter()
        .map(|handle| {
            let pipelines = host.of(VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT, 0);
            let made: Vec<&&[u8]> = pipelines
                .iter()
                .filter(|c| u64::from_le_bytes(c[c.len() - 8..].try_into().unwrap()) == *handle)
                .collect();
            assert_eq!(made.len(), 1);
            blend_of(made[0])
        })
        .collect();
    // (mélange, masque d'écriture) : le fond remplace tout ; l'aplat et la
    // couche d'application se mélangent ; la couche du système écrit ses
    // couleurs sans mélange et ne touche pas à l'alpha de l'écran.
    assert_eq!(blend, [(0, 0xF), (1, 0xF), (1, 0xF), (0, 0x7)]);
}

#[test]
fn updating_a_zone_copies_only_that_zone_and_keeps_the_image() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
    assert_eq!(
        carte.update(sid(9), Rect::new(0, 0, 1, 1), &[0]),
        Err(CarteError::UnknownSurface)
    );
    assert_eq!(
        carte.update(sid(1), Rect::new(6, 0, 3, 1), &[0; 3]),
        Err(CarteError::Bounds)
    );
    assert_eq!(
        carte.update(sid(1), Rect::new(-1, 0, 2, 1), &[0; 2]),
        Err(CarteError::Bounds)
    );
    assert_eq!(
        carte.update(sid(1), Rect::new(0, 0, 0, 1), &[]),
        Err(CarteError::Bounds)
    );
    assert_eq!(
        carte.update(sid(1), Rect::new(2, 3, 4, 2), &[0; 7]),
        Err(CarteError::Size)
    );
    let since = carte.transport().log.len();
    carte
        .update(sid(1), Rect::new(2, 3, 4, 2), &[0xFFFF_FFFF; 8])
        .unwrap();
    drop(carte);
    assert!(host.of(VK_COMMAND_TYPE_vkCreateImage_EXT, since).is_empty());
    let copies = host.of(VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT, since);
    assert_eq!(copies.len(), 1);
    // La région finit par le décalage (2, 3, 0) et l'étendue (4, 2, 1).
    let copy = copies[0];
    let end: Vec<u32> = (copy.len() / 4 - 6..copy.len() / 4)
        .map(|i| word(copy, i))
        .collect();
    assert_eq!(end, [2, 3, 0, 4, 2, 1]);
    // L'image garde ce qu'elle porte : la première barrière part de la
    // disposition de lecture (5), pas de « indéfinie » (0) qui jetterait tout.
    let barriers = host.of(VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT, since);
    assert_eq!(barriers.len(), 2);
    assert_eq!(layouts(barriers[0]), (5, 7));
    assert_eq!(layouts(barriers[1]), (7, 5));
}

#[test]
fn a_frame_that_fails_anywhere_is_abandoned_and_the_next_one_is_valid() {
    // Combien d'appels au transport coûte une image ?
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
    carte
        .upload(SurfaceId::system(2), 8, 8, &[0xFF00_00FF; 64])
        .unwrap();
    let scene = scene();
    render(&mut carte, &scene.frame()).unwrap();
    drop(carte);
    let draws = host.of(VK_COMMAND_TYPE_vkCmdDraw_EXT, 0).len();
    let mut failed = 0;
    for rank in 0..64 {
        // L'hôte juge l'ordre ; l'échec tombe au rang voulu de l'image.
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
        carte
            .upload(SurfaceId::system(2), 8, 8, &[0xFF00_00FF; 64])
            .unwrap();
        arm(&mut carte, rank);
        let first = render(&mut carte, &scene.frame());
        if carte.transport().failed == 1 {
            failed += 1;
            assert_eq!(
                first,
                Err(RenduError::Carte(CarteError::Device)),
                "rang {rank}"
            );
            assert!(carte.fault().is_some());
            assert!(
                !carte.lost(),
                "un refus de l'hôte n'est pas une carte perdue"
            );
        } else {
            first.unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        }
        // L'image suivante, la même (la scène n'a rien oublié), passe, et
        // l'hôte n'a vu aucune commande hors de son moment (il paniquerait).
        disarm(&mut carte);
        render(&mut carte, &scene.frame()).unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        carte
            .pixels()
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        carte
            .close()
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        assert!(
            !host.recording && !host.in_pass && !host.running,
            "rang {rank}"
        );
        assert!(host.of(VK_COMMAND_TYPE_vkCmdDraw_EXT, 0).len() >= draws);
    }
    // Chaque commande à résultat de l'image a été refusée une fois :
    // ouverture et clôture de l'enregistrement, soumission, lecture et
    // remise de la barrière.
    assert!((5..64).contains(&failed), "{failed} rangs d'échec");
}

/// Arme un refus de l'hôte (`VK_ERROR_OUT_OF_HOST_MEMORY`) à la première
/// commande à résultat venue à partir de ce rang : l'hôte a répondu, son
/// état est connu, la carte doit s'en remettre.
fn arm(carte: &mut CarteVulkan<&mut Docile>, rank: u32) {
    carte.transport().panne = Panne::Vk(-1);
    carte.transport().fail_at = Some(rank);
}

fn disarm(carte: &mut CarteVulkan<&mut Docile>) {
    carte.transport().fail_at = None;
}

/// Une image de la scène d'essai, avec un téléversement et une mise à jour :
/// ce que coûte la vie ordinaire de la carte.
fn life(carte: &mut CarteVulkan<&mut Docile>, scene: &Scene) -> Result<(), String> {
    carte
        .upload(sid(1), 8, 8, &[0xFF00_FF00; 64])
        .map_err(|e| format!("{e:?}"))?;
    render(carte, &scene.frame()).map_err(|e| format!("{e:?}"))?;
    carte
        .update(sid(1), Rect::new(1, 1, 2, 2), &[0xFF00_00FF; 4])
        .map_err(|e| format!("{e:?}"))?;
    render(carte, &scene.frame()).map_err(|e| format!("{e:?}"))?;
    carte.pixels().map_err(|e| format!("{e:?}"))?;
    Ok(())
}

#[test]
fn a_command_left_without_answer_loses_the_card_for_good() {
    let scene = scene();
    // Combien d'appels coûte cette vie ?
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    let opened = carte.transport().log.len();
    life(&mut carte, &scene).unwrap();
    let calls = u32::try_from(carte.transport().log.len() - opened).unwrap();
    drop(carte);
    assert!(calls > 60, "{calls} appels");
    // Deux pannes : rien n'est exécuté ; ou la commande **est exécutée** et
    // sa réponse se perd. Dans les deux cas la carte ne sait plus où en est
    // l'hôte : elle est perdue, et plus rien ne part — ni abandon, ni image,
    // ni destruction, ni fermeture. Un tampon de commandes peut-être en
    // cours n'est donc jamais réenregistré.
    for panne in [Panne::Avant, Panne::Apres] {
        for rank in 0..calls {
            let mut host = Docile::new();
            let mut carte = open(&mut host);
            carte.transport().panne = panne;
            carte.transport().fail_at = Some(rank);
            let outcome = life(&mut carte, &scene);
            let context = format!("{panne:?}, rang {rank}");
            assert!(outcome.is_err(), "{context}");
            assert_eq!(carte.transport().failed, 1, "{context}");
            assert!(carte.lost(), "{context}");
            assert_eq!(
                carte.fault().map(|f| f.cause),
                Some(Cause::Transport(opale_vulkan::TransportError::Timeout)),
                "{context} : la cause première est gardée"
            );
            // Tout est refusé, sans une commande.
            assert_eq!(
                render(&mut carte, &scene.frame()),
                Err(RenduError::Carte(CarteError::Lost))
            );
            assert_eq!(carte.upload(sid(3), 4, 4, &[0; 16]), Err(CarteError::Lost));
            assert_eq!(
                carte.update(sid(1), Rect::new(0, 0, 1, 1), &[0]),
                Err(CarteError::Lost),
                "{context}"
            );
            assert_eq!(carte.begin(Rect::new(0, 0, 4, 4), 0), Err(CarteError::Lost));
            assert_eq!(carte.present(), Err(CarteError::Lost));
            carte.abandon();
            carte.forget(sid(1));
            assert_eq!(carte.pixels().err().map(|e| e.cause), Some(Cause::Lost));
            // La fermeture rend le transport sans rien envoyer : c'est le
            // contexte entier qu'il faut détruire.
            carte
                .close()
                .unwrap_or_else(|e| panic!("{context} : {e:?}"));
            assert_eq!(host.after_timeout, 0, "{context} : commande après la perte");
        }
    }
}

#[test]
fn a_transport_that_stays_down_costs_one_command_and_no_more() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    let scene = scene();
    carte.transport().down = true;
    assert!(render(&mut carte, &scene.frame()).is_err());
    assert!(carte.lost());
    for _ in 0..5 {
        assert_eq!(
            render(&mut carte, &scene.frame()),
            Err(RenduError::Carte(CarteError::Lost))
        );
        carte.abandon();
    }
    assert_eq!(carte.transport().after_timeout, 0);
}

#[test]
fn a_fence_that_never_rises_is_waited_for_two_seconds_once() {
    use opale_vulkan::OPERATION_DEADLINE_MICROS;
    let scene = scene();
    // Chaque échange avec l'hôte coûte 300 ms : compter les lectures de la
    // barrière ne suffit pas, c'est l'horloge qui borne.
    for (tick, frozen) in [(300_000, false), (0, false), (0, true)] {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.transport().stuck = true;
        carte.transport().tick = tick;
        carte.transport().frozen = frozen;
        let (start, waits) = (carte.transport().clock, carte.transport().waits);
        assert_eq!(
            render(&mut carte, &scene.frame()),
            Err(RenduError::Carte(CarteError::Device)),
            "pas {tick}"
        );
        assert!(carte.lost());
        let spent = carte.transport().clock - start;
        let waited = carte.transport().waits - waits;
        if frozen {
            // Horloge figée : les pauses, comptées, bornent l'attente.
            assert!(
                waited <= OPERATION_DEADLINE_MICROS / 1500 + 8,
                "{waited} pauses"
            );
        } else {
            // L'échéance de l'image entière, plus au pire l'échange en
            // cours.
            assert!(
                spent >= OPERATION_DEADLINE_MICROS,
                "{spent} µs : abandon trop tôt"
            );
            assert!(
                spent <= OPERATION_DEADLINE_MICROS + tick + 1500,
                "pas {tick} : {spent} µs"
            );
        }
        // L'abandon et les appels suivants n'attendent plus rien.
        let (clock, waits) = (carte.transport().clock, carte.transport().waits);
        carte.abandon();
        assert_eq!(
            render(&mut carte, &scene.frame()),
            Err(RenduError::Carte(CarteError::Lost))
        );
        assert_eq!(carte.upload(sid(9), 2, 2, &[0; 4]), Err(CarteError::Lost));
        assert_eq!(
            (carte.transport().clock, carte.transport().waits),
            (clock, waits)
        );
    }
}

#[test]
fn a_surface_forgotten_while_the_card_uses_it_is_destroyed_afterwards() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
    let used = carte.used();
    carte.begin(Rect::new(0, 0, 32, 32), 0).unwrap();
    let couche = Tirage::Couche {
        dst: Rect::new(4, 8, 8, 8),
        surface: sid(1),
        x: 0,
        y: 0,
        opacity: 255,
        opaque: false,
    };
    carte.draw(&couche).unwrap();
    // L'application ferme sa fenêtre au milieu de l'image : la surface
    // n'existe plus pour personne, mais rien n'est détruit tant que le
    // travail enregistré s'en sert (l'hôte paniquerait).
    let since = carte.transport().log.len();
    carte.forget(sid(1));
    assert_eq!(carte.surface(sid(1)), None);
    assert_eq!(carte.draw(&couche), Err(CarteError::UnknownSurface));
    assert_eq!(
        carte.transport().log.len(),
        since,
        "aucune commande à l'oubli"
    );
    assert_eq!(
        carte.used(),
        used,
        "le budget n'est rendu qu'à la destruction"
    );
    carte.end().unwrap();
    // La première lecture de la barrière la trouve encore baissée.
    carte.transport().work = 100;
    carte.present().unwrap();
    // Le travail fini, l'image est rendue, et son budget avec.
    assert_eq!(carte.used(), used - 4096);
    drop(carte);
    let destroyed = host.of(VK_COMMAND_TYPE_vkDestroyImageView_EXT, since).len();
    assert_eq!(destroyed, 1);
    let at = |kind: u32| {
        since
            + host.log[since..]
                .iter()
                .position(|c| word(c, 0) == kind)
                .unwrap()
    };
    let read = at(VK_COMMAND_TYPE_vkGetFenceStatus_EXT.cast_unsigned());
    // Le rang qui suit la lecture où l'hôte l'a dite levée.
    let raised = *host.raised.iter().find(|rank| **rank > since).unwrap();
    assert!(raised > read + 1, "la première lecture : pas encore finie");
    assert!(raised <= at(VK_COMMAND_TYPE_vkDestroyImageView_EXT.cast_unsigned()));
}

#[test]
fn a_replacement_refused_for_the_budget_keeps_the_old_surface() {
    let mut host = Docile::new();
    let mut carte =
        CarteVulkan::new(&mut host, 32, 32, STAGING, 2 * 4096 + 64 * 1024 + 8192).unwrap();
    carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
    let (used, since) = (carte.used(), carte.transport().log.len());
    // L'hôte annonce pour la nouvelle image plus que ce qui reste, même
    // l'ancienne rendue : le refus ne doit pas avoir déjà détruit l'ancienne.
    carte.transport().image_bytes = 16384;
    assert_eq!(
        carte.upload(sid(1), 16, 16, &[0; 256]),
        Err(CarteError::Budget)
    );
    assert_eq!(carte.surface(sid(1)), Some((8, 8)));
    assert_eq!(carte.used(), used);
    assert!(!carte.lost());
    // L'image sondée est rendue, pas l'ancienne.
    assert_eq!(
        carte
            .transport()
            .of(VK_COMMAND_TYPE_vkDestroyImage_EXT, since)
            .len(),
        1
    );
    assert!(
        carte
            .transport()
            .of(VK_COMMAND_TYPE_vkDestroyImageView_EXT, since)
            .is_empty()
    );
    // Et l'ancienne se tire toujours.
    carte.begin(Rect::new(0, 0, 32, 32), 0).unwrap();
    let couche = Tirage::Couche {
        dst: Rect::new(0, 0, 8, 8),
        surface: sid(1),
        x: 0,
        y: 0,
        opacity: 255,
        opaque: false,
    };
    carte.draw(&couche).unwrap();
    carte.end().unwrap();
    carte.present().unwrap();
    // Un hôte honnête : le remplacement passe, l'ancienne est rendue.
    carte.transport().image_bytes = 4096;
    carte.upload(sid(1), 16, 16, &[0; 256]).unwrap();
    assert_eq!(carte.surface(sid(1)), Some((16, 16)));
    assert_eq!(carte.used(), used);
}

#[test]
fn an_upload_that_fails_leaves_no_surface_with_unknown_pixels() {
    for rank in 0..24 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        arm(&mut carte, rank);
        let outcome = carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]);
        disarm(&mut carte);
        if outcome.is_err() {
            // Pas de surface à moitié faite : la carte ne la connaît pas, et
            // une couche du système qui la montrerait serait noire.
            assert_eq!(carte.surface(sid(1)), None, "rang {rank}");
        }
        carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
        assert_eq!(carte.surface(sid(1)), Some((8, 8)));
        carte.close().unwrap();
        // L'image restée sans pixels a été rendue, sa mémoire aussi.
        for (made, destroyed) in [
            (
                VK_COMMAND_TYPE_vkCreateImage_EXT,
                VK_COMMAND_TYPE_vkDestroyImage_EXT,
            ),
            (
                VK_COMMAND_TYPE_vkAllocateMemory_EXT,
                VK_COMMAND_TYPE_vkFreeMemory_EXT,
            ),
            (
                VK_COMMAND_TYPE_vkCreateImageView_EXT,
                VK_COMMAND_TYPE_vkDestroyImageView_EXT,
            ),
        ] {
            assert_eq!(
                host.of(made, 0).len(),
                host.of(destroyed, 0).len(),
                "rang {rank}"
            );
        }
    }
}

#[test]
fn the_memory_budget_is_judged_before_anything_is_created() {
    // L'écran (32 × 32 × 4), son relais pour le flou (autant) et le tampon
    // de transfert ne tiennent pas.
    let mut host = Docile::new();
    let fault = CarteVulkan::new(&mut host, 32, 32, STAGING, 2 * 4096 + 64 * 1024 - 1)
        .err()
        .unwrap();
    assert_eq!(fault.cause, Cause::Budget);
    assert!(host.log.is_empty(), "refusé avant toute commande");

    // Juste assez pour l'écran, son relais, le tampon et une surface de
    // 4096 octets.
    let mut host = Docile::new();
    let budget = 2 * 4096 + 64 * 1024 + 4096;
    let mut carte = CarteVulkan::new(&mut host, 32, 32, STAGING, budget).unwrap();
    // Sans part du système ici : c'est le budget seul qui est jugé.
    carte.set_system_reserve(0);
    assert_eq!(carte.used(), 2 * 4096 + 64 * 1024);
    carte.upload(sid(1), 8, 8, &[0; 64]).unwrap();
    assert_eq!(carte.used(), budget);
    drop(carte);
    let images = host.of(VK_COMMAND_TYPE_vkCreateImage_EXT, 0).len();
    let mut carte = CarteVulkan::new(&mut host, 32, 32, STAGING, budget).unwrap();
    carte.set_system_reserve(0);
    carte.upload(sid(1), 8, 8, &[0; 64]).unwrap();
    // Une seconde surface ne tient plus : refusée avant toute création.
    let since = carte.transport().log.len();
    assert_eq!(
        carte.upload(sid(2), 8, 8, &[0; 64]),
        Err(CarteError::Budget)
    );
    assert_eq!(carte.transport().log.len(), since);
    // Remplacer une surface rend d'abord ce qu'elle tenait ; l'oublier aussi.
    carte.upload(sid(1), 4, 4, &[0; 16]).unwrap();
    carte.forget(sid(1));
    assert_eq!(carte.used(), 2 * 4096 + 64 * 1024);
    carte.upload(sid(2), 8, 8, &[0; 64]).unwrap();
    let _ = images;
}

#[test]
fn a_host_that_announces_a_huge_image_is_refused_and_the_image_destroyed() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    // 64 pixels, et l'hôte demande 1 Gio : hors budget.
    carte.transport().image_bytes = 1 << 30;
    let used = carte.used();
    let since = carte.transport().log.len();
    assert_eq!(
        carte.upload(sid(1), 8, 8, &[0; 64]),
        Err(CarteError::Budget)
    );
    assert_eq!((carte.used(), carte.surface(sid(1))), (used, None));
    drop(carte);
    assert!(
        host.of(VK_COMMAND_TYPE_vkAllocateMemory_EXT, since)
            .is_empty()
    );
    assert_eq!(host.of(VK_COMMAND_TYPE_vkDestroyImage_EXT, since).len(), 1);
    // À l'ouverture : l'écran lui-même.
    let mut host = Docile::new();
    host.image_bytes = 1 << 30;
    let fault = CarteVulkan::new(&mut host, 32, 32, STAGING, BUDGET)
        .err()
        .unwrap();
    assert_eq!(fault.cause, Cause::Budget);
    assert!(host.of(VK_COMMAND_TYPE_vkAllocateMemory_EXT, 0).is_empty());
}

#[test]
fn the_largest_side_is_the_smaller_of_ours_and_the_card_s() {
    let mut host = Docile::new();
    host.max_side = 16;
    let fault = CarteVulkan::new(&mut host, 32, 16, STAGING, BUDGET)
        .err()
        .unwrap();
    assert_eq!(fault.cause, Cause::Unsupported);
    assert!(host.of(VK_COMMAND_TYPE_vkCreateImage_EXT, 0).is_empty());
    let mut host = Docile::new();
    host.max_side = 32;
    let mut carte = CarteVulkan::new(&mut host, 32, 32, STAGING, BUDGET).unwrap();
    assert_eq!(carte.max_side(), 32);
    assert_eq!(carte.upload(sid(1), 33, 1, &[0; 33]), Err(CarteError::Size));
    carte.upload(sid(1), 32, 1, &[0; 32]).unwrap();
    // Une carte qui annonce plus que la borne d'Opale : la borne d'Opale.
    let mut host = Docile::new();
    host.max_side = 1 << 20;
    let carte = CarteVulkan::new(&mut host, 32, 32, STAGING, BUDGET).unwrap();
    assert_eq!(carte.max_side(), opale_rendu::MAX_SIDE);
}

#[test]
fn draws_out_of_their_moment_are_refused_without_a_command() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[0; 64]).unwrap();
    let since = carte.transport().log.len();
    let aplat = Tirage::Aplat {
        dst: Rect::new(0, 0, 4, 4),
        color: 0xFF00_0000,
    };
    assert_eq!(carte.draw(&aplat), Err(CarteError::Sequence));
    assert_eq!(carte.end(), Err(CarteError::Sequence));
    assert_eq!(carte.present(), Err(CarteError::Sequence));
    assert_eq!(
        carte.begin(Rect::new(0, 0, 33, 1), 0),
        Err(CarteError::Bounds)
    );
    assert_eq!(carte.transport().log.len(), since);
    carte.begin(Rect::new(0, 0, 8, 8), 0).unwrap();
    assert_eq!(
        carte.begin(Rect::new(0, 0, 8, 8), 0),
        Err(CarteError::Sequence)
    );
    assert_eq!(carte.upload(sid(2), 1, 1, &[0]), Err(CarteError::Sequence));
    assert_eq!(
        carte.update(sid(1), Rect::new(0, 0, 1, 1), &[0]),
        Err(CarteError::Sequence)
    );
    let out = Tirage::Aplat {
        dst: Rect::new(4, 4, 8, 8),
        color: 0,
    };
    assert_eq!(carte.draw(&out), Err(CarteError::Bounds));
    let beyond = Tirage::Couche {
        dst: Rect::new(0, 0, 8, 8),
        surface: sid(1),
        x: 1,
        y: 0,
        opacity: 255,
        opaque: false,
    };
    assert_eq!(carte.draw(&beyond), Err(CarteError::Bounds));
    carte.end().unwrap();
    carte.present().unwrap();
}

/// (ancienne, nouvelle) disposition d'une barrière d'image.
fn layouts(barrier: &[u8]) -> (u32, u32) {
    let all: Vec<u32> = (0..barrier.len() / 4).map(|i| word(barrier, i)).collect();
    // … oldLayout, newLayout, deux familles ignorées, l'image.
    let at = all.iter().rposition(|w| *w == u32::MAX).unwrap();
    (all[at - 3], all[at - 2])
}

#[test]
fn a_surface_given_again_at_the_same_size_keeps_its_image() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[1; 64]).unwrap();
    let (since, used) = (carte.transport().log.len(), carte.used());
    carte.upload(sid(1), 8, 8, &[2; 64]).unwrap();
    assert_eq!(carte.used(), used);
    drop(carte);
    assert!(host.of(VK_COMMAND_TYPE_vkCreateImage_EXT, since).is_empty());
    assert!(
        host.of(VK_COMMAND_TYPE_vkDestroyImage_EXT, since)
            .is_empty()
    );
    // L'image n'est pas jetée avant la copie : si celle-ci échoue, la
    // surface montre encore ses anciens pixels, pas n'importe quoi.
    let barriers = host.of(VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT, since);
    assert_eq!(layouts(barriers[0]), (5, 7));
    // La première fois, l'image est neuve : « indéfinie » (0).
    let first = host.of(VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT, 0);
    assert_eq!(layouts(first[0]), (0, 7));
}

#[test]
fn a_host_that_announces_less_memory_than_the_pixels_is_refused() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.transport().image_bytes = 8 * 8 * 4 - 1;
    let since = carte.transport().log.len();
    assert_eq!(
        carte.upload(sid(1), 8, 8, &[0; 64]),
        Err(CarteError::Device)
    );
    assert_eq!(carte.fault().map(|f| f.cause), Some(Cause::Bounds));
    assert_eq!(carte.surface(sid(1)), None);
    carte.transport().image_bytes = 4096;
    carte.upload(sid(1), 8, 8, &[0; 64]).unwrap();
    drop(carte);
    assert_eq!(
        host.of(VK_COMMAND_TYPE_vkAllocateMemory_EXT, since).len(),
        1
    );
    assert_eq!(host.of(VK_COMMAND_TYPE_vkCreateImage_EXT, since).len(), 2);
    assert_eq!(host.of(VK_COMMAND_TYPE_vkDestroyImage_EXT, since).len(), 1);
}

#[test]
fn the_background_of_a_pass_is_opaque_whatever_the_scene_says() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.begin(Rect::new(0, 0, 32, 32), 0x0010_2030).unwrap();
    carte.end().unwrap();
    carte.present().unwrap();
    drop(carte);
    // Le bloc de constantes du fond finit par sa couleur : rouge, vert,
    // bleu, alpha.
    let push = host.of(VK_COMMAND_TYPE_vkCmdPushConstants_EXT, 0)[0];
    let colour: Vec<f32> = (push.len() / 4 - 4..push.len() / 4)
        .map(|i| f32::from_bits(word(push, i)))
        .collect();
    assert_eq!(colour, [16.0 / 255.0, 32.0 / 255.0, 48.0 / 255.0, 1.0]);
}

/// Les douze flottants du bloc de constantes d'un `vkCmdPushConstants`.
fn block(push: &[u8]) -> Vec<f32> {
    (push.len() / 4 - 12..push.len() / 4)
        .map(|i| f32::from_bits(word(push, i)))
        .collect()
}

fn last_handle(command: &[u8]) -> u64 {
    u64::from_le_bytes(command[command.len() - 8..].try_into().unwrap())
}

#[test]
fn a_blur_goes_through_the_relay_and_comes_back_to_the_screen() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
    let since = carte.transport().log.len();
    let clip = Rect::new(2, 2, 24, 20);
    let dst = Rect::new(4, 8, 16, 8);
    carte.begin(clip, 0xFF00_0000).unwrap();
    let couche = Tirage::Couche {
        dst: Rect::new(4, 8, 8, 8),
        surface: sid(1),
        x: 0,
        y: 0,
        opacity: 255,
        opaque: false,
    };
    carte.draw(&couche).unwrap();
    carte.draw(&Tirage::Flou { dst, pas: 2 }).unwrap();
    // La passe continue après le flou, sur l'écran.
    carte.draw(&couche).unwrap();
    carte.end().unwrap();
    carte.present().unwrap();
    drop(carte);
    // Trois passes de rendu : l'écran, le relais, l'écran de nouveau ; et
    // l'hôte n'a vu aucun tirage lire l'image qu'il écrit (il paniquerait).
    let targets = &host.targets[host.targets.len() - 3..];
    assert_eq!(targets[0], targets[2]);
    assert_ne!(targets[0], targets[1]);
    // Le relais n'est écrit que dans le rectangle flouté ; l'écran retrouve
    // toute sa passe.
    let areas = &host.areas[host.areas.len() - 3..];
    assert_eq!(areas, [[2, 2, 24, 20], [4, 8, 16, 8], [2, 2, 24, 20]]);
    assert_eq!(
        host.of(VK_COMMAND_TYPE_vkCmdBeginRenderPass_EXT, since)
            .len(),
        3
    );
    // Cinq tirages : fond, couche, flou des lignes, flou des colonnes,
    // couche.
    let pushes = host.of(VK_COMMAND_TYPE_vkCmdPushConstants_EXT, since);
    assert_eq!(pushes.len(), 5);
    let (rows, columns) = (block(pushes[2]), block(pushes[3]));
    // Le même quadrilatère et le même rectangle de texture pour les deux :
    // le flou lit là où il écrit, dans l'autre image.
    assert_eq!(rows[..8], columns[..8]);
    assert_eq!(
        rows[..4],
        [-0.75, -0.5, 1.0, 0.5],
        "(4, 8, 16, 8) sur 32 × 32"
    );
    assert_eq!(rows[4..8], [0.125, 0.25, 0.5, 0.25]);
    // Le pas de deux texels et les centres des texels de bord, le long des
    // lignes puis des colonnes.
    assert_eq!(rows[8..11], [2.0 / 32.0, 4.5 / 32.0, 19.5 / 32.0]);
    assert_eq!(columns[8..11], [2.0 / 32.0, 8.5 / 32.0, 15.5 / 32.0]);
    // Les deux passes du flou remplacent : pas de mélange, tout est écrit.
    let bound: Vec<u64> = host
        .of(VK_COMMAND_TYPE_vkCmdBindPipeline_EXT, since)
        .iter()
        .map(|c| last_handle(c))
        .collect();
    assert_eq!(bound.len(), 5);
    assert_ne!(bound[2], bound[3]);
    let pipelines = host.of(VK_COMMAND_TYPE_vkCreateGraphicsPipelines_EXT, 0);
    for handle in [bound[2], bound[3]] {
        let made = pipelines.iter().find(|c| last_handle(c) == handle).unwrap();
        assert_eq!(blend_of(made), (0, 0xF));
    }
}

#[test]
fn a_blur_out_of_its_pass_is_refused_without_a_command() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    let since = carte.transport().log.len();
    let blur = |x: i32, w: u32| Tirage::Flou {
        pas: 1,
        dst: Rect::new(x, 8, w, 4),
    };
    assert_eq!(carte.draw(&blur(8, 4)), Err(CarteError::Sequence));
    assert_eq!(carte.transport().log.len(), since);
    carte.begin(Rect::new(8, 8, 8, 8), 0).unwrap();
    let since = carte.transport().log.len();
    assert_eq!(carte.draw(&blur(6, 4)), Err(CarteError::Bounds));
    assert_eq!(carte.draw(&blur(8, 0)), Err(CarteError::Bounds));
    assert_eq!(carte.transport().log.len(), since);
    carte.draw(&blur(8, 8)).unwrap();
    carte.end().unwrap();
    carte.present().unwrap();
}

#[test]
fn a_frame_with_a_blur_that_fails_anywhere_is_abandoned_and_the_next_one_is_valid() {
    let mut scene = Scene::new(32, 32, 0xFF10_2030);
    scene
        .push(layer(
            1,
            Rect::new(0, 0, 32, 32),
            Content::Surface(sid(1)),
            false,
        ))
        .unwrap();
    let mut glass = layer(
        2,
        Rect::new(8, 8, 16, 16),
        Content::Fill(0x4000_0000),
        false,
    );
    glass.material = Material::Blur;
    scene.push(glass).unwrap();
    let mut failed = 0;
    for rank in 0..64 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
        arm(&mut carte, rank);
        if render(&mut carte, &scene.frame()).is_err() {
            failed += 1;
        }
        disarm(&mut carte);
        render(&mut carte, &scene.frame()).unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        carte
            .pixels()
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        carte
            .close()
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        assert!(
            !host.recording && !host.in_pass && !host.running,
            "rang {rank}"
        );
    }
    // Le flou ajoute une dizaine d'appels à l'image ; chacun a échoué une
    // fois.
    assert!((22..64).contains(&failed), "{failed} rangs d'échec");
}

#[test]
fn the_relay_of_the_blur_is_judged_against_what_the_screen_left_of_the_budget() {
    // L'hôte annonce 6 000 octets par image de 32 × 32 : l'écran tient, le
    // relais dépasse d'un octet ce qui reste.
    let mut host = Docile::new();
    host.image_bytes = 6000;
    let fault = CarteVulkan::new(&mut host, 32, 32, STAGING, 64 * 1024 + 2 * 6000 - 1)
        .err()
        .unwrap();
    assert_eq!(fault.cause, Cause::Budget);
    let mut host = Docile::new();
    host.image_bytes = 6000;
    let carte = CarteVulkan::new(&mut host, 32, 32, STAGING, 64 * 1024 + 2 * 6000).unwrap();
    assert_eq!(carte.used(), 64 * 1024 + 2 * 6000);
}

#[test]
fn the_shaders_and_the_reference_blur_with_the_same_weights() {
    assert_eq!(opale_nuanceur::nuanceurs::FLOU, opale_rendu::FLOU);
}

#[test]
fn a_staging_buffer_announced_larger_is_judged_with_the_relay() {
    // L'hôte annonce un tampon de transfert plus gros que demandé : écran,
    // relais et tampon dépassent le budget d'un octet.
    let budget = 2 * 4096 + 64 * 1024 + 8192;
    let mut host = Docile::new();
    host.buffer_extra = 8192 + 4096;
    let fault = CarteVulkan::new(&mut host, 32, 32, STAGING, budget)
        .err()
        .unwrap();
    assert_eq!(fault.cause, Cause::Budget);
    let mut host = Docile::new();
    host.buffer_extra = 8192;
    let carte = CarteVulkan::new(&mut host, 32, 32, STAGING, budget).unwrap();
    assert_eq!(carte.used(), budget);
}

#[test]
fn zones_in_a_cross_and_two_glasses_keep_every_pass_synchronized() {
    // Deux zones en croix : deux passes qui se recouvrent, sans flou. Puis
    // deux verres : le relais sert trois fois par verre, l'écran est rouvert autant.
    // L'hôte refuse toute passe qui garde une image écrite sans dépendance,
    // tout tirage ou toute copie qui la lit sans barrière.
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    let mut scene = Scene::new(32, 32, 0xFF10_2030);
    scene
        .push(layer(
            1,
            Rect::new(0, 0, 32, 32),
            Content::Fill(0x8010_2030),
            false,
        ))
        .unwrap();
    render(&mut carte, &scene.frame()).unwrap();
    scene.done();
    scene.damage(lid(1), Rect::new(4, 8, 12, 4)).unwrap();
    scene.damage(lid(1), Rect::new(8, 4, 4, 12)).unwrap();
    let frame = scene.frame();
    assert_eq!(frame.passes.len(), 2, "en croix : deux passes");
    render(&mut carte, &frame).unwrap();
    scene.done();
    for (id, x) in [(2, 2), (3, 18)] {
        let mut glass = layer(
            id,
            Rect::new(x, 20, 10, 8),
            Content::Fill(0x4000_0000),
            false,
        );
        glass.material = Material::Blur;
        scene.push(glass).unwrap();
    }
    scene.damage(lid(1), Rect::new(0, 0, 32, 32)).unwrap();
    let stats = render(&mut carte, &scene.frame()).unwrap();
    // La couche du fond, et pour chaque verre trois tours et son contenu.
    assert_eq!((stats.passes, stats.draws), (1, 9));
    carte.pixels().unwrap();
    render(&mut carte, &scene.frame()).unwrap();
    carte.close().unwrap();
}

#[test]
fn applications_cannot_exhaust_the_share_of_the_system() {
    // Ce que coûte la carte nue ; puis une carte dont le budget laisse
    // 24 576 octets aux surfaces, dont 8 192 gardés au système.
    let mut host = Docile::new();
    let bare = open(&mut host).used();
    let mut host = Docile::new();
    let budget = bare + 24576;
    let mut carte = CarteVulkan::new(&mut host, 32, 32, STAGING, budget).unwrap();
    let room = budget - carte.used();
    carte.set_system_reserve(8192);
    // Chaque image coûte 4 096 octets chez cet hôte.
    let fit = u32::try_from((room - 8192) / 4096).unwrap();
    assert!(
        fit >= 2 && u64::from(fit) * 4096 == room - 8192,
        "{fit} images"
    );
    for id in 0..fit {
        carte.upload(sid(id), 8, 8, &[0; 64]).unwrap();
    }
    assert_eq!(
        carte.upload(sid(fit), 8, 8, &[0; 64]),
        Err(CarteError::Budget)
    );
    assert!(!carte.lost());
    // Le système a encore ses deux images, pas trois.
    carte.upload(SurfaceId::system(0), 8, 8, &[0; 64]).unwrap();
    carte.upload(SurfaceId::system(1), 8, 8, &[0; 64]).unwrap();
    assert_eq!(
        carte.upload(SurfaceId::system(2), 8, 8, &[0; 64]),
        Err(CarteError::Budget)
    );
    assert_eq!(carte.used(), budget);
    // La réserve se reconstitue quand le système rend, et reste hors
    // d'atteinte : une application ne reprend que ce qu'une application rend.
    carte.forget(SurfaceId::system(1));
    assert_eq!(
        carte.upload(sid(fit), 8, 8, &[0; 64]),
        Err(CarteError::Budget)
    );
    carte.forget(sid(0));
    carte.upload(sid(fit), 8, 8, &[0; 64]).unwrap();
    // Un remplacement par plus grand que ce que l'application rend ne
    // l'entame pas non plus.
    carte.transport().image_bytes = 8192;
    assert_eq!(
        carte.upload(sid(fit), 16, 16, &[0; 256]),
        Err(CarteError::Budget)
    );
    assert_eq!(carte.surface(sid(fit)), Some((8, 8)));
    // Tout se tire encore : l'invite du système passe, carte saturée.
    carte.begin(Rect::new(0, 0, 32, 32), 0).unwrap();
    carte
        .draw(&Tirage::Couche {
            dst: Rect::new(0, 0, 8, 8),
            surface: SurfaceId::system(0),
            x: 0,
            y: 0,
            opacity: 255,
            opaque: true,
        })
        .unwrap();
    carte.end().unwrap();
    carte.present().unwrap();
}

#[test]
fn applications_cannot_take_the_surfaces_of_the_system() {
    use opale_rendu::{MAX_SURFACES, SYSTEM_SURFACES};
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.transport().image_bytes = 64;
    let apps = u32::try_from(MAX_SURFACES - SYSTEM_SURFACES).unwrap();
    for id in 0..apps {
        carte.upload(sid(id), 1, 1, &[0]).unwrap();
    }
    let since = carte.transport().log.len();
    assert_eq!(
        carte.upload(sid(apps), 1, 1, &[0]),
        Err(CarteError::TooManySurfaces)
    );
    assert_eq!(
        carte.transport().log.len(),
        since,
        "refusé sans une commande"
    );
    for rank in 0..u32::try_from(SYSTEM_SURFACES).unwrap() {
        carte.upload(SurfaceId::system(rank), 1, 1, &[0]).unwrap();
    }
    assert_eq!(
        carte.upload(SurfaceId::system(99), 1, 1, &[0]),
        Err(CarteError::TooManySurfaces)
    );
    carte.upload(sid(3), 2, 2, &[0; 4]).unwrap();
}

#[test]
fn a_copy_costs_three_round_trips_and_waits_no_longer_than_the_card() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[0; 64]).unwrap();
    for round in 0..3 {
        let trips = carte.transport().trips;
        carte
            .update(sid(1), Rect::new(0, 0, 8, 8), &[round; 64])
            .unwrap();
        assert_eq!(carte.transport().trips - trips, 3);
    }
    // Une carte qui met 100 µs n'en coûte pas 1500.
    carte.transport().work = 100;
    let start = carte.transport().clock;
    carte
        .update(sid(1), Rect::new(0, 0, 8, 8), &[9; 64])
        .unwrap();
    let spent = carte.transport().clock - start;
    assert!((100..=300).contains(&spent), "{spent} µs");
    assert!(!carte.lost());
}

#[test]
fn a_refusal_inside_a_group_leaves_the_card_usable() {
    // Chaque rang d'une mise à jour, donc chaque moitié des groupes : la
    // demande est refusée, et la suivante passe (l'hôte docile juge l'ordre).
    let mut refused = Vec::new();
    for rank in 0..12 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.upload(sid(1), 8, 8, &[0; 64]).unwrap();
        carte.transport().panne = Panne::Vk(-1);
        carte.transport().fail_at = Some(rank);
        let first = carte.update(sid(1), Rect::new(0, 0, 8, 8), &[1; 64]);
        if carte.transport().failed == 0 {
            break;
        }
        assert!(first.is_err(), "rang {rank}");
        assert!(!carte.lost(), "rang {rank}");
        refused.push(word(carte.transport().refused.last().unwrap(), 0).cast_signed());
        carte.upload(sid(1), 8, 8, &[2; 64]).unwrap();
        carte.close().unwrap();
        assert!(!host.recording && !host.running, "rang {rank}");
    }
    refused.dedup();
    assert_eq!(
        refused,
        [
            VK_COMMAND_TYPE_vkResetFences_EXT,
            VK_COMMAND_TYPE_vkBeginCommandBuffer_EXT,
            VK_COMMAND_TYPE_vkEndCommandBuffer_EXT,
            VK_COMMAND_TYPE_vkQueueSubmit_EXT,
            VK_COMMAND_TYPE_vkGetFenceStatus_EXT,
        ]
    );
}

#[test]
fn a_lost_device_wins_over_the_refusal_it_is_grouped_with() {
    // La première commande d'un groupe est refusée, la seconde dit le
    // périphérique perdu : c'est la perte qui compte.
    let mut kinds = Vec::new();
    for rank in 0..12 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.upload(sid(1), 8, 8, &[0; 64]).unwrap();
        let trips = carte.transport().trips;
        carte.transport().panne = Panne::Vk(-1);
        carte.transport().then = Some(commun::VK_ERROR_DEVICE_LOST);
        carte.transport().fail_at = Some(rank);
        let first = carte.update(sid(1), Rect::new(0, 0, 8, 8), &[1; 64]);
        if carte.transport().failed < 2 {
            // Pas de seconde moitié : rien n'est encore perdu.
            assert!(!carte.lost(), "rang {rank}");
            continue;
        }
        kinds.push(word(&carte.transport().refused[0], 0).cast_signed());
        assert!(first.is_err(), "rang {rank}");
        assert!(carte.lost(), "rang {rank} : carte jugée utilisable");
        assert_eq!(
            carte.fault().map(|f| f.cause),
            Some(Cause::Vk(commun::VK_ERROR_DEVICE_LOST)),
            "rang {rank}"
        );
        let after = carte.transport().trips;
        assert!(after - trips <= 3);
        assert_eq!(
            carte.upload(sid(2), 2, 2, &[0; 4]),
            Err(CarteError::Lost),
            "rang {rank}"
        );
        carte.close().unwrap();
        assert_eq!(host.trips, after, "rang {rank} : plus rien ne part");
        assert_eq!(host.after_timeout, 0, "rang {rank}");
    }
    kinds.dedup();
    assert_eq!(
        kinds,
        [
            VK_COMMAND_TYPE_vkResetFences_EXT,
            VK_COMMAND_TYPE_vkQueueSubmit_EXT
        ]
    );
}

#[test]
fn a_device_lost_on_the_host_loses_the_card() {
    // `VK_ERROR_DEVICE_LOST` n'est pas un refus dont on se remet : le
    // périphérique de l'hôte n'existe plus. La carte est perdue, comme
    // après une commande sans réponse, et plus rien ne part.
    let scene = scene();
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    let opened = carte.transport().calls;
    life(&mut carte, &scene).unwrap();
    let calls = carte.transport().calls - opened;
    drop(carte);
    let mut lost = 0;
    for rank in 0..calls {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.transport().panne = Panne::Vk(commun::VK_ERROR_DEVICE_LOST);
        carte.transport().fail_at = Some(rank);
        let outcome = life(&mut carte, &scene);
        if carte.transport().failed == 0 {
            // Plus aucune commande à résultat après ce rang.
            outcome.unwrap_or_else(|e| panic!("rang {rank} : {e}"));
            continue;
        }
        lost += 1;
        assert!(outcome.is_err(), "rang {rank}");
        assert!(
            carte.lost(),
            "rang {rank} : périphérique perdu, carte non perdue"
        );
        assert_eq!(
            carte.fault().map(|f| f.cause),
            Some(Cause::Vk(commun::VK_ERROR_DEVICE_LOST)),
            "rang {rank}"
        );
        assert_eq!(
            render(&mut carte, &scene.frame()),
            Err(RenduError::Carte(CarteError::Lost))
        );
        carte.abandon();
        carte.forget(sid(1));
        carte.close().unwrap();
        assert_eq!(
            host.after_timeout, 0,
            "rang {rank} : commande après la perte"
        );
    }
    assert!(lost > 20, "{lost} rangs");
}

#[test]
fn a_slow_host_cannot_stretch_an_operation_beyond_its_deadline() {
    use opale_vulkan::OPERATION_DEADLINE_MICROS;
    // Un hôte qui répond à chaque commande, mais lentement, sans jamais
    // dépasser le délai d'un échange : c'est l'opération entière (image,
    // téléversement, relecture) qui a une échéance, pas la seule barrière.
    let scene = scene();
    for tick in [150_000u64, 400_000, 1_900_000] {
        for what in ["image", "téléversement", "mise à jour", "relecture"] {
            let mut host = Docile::new();
            let mut carte = open(&mut host);
            carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
            carte.transport().tick = tick;
            let start = carte.transport().clock;
            let failed = match what {
                "image" => render(&mut carte, &scene.frame()).is_err(),
                "téléversement" => {
                    // Assez de téléversements pour dépasser l'échéance s'ils
                    // n'en avaient pas chacun une : chacun a la sienne.
                    carte.upload(sid(3), 8, 8, &[0; 64]).is_err()
                }
                "mise à jour" => carte
                    .update(sid(1), Rect::new(0, 0, 8, 8), &[0; 64])
                    .is_err(),
                _ => carte.pixels().is_err(),
            };
            let spent = carte.transport().clock - start;
            let context = format!("{what}, pas {tick}");
            assert!(
                spent <= OPERATION_DEADLINE_MICROS + tick + 1500,
                "{context} : {spent} µs"
            );
            // Une opération qui coûte plus d'échanges que l'échéance n'en
            // laisse le temps échoue, et la carte est perdue.
            if failed {
                assert!(carte.lost(), "{context}");
                assert_eq!(
                    carte.fault().map(|f| f.cause),
                    Some(Cause::Transport(opale_vulkan::TransportError::Timeout)),
                    "{context}"
                );
                assert_eq!(carte.transport().after_timeout, 0);
            } else {
                assert!(!carte.lost(), "{context}");
            }
            assert!(failed || tick < 1_900_000, "{context} : aurait dû échouer");
        }
    }
    // Chaque opération a son échéance : un hôte rapide n'est pas puni
    // d'avoir servi longtemps.
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.transport().tick = 20_000;
    for round in 0..40 {
        carte.upload(sid(1), 8, 8, &[round; 64]).unwrap();
        render(&mut carte, &scene.frame()).unwrap();
    }
    assert!(carte.transport().clock > 4 * OPERATION_DEADLINE_MICROS);
}

#[test]
fn a_slow_host_cannot_stretch_forgetting_nor_tidying() {
    // Oublier une surface et remettre la carte en ordre parlent à l'hôte
    // aussi : même échéance, même perte.
    let scene = scene();
    for what in ["oubli", "remise en ordre"] {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
        if what == "remise en ordre" {
            // Une image laissée ouverte.
            let frame = scene.frame();
            let pass = &frame.passes[0];
            carte.begin(pass.clip, pass.clear).unwrap();
            carte.end().unwrap();
        }
        // Plus lent que l'échéance dès le premier échange.
        carte.transport().tick = 2_100_000;
        if what == "oubli" {
            carte.forget(sid(1));
        } else {
            carte.abandon();
        }
        assert!(carte.lost(), "{what}");
        assert_eq!(carte.transport().after_timeout, 0, "{what}");
    }
    // La remise en ordre a son échéance à elle : une image abandonnée tard
    // ne lui laisse pas qu'un reste.
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    late_begin(&mut carte, &scene);
    carte.transport().tick = 150_000;
    carte.abandon();
    assert!(!carte.lost());
    carte.transport().tick = 1_000;
    render(&mut carte, &scene.frame()).unwrap();
}

/// Ouvre une image dont le début prend à l'hôte presque toute l'échéance
/// (1,9 s sur 2).
fn late_begin(carte: &mut CarteVulkan<&mut Docile>, scene: &Scene) {
    let frame = scene.frame();
    let pass = &frame.passes[0];
    // Combien d'échanges coûte un début d'image ?
    carte.transport().tick = 1;
    let start = carte.transport().clock;
    carte.begin(pass.clip, pass.clear).unwrap();
    let exchanges = carte.transport().clock - start;
    carte.abandon();
    carte.transport().tick = 1_900_000 / exchanges;
    carte.begin(pass.clip, pass.clear).unwrap();
}

#[test]
fn closing_with_a_frame_left_open_has_its_own_deadline() {
    // Une image ouverte qui a déjà pris presque toute son échéance : la
    // fermeture ne reçoit pas qu'un reste.
    let scene = scene();
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    late_begin(&mut carte, &scene);
    carte.transport().tick = 20_000;
    carte.close().unwrap();
}

#[test]
fn a_slow_host_cannot_stretch_the_closing() {
    use opale_vulkan::OPERATION_DEADLINE_MICROS;
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[0xFF00_FF00; 64]).unwrap();
    carte.transport().tick = 400_000;
    let start = carte.transport().clock;
    let fault = carte.close().err().unwrap();
    assert_eq!(
        fault.cause,
        Cause::Transport(opale_vulkan::TransportError::Timeout)
    );
    let spent = host.clock - start;
    assert!(spent <= OPERATION_DEADLINE_MICROS + 400_000, "{spent} µs");
}

#[test]
fn a_slow_host_cannot_stretch_the_opening_either() {
    use opale_vulkan::OPEN_DEADLINE_MICROS;
    let mut host = Docile::new();
    host.tick = 500_000;
    let fault = CarteVulkan::new(&mut host, 32, 32, STAGING, BUDGET)
        .err()
        .unwrap();
    assert_eq!(
        fault.cause,
        Cause::Transport(opale_vulkan::TransportError::Timeout)
    );
    assert!(
        host.clock <= OPEN_DEADLINE_MICROS + 500_000,
        "{} µs",
        host.clock
    );
    assert_eq!(host.after_timeout, 0);
    // Un hôte honnête ouvre.
    let mut host = Docile::new();
    host.tick = 1_000;
    CarteVulkan::new(&mut host, 32, 32, STAGING, BUDGET).unwrap();
}

#[test]
fn a_replacement_the_host_refuses_anywhere_keeps_the_old_surface() {
    // L'hôte refuse une commande du remplacement, à quelque rang que ce
    // soit (mémoire, liaison, vue, enregistrement, soumission…) : la surface
    // d'avant existe toujours, avec son image — une couche du système ne
    // devient pas noire parce qu'un redessin a échoué.
    let couche = Tirage::Couche {
        dst: Rect::new(0, 0, 8, 8),
        surface: SurfaceId::system(1),
        x: 0,
        y: 0,
        opacity: 255,
        opaque: true,
    };
    let (mut refused, mut uncovered) = (0, 0);
    for rank in 0..40 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte
            .upload(SurfaceId::system(1), 8, 8, &[0xFF00_FF00; 64])
            .unwrap();
        let used = carte.used();
        arm(&mut carte, rank);
        let outcome = carte.upload(SurfaceId::system(1), 16, 16, &[0xFF00_00FF; 256]);
        let failed = carte.transport().failed == 1;
        disarm(&mut carte);
        if failed && outcome.is_ok() {
            // La nouvelle est en place, l'ancienne n'a pas été recouverte.
            assert!(!carte.sound(), "rang {rank}");
            assert_eq!(carte.surface(SurfaceId::system(1)), Some((16, 16)));
            uncovered += 1;
        } else if failed {
            refused += 1;
            assert_eq!(outcome, Err(CarteError::Device), "rang {rank}");
            assert_eq!(
                carte.surface(SurfaceId::system(1)),
                Some((8, 8)),
                "rang {rank} : l'ancienne surface a disparu"
            );
        } else {
            outcome.unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
            assert_eq!(carte.surface(SurfaceId::system(1)), Some((16, 16)));
        }
        // Ce qui reste se tire (l'hôte refuserait une vue détruite), et
        // rien ne fuit : une seule surface est comptée.
        carte
            .begin(Rect::new(0, 0, 32, 32), 0)
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        carte
            .draw(&couche)
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
        carte.end().unwrap();
        carte.present().unwrap();
        assert_eq!(carte.used(), used, "rang {rank}");
        carte
            .close()
            .unwrap_or_else(|e| panic!("rang {rank} : {e:?}"));
    }
    assert!(refused >= 6, "{refused} refus");
    assert!(uncovered >= 3, "{uncovered} oublis refusés");
}

#[test]
fn the_share_of_the_system_exists_without_being_asked_for() {
    // Personne n'appelle `set_system_reserve` : un huitième de ce que
    // l'ouverture laisse du budget est gardé au système.
    let mut host = Docile::new();
    let bare = open(&mut host).used();
    let mut host = Docile::new();
    let budget = bare + 8 * 4096;
    let mut carte = CarteVulkan::new(&mut host, 32, 32, STAGING, budget).unwrap();
    assert_eq!(carte.system_reserve(), 4096);
    for id in 0..7 {
        carte.upload(sid(id), 8, 8, &[0; 64]).unwrap();
    }
    assert_eq!(
        carte.upload(sid(7), 8, 8, &[0; 64]),
        Err(CarteError::Budget)
    );
    carte.upload(SurfaceId::system(0), 8, 8, &[0; 64]).unwrap();
}

std::thread_local! {
    /// Le registre des essais de ce fil : la seule fabrique des
    /// identifiants d'application, comme dans le produit.
    static REGISTRE: std::cell::RefCell<opale_scene::registre::Registre> =
        std::cell::RefCell::new(opale_scene::registre::Registre::new(
            opale_scene::registre::Bornes {
                surfaces: usize::MAX,
                surfaces_per_client: usize::MAX,
                layers: usize::MAX,
                layers_per_client: usize::MAX,
            },
        ));
}

/// La surface `n` du client d'essai 0 : toujours la même pour un numéro.
#[allow(dead_code)]
fn sid(n: u32) -> SurfaceId {
    let client = opale_scene::registre::ClientId(0);
    REGISTRE.with_borrow_mut(|r| {
        r.resolve(client, n)
            .unwrap_or_else(|| r.open(client, n).unwrap())
    })
}

/// La couche `n` du client `client` : toujours la même pour un numéro.
#[allow(dead_code)]
fn lid_of(client: u32, n: u32) -> LayerId {
    let client = opale_scene::registre::ClientId(client);
    REGISTRE.with_borrow_mut(|r| {
        r.layer(client, n)
            .unwrap_or_else(|| r.open_layer(client, n).unwrap())
    })
}

/// La couche `n` : du client d'essai 0.
#[allow(dead_code)]
fn lid(n: u32) -> LayerId {
    lid_of(0, n)
}

#[test]
fn the_time_of_the_caller_is_not_charged_to_the_host() {
    // L'échéance d'une opération compte le temps passé à attendre l'hôte,
    // pas celui que l'appelant laisse filer entre deux appels : une image
    // ouverte, laissée là, puis reprise bien plus tard face à un hôte
    // rapide, ne perd pas la carte.
    let scene = scene();
    let frame = scene.frame();
    let pass = &frame.passes[0];
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.transport().tick = 1_000;
    carte.begin(pass.clip, pass.clear).unwrap();
    carte.end().unwrap();
    // L'appelant s'attarde : sans `present`, puis une autre passe.
    carte.transport().clock += 5_000_000;
    carte.begin(pass.clip, pass.clear).unwrap();
    carte.end().unwrap();
    carte.transport().clock += 5_000_000;
    carte.present().unwrap();
    assert!(!carte.lost());
    // De même entre une image abandonnée tard et la suivante.
    carte.begin(pass.clip, pass.clear).unwrap();
    carte.transport().clock += 5_000_000;
    carte.abandon();
    assert!(!carte.lost());
    render(&mut carte, &scene.frame()).unwrap();
}

/// Les zones d'une copie de l'écran vers un tampon : le tampon, puis pour
/// chaque zone (décalage, pixels par ligne, x, y, largeur, hauteur).
fn copied(command: &[u8]) -> (u64, Vec<(u64, u32, Rect)>) {
    let wide = |at: usize| u64::from_le_bytes(command[at..at + 8].try_into().unwrap());
    let zones = command[48..]
        .chunks_exact(56)
        .map(|r| {
            let at = |i| word(r, i);
            let zone = Rect::new(at(8).cast_signed(), at(9).cast_signed(), at(11), at(12));
            (u64::from(at(0)) | u64::from(at(1)) << 32, at(2), zone)
        })
        .collect::<Vec<_>>();
    assert_eq!(wide(40), zones.len() as u64);
    (wide(28), zones)
}

/// La dernière copie vers un tampon reçue depuis ce rang du journal.
fn last_copy(carte: &mut CarteVulkan<&mut Docile>, since: usize) -> (u64, Vec<(u64, u32, Rect)>) {
    copied(
        carte
            .transport()
            .of(VK_COMMAND_TYPE_vkCmdCopyImageToBuffer_EXT, since)
            .last()
            .expect("aucune copie"),
    )
}

/// Rend l'image de la scène et la dit rendue ; rend le rang d'avant. Les
/// sorties d'avant ont été lues.
fn show(carte: &mut CarteVulkan<&mut Docile>, scene: &mut Scene) -> usize {
    let read: Vec<u32> = carte.outputs().collect();
    for resource in read {
        assert!(carte.release_output(resource));
    }
    show_unread(carte, scene)
}

fn show_unread(carte: &mut CarteVulkan<&mut Docile>, scene: &mut Scene) -> usize {
    let since = carte.transport().log.len();
    render(carte, &scene.frame()).unwrap();
    scene.done();
    since
}

#[test]
fn each_output_receives_from_the_card_only_the_zones_it_lacks() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    let held = carte.used();
    assert_eq!(carte.stride(), 256, "32 pixels de 4 octets, arrondis");
    assert_eq!((carte.output(), carte.outputs().count()), (None, 0));
    carte.open_outputs(2).unwrap();
    // 32 lignes de 256 octets, arrondies à la page par l'hôte, deux fois.
    assert_eq!(carte.used() - held, 2 * 8192);
    let resources: Vec<u32> = carte.outputs().collect();
    assert_eq!(resources, [0x101, 0x102]);
    assert_eq!(carte.output(), None, "rien de montré encore");
    assert_eq!(carte.transport().exported.len(), 2);

    let whole = Rect::new(0, 0, 32, 32);
    let mut scene = scene();
    // Première image : la première sortie reçoit tout l'écran.
    let since = show(&mut carte, &mut scene);
    let (first, zones) = last_copy(&mut carte, since);
    assert_eq!(zones, [(0, 64, whole)]);
    assert_eq!(carte.output(), Some(0x101));
    // Deuxième : la seconde n'a jamais servi, elle reçoit tout aussi.
    let small = Rect::new(4, 4, 8, 8);
    scene.damage(lid(2), Rect::new(0, 0, 8, 8)).unwrap();
    let since = show(&mut carte, &mut scene);
    let (second, zones) = last_copy(&mut carte, since);
    assert_ne!(first, second);
    assert_eq!(zones, [(0, 64, whole)]);
    assert_eq!(carte.output(), Some(0x102));
    // Troisième : la première a manqué l'image d'avant et celle-ci.
    scene
        .damage(LayerId::system(3), Rect::new(0, 0, 8, 8))
        .unwrap();
    let since = show(&mut carte, &mut scene);
    let (third, zones) = last_copy(&mut carte, since);
    assert_eq!(third, first);
    assert_eq!(
        zones,
        [
            (4 * 256 + 4 * 4, 64, small),
            (16 * 256 + 16 * 4, 64, Rect::new(16, 16, 8, 8))
        ]
    );
    assert_eq!(carte.output(), Some(0x101));
    // Une image vide ne touche à rien, et la sortie reste la même.
    let since = show(&mut carte, &mut scene);
    assert_eq!(carte.transport().log.len(), since);
    assert_eq!(carte.output(), Some(0x101));
    carte.close().unwrap();
}

#[test]
fn an_image_that_fails_leaves_its_zones_to_every_output() {
    // Une image complète sur chaque sortie, puis une image refusée par
    // l'hôte à chaque rang : la sortie montrée ne change pas, et l'image
    // suivante recopie la zone.
    for rank in 0..64 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.open_outputs(2).unwrap();
        let mut scene = scene();
        show(&mut carte, &mut scene);
        scene.damage(lid(2), Rect::new(0, 0, 8, 8)).unwrap();
        show(&mut carte, &mut scene);
        scene.damage(lid(2), Rect::new(0, 0, 8, 8)).unwrap();
        arm(&mut carte, rank);
        let failed = render(&mut carte, &scene.frame()).is_err();
        disarm(&mut carte);
        if !failed {
            assert!(rank >= 5, "l'image n'a pas été refusée au rang {rank}");
            return;
        }
        assert_eq!(carte.output(), Some(0x102), "rang {rank}");
        // La scène a tout oublié de sa zone : la sortie, non.
        scene.done();
        scene
            .damage(LayerId::system(3), Rect::new(0, 0, 1, 1))
            .unwrap();
        let since = show(&mut carte, &mut scene);
        let (_, zones) = last_copy(&mut carte, since);
        let missing = zones
            .iter()
            .any(|(_, _, z)| z.contains(&Rect::new(4, 4, 8, 8)));
        assert!(missing, "rang {rank} : {zones:?}");
        assert_eq!(carte.output(), Some(0x101), "rang {rank}");
        carte.close().unwrap();
    }
    panic!("l'image échoue sans fin");
}

#[test]
fn outputs_are_judged_like_everything_else() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    assert_eq!(carte.open_outputs(0), Err(CarteError::Size));
    assert_eq!(
        carte.open_outputs(opale_vulkan::MAX_OUTPUTS + 1),
        Err(CarteError::Size)
    );
    carte.begin(Rect::new(0, 0, 32, 32), 0).unwrap();
    assert_eq!(carte.open_outputs(1), Err(CarteError::Sequence));
    carte.end().unwrap();
    assert_eq!(carte.open_outputs(1), Err(CarteError::Sequence));
    carte.present().unwrap();
    assert_eq!(carte.transport().exported.len(), 0);
    carte.open_outputs(1).unwrap();
    assert_eq!(carte.open_outputs(1), Err(CarteError::Sequence), "une fois");
    // Une seule sortie : c'est toujours elle.
    for _ in 0..2 {
        carte.begin(Rect::new(0, 0, 32, 32), 0).unwrap();
        carte.end().unwrap();
        carte.present().unwrap();
        assert_eq!(carte.output(), Some(0x101));
        assert_eq!(
            carte.begin(Rect::new(0, 0, 32, 32), 0),
            Err(CarteError::Sequence)
        );
        assert!(carte.release_output(0x101));
    }
    drop(carte);

    // Le même numéro pour deux sorties, ou le numéro nul : l'hôte ment.
    for (same, count) in [(0x100, 2), (0, 1)] {
        let mut host = Docile::new();
        host.same_resource = Some(same);
        let mut carte = open(&mut host);
        assert_eq!(carte.open_outputs(count), Err(CarteError::Device));
        assert_eq!(carte.outputs().count(), 0);
    }

    // Le budget : l'écran, son relais et le transfert y tiennent, une
    // sortie aussi, pas deux ; ce qui est refusé n'est pas compté.
    let mut host = Docile::new();
    let mut carte =
        CarteVulkan::new(&mut host, 32, 32, STAGING, 8192 + STAGING as u64 + 8192).unwrap();
    let since = carte.transport().log.len();
    for _ in 0..3 {
        assert_eq!(carte.open_outputs(2), Err(CarteError::Budget));
    }
    assert_eq!(carte.transport().log.len(), since, "rien n'est créé");
    assert_eq!(carte.transport().exported.len(), 0);
    assert_eq!(carte.used(), 8192 + STAGING as u64);
    // Refusée sans rien laisser : une ouverture plus petite passe.
    carte.open_outputs(1).unwrap();
    carte.close().unwrap();

    // Refusée après avoir exporté : rien ne se rend un à un, et rien de
    // plus n'est tenté jusqu'à la fermeture.
    let mut host = Docile::new();
    host.same_resource = Some(0x100);
    let mut carte = open(&mut host);
    assert_eq!(carte.open_outputs(2), Err(CarteError::Device));
    let held = carte.transport().exported.len();
    for _ in 0..3 {
        assert_eq!(carte.open_outputs(1), Err(CarteError::Sequence));
    }
    assert_eq!(carte.transport().exported.len(), held);
    carte.close().unwrap();

    // Un tampon annoncé plus petit que l'image : la carte écrirait au-delà.
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.transport().buffer_missing = 4096;
    assert_eq!(carte.open_outputs(1), Err(CarteError::Device));
    assert_eq!(carte.transport().exported.len(), 0);
    carte.close().unwrap();

    // Sans réponse du porteur, la carte est perdue : plus rien ne part.
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    // Création du tampon, exigences, mémoire, liaison, puis l'exportation.
    carte.transport().fail_at = Some(4);
    assert_eq!(carte.open_outputs(1), Err(CarteError::Device));
    assert!(carte.lost());
    carte.close().unwrap();
    assert_eq!(host.after_timeout, 0);
}

/// Une sortie remise au détenteur de l'écran ne se réécrit pas avant qu'il
/// l'ait rendue : la carte refuse l'image avant de la commencer.
#[test]
fn an_output_still_being_read_is_never_written() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.open_outputs(2).unwrap();
    let mut scene = scene();
    let damage = |scene: &mut Scene| scene.damage(lid(2), Rect::new(0, 0, 8, 8)).unwrap();
    show_unread(&mut carte, &mut scene);
    damage(&mut scene);
    show_unread(&mut carte, &mut scene);
    // Les deux sont dehors.
    assert!(!carte.output_ready());
    damage(&mut scene);
    let since = carte.transport().log.len();
    assert!(render(&mut carte, &scene.frame()).is_err());
    let copies = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkCmdCopyImageToBuffer_EXT, since)
        .len();
    assert_eq!(copies, 0, "sortie réécrite pendant qu'on la lit");
    assert_eq!(carte.output(), Some(0x102));
    // La seconde rendue sert, même si la première vient avant elle.
    assert!(!carte.release_output(0x999), "inconnue");
    assert!(!carte.output_ready());
    assert!(carte.release_output(0x102));
    assert!(carte.output_ready());
    show_unread(&mut carte, &mut scene);
    assert_eq!(carte.output(), Some(0x102));
    assert!(!carte.output_ready());
    assert!(carte.release_output(0x101));
    damage(&mut scene);
    show(&mut carte, &mut scene);
    assert_eq!(carte.output(), Some(0x101));
    carte.close().unwrap();
}

/// Les zones d'une copie du transfert vers une image : l'image, et sa zone.
fn filled(command: &[u8]) -> (u64, Rect) {
    let image = u64::from(word(command, 6)) | u64::from(word(command, 7)) << 32;
    let zone = &command[command.len() - 56..];
    let at = |i| word(zone, i);
    (
        image,
        Rect::new(at(8).cast_signed(), at(9).cast_signed(), at(11), at(12)),
    )
}

#[test]
fn a_wipe_covers_every_image_the_card_holds_before_giving_it_back() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.open_outputs(2).unwrap();
    let held = carte.used();
    let mut scene = scene();
    carte.upload(sid(1), 8, 8, &[7; 64]).unwrap();
    carte.upload(SurfaceId::system(2), 8, 8, &[7; 64]).unwrap();
    show(&mut carte, &mut scene);
    // Une sortie encore lue : rien ne part.
    let since = carte.transport().log.len();
    assert_eq!(carte.wipe(), Err(CarteError::Sequence));
    assert_eq!(carte.transport().log.len(), since);
    for resource in [0x101, 0x102] {
        assert!(carte.release_output(resource));
    }
    let mapped = carte.transport().mapped.clone();
    let dirty = |memory: &Rc<RefCell<Vec<u8>>>| memory.borrow().contains(&7);
    assert!(mapped.iter().any(dirty), "l'échange porte des pixels");
    carte.wipe().unwrap();
    assert!(!mapped.iter().any(dirty), "l'échange est effacé");
    assert_eq!(carte.used(), held, "surfaces rendues");
    assert_eq!((carte.surface(sid(1)), carte.output()), (None, None));
    let whole = Rect::new(0, 0, 32, 32);
    let copies: Vec<(u64, Rect)> = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT, since)
        .iter()
        .map(|c| filled(c))
        .collect();
    let surface = Rect::new(0, 0, 8, 8);
    assert_eq!(copies.len(), 2);
    assert!(copies.iter().all(|(_, zone)| *zone == surface));
    assert_ne!(copies[0].0, copies[1].0);
    let outputs: Vec<_> = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkCmdCopyImageToBuffer_EXT, since)
        .iter()
        .map(|c| copied(c))
        .collect();
    assert_eq!(outputs.len(), 2);
    assert_ne!(outputs[0].0, outputs[1].0);
    assert!(outputs.iter().all(|(_, zones)| zones == &[(0, 64, whole)]));
    let count =
        |carte: &mut CarteVulkan<&mut Docile>, kind| carte.transport().of(kind, since).len();
    // Le relais et l'écran, chacun une fois, tout entiers et en noir.
    let targets = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkCreateFramebuffer_EXT, 0)
        .iter()
        .map(|c| c[c.len() - 8..].to_vec())
        .collect::<Vec<_>>();
    assert_eq!(targets.len(), 2);
    let passes = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkCmdBeginRenderPass_EXT, since);
    assert_eq!(passes.len(), 2);
    for target in &targets {
        let into = |pass: &&&[u8]| pass.windows(8).any(|w| w == target);
        assert_eq!(passes.iter().filter(into).count(), 1, "une passe chacun");
    }
    let painted = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkCmdPushConstants_EXT, since);
    assert_eq!(painted.len(), 2);
    let black: Vec<u8> = [0.0_f32, 0.0, 0.0, 1.0]
        .iter()
        .flat_map(|c| c.to_le_bytes())
        .collect();
    let quad: Vec<u8> = [-1.0_f32, -1.0, 2.0, 2.0]
        .iter()
        .flat_map(|c| c.to_le_bytes())
        .collect();
    for block in &painted {
        assert!(block.windows(16).any(|w| w == black), "noir opaque");
        assert!(block.windows(16).any(|w| w == quad), "tout l'écran");
    }
    // Les commandes, effacées une fois, après la dernière.
    let log = carte.transport().log.len();
    assert_eq!(carte.transport().scrubs, [log]);
    // Et deux images détruites, une fois finies.
    assert_eq!(count(&mut carte, VK_COMMAND_TYPE_vkDestroyImage_EXT), 2);
    // Une image ensuite refait toute sa sortie.
    carte.blank(sid(1), 8, 8).unwrap();
    carte.blank(SurfaceId::system(2), 8, 8).unwrap();
    scene.repaint();
    let since = show(&mut carte, &mut scene);
    assert_eq!(last_copy(&mut carte, since).1, [(0, 64, whole)]);
    carte.close().unwrap();
}

/// Une surface oubliée est recouverte avant d'être rendue à l'hôte.
#[test]
fn a_forgotten_surface_is_covered_before_it_is_destroyed() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[7; 64]).unwrap();
    let mapped = carte.transport().mapped.clone();
    let since = carte.transport().log.len();
    carte.forget(sid(1));
    assert!(mapped.iter().all(|m| !m.borrow().contains(&7)));
    let covers = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT, since);
    assert_eq!(covers.len(), 1);
    assert_eq!(filled(covers[0]).1, Rect::new(0, 0, 8, 8));
    let kinds: Vec<u32> = carte.transport().log[since..]
        .iter()
        .map(|c| word(c, 0))
        .collect();
    let at = |kind: i32| kinds.iter().position(|k| *k == kind.cast_unsigned());
    assert!(
        at(VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT) < at(VK_COMMAND_TYPE_vkDestroyImage_EXT)
    );
}

/// Le rang des commandes de cette sorte, depuis `since`.
fn ranks(carte: &mut CarteVulkan<&mut Docile>, kind: i32, since: usize) -> Vec<usize> {
    let log = &carte.transport().log;
    (since..log.len())
        .filter(|at| word(&log[*at], 0) == kind.cast_unsigned())
        .collect()
}

/// Oubliée pendant que la carte s'en sert, une surface est recouverte aussi, et
/// la mémoire où son client la peignait : après le travail en cours, avant
/// d'être détruites.
#[test]
fn a_surface_forgotten_while_in_use_is_covered_before_it_is_destroyed() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    shared(&mut carte);
    carte.upload(sid(2), 16, 8, &[7; 128]).unwrap();
    let whole = Rect::new(0, 0, 8, 8);
    carte.begin(whole, 0).unwrap();
    let since = carte.transport().log.len();
    carte.forget(sid(1));
    carte.forget(sid(2));
    carte.end().unwrap();
    carte.present().unwrap();
    assert!(carte.sound());
    let zones: Vec<Rect> = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT, since)
        .iter()
        .map(|cover| filled(cover).1)
        .collect();
    assert_eq!(zones.len(), 2);
    assert!(zones.contains(&whole) && zones.contains(&Rect::new(0, 0, 16, 8)));
    let covers = ranks(
        &mut carte,
        VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT,
        since,
    );
    let zeros = ranks(&mut carte, VK_COMMAND_TYPE_vkCmdFillBuffer_EXT, since);
    let submits = ranks(&mut carte, VK_COMMAND_TYPE_vkQueueSubmit_EXT, since);
    let images = ranks(&mut carte, VK_COMMAND_TYPE_vkDestroyImage_EXT, since);
    let buffers = ranks(&mut carte, VK_COMMAND_TYPE_vkDestroyBuffer_EXT, since);
    assert_eq!((submits.len(), images.len(), buffers.len()), (2, 2, 1));
    assert_eq!(zeros.len(), 1);
    // L'image du bureau part d'abord ; puis tout est recouvert d'un seul
    // travail, et détruit une fois celui-ci fini.
    assert!(
        covers
            .iter()
            .chain(&zeros)
            .all(|at| (submits[0]..submits[1]).contains(at))
    );
    assert!(images.iter().chain(&buffers).all(|at| *at > submits[1]));
    let mapped = carte.transport().mapped.clone();
    assert!(mapped.iter().all(|m| !m.borrow().contains(&7)));
    carte.close().unwrap();
}

/// Tant que l'hôte refuse de la recouvrir, une surface oubliée n'est pas
/// détruite et la carte ne sert plus ; dès qu'il accepte, elle l'est dans
/// l'ordre, une fois.
#[test]
fn a_surface_never_covered_is_never_destroyed() {
    for busy in [false, true] {
        for rank in 0..64 {
            let mut host = Docile::new();
            let mut carte = open(&mut host);
            carte.upload(sid(1), 8, 8, &[7; 64]).unwrap();
            if busy {
                carte.begin(Rect::new(0, 0, 8, 8), 0).unwrap();
            }
            let since = carte.transport().log.len();
            arm(&mut carte, rank);
            carte.forget(sid(1));
            if busy {
                let _ = carte.end().and_then(|()| carte.present());
            }
            disarm(&mut carte);
            let refused = !carte.sound();
            if refused {
                let done = ranks(&mut carte, VK_COMMAND_TYPE_vkDestroyImage_EXT, since);
                assert_eq!(done, [], "{busy} {rank}");
            }
            // La suite s'en remet.
            carte.blank(sid(2), 4, 4).unwrap();
            let gone = ranks(&mut carte, VK_COMMAND_TYPE_vkDestroyImage_EXT, since);
            assert_eq!(gone.len(), 1, "{busy} {rank}");
            let covered = carte
                .transport()
                .of(VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT, since)
                .iter()
                .any(|cover| filled(cover).1 == Rect::new(0, 0, 8, 8));
            assert!(covered, "{busy} {rank}");
            let submits = ranks(&mut carte, VK_COMMAND_TYPE_vkQueueSubmit_EXT, since);
            assert!(submits.iter().any(|at| *at < gone[0]), "{busy} {rank}");
            carte.close().unwrap();
            if !refused {
                assert!(rank > 3, "{busy} {rank}");
                break;
            }
            assert!(rank < 63, "échoue sans fin");
        }
    }
}

/// Un oubli que l'hôte refuse se voit : la surface n'est pas dite recouverte.
#[test]
fn a_forget_refused_leaves_the_card_unsound() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.upload(sid(1), 8, 8, &[7; 64]).unwrap();
    assert!(carte.sound());
    arm(&mut carte, 0);
    carte.forget(sid(1));
    disarm(&mut carte);
    assert!(!carte.sound());
}

/// Des commandes qui ne s'effacent pas : l'oubli n'est pas dit fait.
#[test]
fn commands_left_in_the_ring_refuse_the_wipe() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.transport().scrub_answer = Err(opale_vulkan::TransportError::Memory);
    assert!(carte.wipe().is_err());
    assert_eq!(carte.wipe(), Err(CarteError::Lost));
}

/// Refusé en route, l'effacement n'est jamais dit fait, et rien n'est
/// oublié de ce qui reste à détruire.
#[test]
fn a_wipe_refused_anywhere_is_not_said_done() {
    for rank in 0..128 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.open_outputs(1).unwrap();
        carte.upload(sid(1), 8, 8, &[7; 64]).unwrap();
        arm(&mut carte, rank);
        let refused = carte.wipe().is_err();
        disarm(&mut carte);
        if !refused {
            assert!(rank >= 4, "pas refusé au rang {rank}");
            return;
        }
        if !carte.lost() {
            carte.close().unwrap();
        }
    }
    panic!("l'effacement échoue sans fin");
}

/// Une surface de 8 × 8 et sa mémoire partagée.
fn shared(carte: &mut CarteVulkan<&mut Docile>) -> Partagee {
    carte.blank(sid(1), 8, 8).unwrap();
    carte.share(sid(1)).unwrap()
}

fn abime(tampon: u32, zone: Rect) -> Abime {
    Abime {
        surface: sid(1),
        tampon,
        zone,
    }
}

/// La mémoire prêtée est neuve, à zéro avant d'être vue, et comptée.
#[test]
fn a_shared_memory_is_cleared_then_lent_and_counted() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.blank(sid(1), 8, 8).unwrap();
    let (before, since) = (carte.used(), carte.transport().log.len());
    let place = carte.share(sid(1)).unwrap();
    assert_eq!((place.stride, place.step), (64, 4096));
    let lent = carte.transport().lent.clone();
    assert_eq!(lent.len(), 1);
    assert_eq!((lent[0].0, lent[0].2), (place.resource, 8192));
    let fills = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkCmdFillBuffer_EXT, since);
    assert_eq!(fills.len(), 1);
    let fill: Vec<u32> = (6..11).map(|i| word(fills[0], i)).collect();
    assert_eq!(fill, [0, 0, 8192, 0, 0], "tout, à zéro");
    // Ces zéros sont visibles de l'hôte (0x2000 lire, 0x4000 écrire) avant que
    // la mémoire soit prêtée : la fin du travail seule ne le garantit pas.
    let barriers = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT, since);
    let words = |b: &[u8]| -> Vec<u32> { (0..b.len() / 4).map(|i| word(b, i)).collect() };
    let seen = barriers
        .iter()
        .filter(|b| words(b).windows(2).any(|w| w == [0x1000, 0x6000]));
    assert_eq!(seen.count(), 1, "zéros prêtés sans barrière");
    assert_eq!(carte.used(), before + 8192);
    assert_eq!(carte.share(sid(1)), Err(CarteError::Sequence));
    assert_eq!(carte.share(sid(2)), Err(CarteError::UnknownSurface));
    carte.blank(SurfaceId::system(2), 8, 8).unwrap();
    assert_eq!(
        carte.share(SurfaceId::system(2)),
        Err(CarteError::UnknownSurface)
    );
    assert!(carte.sound());
    carte.close().unwrap();
    assert!(host.lent.is_empty(), "reprise à la fermeture");
}

/// Les zones prises partent avec l'image qui suit : aucun aller-retour de
/// plus, et chacune vient de son tampon, à sa place.
#[test]
fn painted_zones_travel_with_the_next_image() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    let place = shared(&mut carte);
    let trips = |carte: &mut CarteVulkan<&mut Docile>, zones: &[Abime]| {
        let before = carte.transport().trips;
        carte.absorb(zones, false).unwrap();
        carte.begin(Rect::new(0, 0, 32, 32), 0).unwrap();
        carte.end().unwrap();
        carte.present().unwrap();
        carte.transport().trips - before
    };
    let bare = trips(&mut carte, &[]);
    let since = carte.transport().log.len();
    let zones = [
        abime(0, Rect::new(2, 3, 4, 2)),
        abime(1, Rect::new(0, 0, 8, 8)),
    ];
    assert_eq!(trips(&mut carte, &zones), bare);
    let of = |carte: &mut CarteVulkan<&mut Docile>, kind| -> Vec<Vec<u8>> {
        let found = carte.transport().of(kind, since);
        found.into_iter().map(<[u8]>::to_vec).collect()
    };
    let copies = of(&mut carte, VK_COMMAND_TYPE_vkCmdCopyBufferToImage_EXT);
    let taken: Vec<[u32; 9]> = copies
        .iter()
        .map(|c| {
            let last = c.len() / 4;
            // Décalage, pas et hauteur, puis l'origine et l'étendue.
            [14, 13, 12, 6, 5, 4, 3, 2, 1].map(|i| word(c, last - i))
        })
        .collect();
    let second = u32::try_from(place.step).unwrap();
    assert_eq!(
        taken,
        [
            [3 * 64 + 8, 0, 16, 2, 3, 0, 4, 2, 1],
            [second, 0, 16, 0, 0, 0, 8, 8, 1]
        ]
    );
    // L'image garde le reste : de la lecture à la copie, et retour.
    let barriers = of(&mut carte, VK_COMMAND_TYPE_vkCmdPipelineBarrier_EXT);
    assert_eq!(layouts(&barriers[0]), (5, 7));
    assert_eq!(layouts(&barriers[1]), (7, 5));
    assert_eq!(of(&mut carte, VK_COMMAND_TYPE_vkQueueSubmit_EXT).len(), 1);
    carte.close().unwrap();
}

/// Sans image à suivre, la copie est finie au retour.
#[test]
fn a_zone_taken_alone_is_done_when_said() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    shared(&mut carte);
    let since = carte.transport().log.len();
    carte
        .absorb(&[abime(0, Rect::new(0, 0, 8, 8))], true)
        .unwrap();
    assert!(!carte.transport().running && !carte.transport().recording);
    let submits = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkQueueSubmit_EXT, since);
    assert_eq!(submits.len(), 1);
}

#[test]
fn a_zone_that_is_not_the_client_s_is_refused_without_a_command() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    shared(&mut carte);
    carte.blank(sid(2), 8, 8).unwrap();
    let whole = Rect::new(0, 0, 8, 8);
    let other = Abime {
        surface: sid(2),
        ..abime(0, whole)
    };
    let since = carte.transport().log.len();
    for (bad, why) in [
        (abime(2, whole), CarteError::Bounds),
        (abime(0, Rect::new(1, 0, 8, 1)), CarteError::Bounds),
        (abime(0, Rect::new(0, -1, 1, 2)), CarteError::Bounds),
        (abime(0, Rect::new(0, 0, 1, 0)), CarteError::Bounds),
        (other, CarteError::UnknownSurface),
    ] {
        assert_eq!(carte.absorb(&[abime(0, whole), bad], true), Err(why));
    }
    assert_eq!(carte.transport().log.len(), since);
    carte.begin(whole, 0).unwrap();
    assert_eq!(
        carte.absorb(&[abime(0, whole)], true),
        Err(CarteError::Sequence)
    );
}

/// Oubliée ou effacée : reprise à son client (l'hôte d'essai le juge avant
/// tout effacement), mise à zéro, puis détruite, et rendue au budget.
#[test]
fn a_shared_memory_is_taken_back_cleared_and_destroyed() {
    for wipe in [false, true] {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        let before = carte.used();
        shared(&mut carte);
        let since = carte.transport().log.len();
        if wipe {
            carte.wipe().unwrap();
        } else {
            carte.forget(sid(1));
        }
        assert!(carte.sound() && carte.transport().lent.is_empty());
        assert_eq!(carte.used(), before);
        let count =
            |carte: &mut CarteVulkan<&mut Docile>, kind| carte.transport().of(kind, since).len();
        assert_eq!(count(&mut carte, VK_COMMAND_TYPE_vkCmdFillBuffer_EXT), 1);
        assert_eq!(count(&mut carte, VK_COMMAND_TYPE_vkDestroyBuffer_EXT), 1);
        assert_eq!(count(&mut carte, VK_COMMAND_TYPE_vkFreeMemory_EXT), 2);
        carte.close().unwrap();
    }
}

/// Rendue par son client : reprise, mise à zéro, détruite ; l'image reste.
#[test]
fn a_shared_memory_given_back_is_cleared_and_destroyed_alone() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.blank(sid(1), 8, 8).unwrap();
    assert_eq!(carte.unshare(sid(1)), Err(CarteError::UnknownSurface));
    let before = carte.used();
    carte.share(sid(1)).unwrap();
    let since = carte.transport().log.len();
    carte.begin(Rect::new(0, 0, 8, 8), 0).unwrap();
    assert_eq!(carte.unshare(sid(1)), Err(CarteError::Sequence));
    carte.end().unwrap();
    carte.present().unwrap();
    carte.unshare(sid(1)).unwrap();
    assert!(carte.sound() && carte.transport().lent.is_empty());
    assert_eq!(
        (carte.used(), carte.surface(sid(1))),
        (before, Some((8, 8)))
    );
    for (kind, count) in [
        (VK_COMMAND_TYPE_vkCmdFillBuffer_EXT, 1),
        (VK_COMMAND_TYPE_vkDestroyBuffer_EXT, 1),
        (VK_COMMAND_TYPE_vkFreeMemory_EXT, 1),
    ] {
        assert_eq!(carte.transport().of(kind, since).len(), count);
    }
    carte.share(sid(1)).unwrap();
    // Pas reprise : la carte est perdue, plus rien n'est demandé.
    carte.transport().recall_answer = Err(opale_vulkan::TransportError::Refused);
    let since = carte.transport().log.len();
    assert!(carte.unshare(sid(1)).is_err() && carte.lost());
    carte.close().unwrap();
    assert_eq!(host.log.len(), since);
}

/// Un échec en route : rien ne reste chez l'hôte une fois la carte fermée, et
/// la mémoire n'est jamais comptée deux fois.
#[test]
fn a_give_back_that_fails_anywhere_leaves_nothing_behind() {
    for rank in 0..64 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.blank(sid(1), 8, 8).unwrap();
        let before = carte.used();
        carte.share(sid(1)).unwrap();
        arm(&mut carte, rank);
        carte.transport().panne = Panne::Vk(-2);
        let refused = carte.unshare(sid(1)).is_err();
        disarm(&mut carte);
        assert!(!carte.lost() && carte.transport().lent.is_empty());
        let _ = carte.blank(sid(2), 4, 4);
        carte.forget(sid(2));
        assert_eq!(carte.used(), before, "rang {rank}");
        carte.close().unwrap();
        let count = |kind| host.of(kind, 0).len();
        assert_eq!(
            count(VK_COMMAND_TYPE_vkCreateBuffer_EXT),
            count(VK_COMMAND_TYPE_vkDestroyBuffer_EXT),
            "rang {rank}"
        );
        if !refused {
            assert!(rank > 2, "rang {rank}");
            return;
        }
    }
    panic!("échoue sans fin");
}

/// Tant que la carte refuse de l'effacer, une mémoire rendue n'est ni détruite ni
/// décomptée, même à la fermeture ; dès qu'elle accepte, elle est effacée, puis
/// détruite, une fois.
#[test]
fn a_memory_given_back_is_never_destroyed_before_it_is_erased() {
    for closing in [false, true] {
        for rank in 0..64 {
            let mut host = Docile::new();
            let mut carte = open(&mut host);
            shared(&mut carte);
            let held = carte.used();
            let since = carte.transport().log.len();
            arm(&mut carte, rank);
            let refused = carte.unshare(sid(1)).is_err();
            if !refused {
                assert!(rank > 2, "rang {rank}");
                break;
            }
            assert!(!carte.sound() && !carte.lost());
            // Une seconde fois, au premier résultat de la suite.
            arm(&mut carte, 0);
            if closing {
                assert!(carte.close().is_err());
                assert_eq!(host.of(VK_COMMAND_TYPE_vkDestroyBuffer_EXT, since).len(), 0);
                assert_eq!(host.of(VK_COMMAND_TYPE_vkFreeMemory_EXT, since).len(), 0);
                continue;
            }
            assert!(carte.blank(sid(2), 4, 4).is_err());
            for kind in [
                VK_COMMAND_TYPE_vkDestroyBuffer_EXT,
                VK_COMMAND_TYPE_vkFreeMemory_EXT,
            ] {
                assert_eq!(ranks(&mut carte, kind, since), [], "rang {rank}");
            }
            assert_eq!(carte.used(), held, "rang {rank}");
            disarm(&mut carte);
            carte.blank(sid(2), 4, 4).unwrap();
            let gone = ranks(&mut carte, VK_COMMAND_TYPE_vkDestroyBuffer_EXT, since);
            assert_eq!(gone.len(), 1, "rang {rank}");
            // Le dernier effacement, puis son travail, puis la destruction.
            let zeros = ranks(&mut carte, VK_COMMAND_TYPE_vkCmdFillBuffer_EXT, since);
            let last = *zeros.last().unwrap();
            let submits = ranks(&mut carte, VK_COMMAND_TYPE_vkQueueSubmit_EXT, since);
            assert!(submits.iter().any(|at| last < *at && *at < gone[0]));
            carte.close().unwrap();
            assert!(rank < 63, "échoue sans fin");
        }
    }
}

/// Une reprise refusée : la carte est perdue, rien n'est effacé ni détruit.
#[test]
fn a_memory_the_driver_does_not_take_back_loses_the_card() {
    for wipe in [false, true] {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        shared(&mut carte);
        carte.transport().recall_answer = Err(opale_vulkan::TransportError::Refused);
        let since = carte.transport().log.len();
        if wipe {
            assert!(carte.wipe().is_err());
        } else {
            carte.forget(sid(1));
        }
        assert!(carte.lost() && !carte.sound());
        carte.close().unwrap();
        assert_eq!(host.log.len(), since);
        assert_eq!(host.after_timeout, 0);
    }
}

/// Oubliée pendant une image que la carte dessine encore : reprise aussitôt,
/// détruite seulement après.
#[test]
fn a_shared_surface_forgotten_during_an_image_is_destroyed_afterwards() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    shared(&mut carte);
    let whole = Rect::new(0, 0, 8, 8);
    carte.absorb(&[abime(0, whole)], false).unwrap();
    carte.begin(whole, 0).unwrap();
    let since = carte.transport().log.len();
    carte.forget(sid(1));
    assert!(carte.transport().lent.is_empty());
    assert_eq!(carte.transport().log.len(), since);
    carte.end().unwrap();
    carte.present().unwrap();
    let freed = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkDestroyBuffer_EXT, since);
    assert_eq!(freed.len(), 1);
    carte.close().unwrap();
}

/// Refusé où que ce soit, le partage laisse la surface telle quelle, rien chez
/// l'hôte, et la carte sert encore.
#[test]
fn a_share_refused_anywhere_leaves_the_surface() {
    for rank in 0..64 {
        let mut host = Docile::new();
        let mut carte = open(&mut host);
        carte.blank(sid(1), 8, 8).unwrap();
        let before = carte.used();
        carte.transport().panne = Panne::Vk(-2);
        arm(&mut carte, rank);
        carte.transport().panne = Panne::Vk(-2);
        let refused = carte.share(sid(1)).is_err();
        disarm(&mut carte);
        assert!(!carte.lost(), "rang {rank}");
        if !refused {
            assert!(rank > 5, "rang {rank}");
            return;
        }
        assert_eq!(
            (carte.used(), carte.surface(sid(1))),
            (before, Some((8, 8)))
        );
        carte.share(sid(1)).unwrap();
        carte.close().unwrap();
        let count = |kind| host.of(kind, 0).len();
        assert_eq!(
            count(VK_COMMAND_TYPE_vkCreateBuffer_EXT),
            count(VK_COMMAND_TYPE_vkDestroyBuffer_EXT),
            "rang {rank}"
        );
    }
    panic!("le partage échoue sans fin");
}

/// Le pilote n'en veut pas : c'est un budget épuisé, et tout est rendu.
#[test]
fn a_share_the_driver_refuses_gives_everything_back() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    carte.blank(sid(1), 8, 8).unwrap();
    let before = carte.used();
    carte.transport().lend_answer = Err(opale_vulkan::TransportError::Refused);
    let since = carte.transport().log.len();
    assert_eq!(carte.share(sid(1)), Err(CarteError::Budget));
    let freed = carte
        .transport()
        .of(VK_COMMAND_TYPE_vkFreeMemory_EXT, since);
    assert_eq!(freed.len(), 1);
    assert!(carte.sound());
    assert_eq!(carte.used(), before);
    // Sans réponse, l'hôte n'est plus connu.
    carte.transport().lend_answer = Err(opale_vulkan::TransportError::Timeout);
    assert_eq!(carte.share(sid(1)), Err(CarteError::Device));
    assert!(carte.lost());
}

/// Une surface d'une autre taille prend la place de l'ancienne, dont la
/// mémoire est reprise.
#[test]
fn a_replaced_surface_loses_its_shared_memory() {
    let mut host = Docile::new();
    let mut carte = open(&mut host);
    shared(&mut carte);
    carte.blank(sid(1), 8, 8).unwrap();
    assert_eq!(carte.transport().lent.len(), 1, "même taille : gardée");
    carte.blank(sid(1), 4, 4).unwrap();
    assert!(carte.transport().lent.is_empty());
    assert_eq!(
        carte.absorb(&[abime(0, Rect::new(0, 0, 1, 1))], true),
        Err(CarteError::UnknownSurface)
    );
    carte.close().unwrap();
}

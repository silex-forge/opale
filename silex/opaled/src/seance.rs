//! Une séance : la carte reste ouverte d'une image à l'autre, et chaque
//! image est dans une sortie que le pilote graphique montre telle quelle.

use basalte_sys::{Error, ObjectType, handle_info, receive};
use opale_silex::cloture::tenir;
use opale_silex::coffre::{Accueil, Chevalet, Coffre, Suite, Travail, Veille, refus};
use opale_silex::confiee::Budget;
use opale_silex::garde::{Garde, Raison, Tour};
use opale_silex::image::{
    self, MOTIF_MEMOIRE, RESTE_PROJECTION, STATUS_BUSY, STATUS_DEVICE, STATUS_PENDING,
};
use opale_silex::porteur::Porteur;
use opale_vulkan::CarteVulkan;
use quartz_rt::block::peer_gone;
use quartz_rt::{Line, Say, say};
use quartz_wire::{Call, Words};

use crate::partage::{Partage, fermer, purger};
use crate::{DEVICE, ENDPOINT, Gpu, answer, mesure, now, ring, settle, settled};

/// Sorties : l'une à l'écran, l'autre où la carte écrit.
const OUTPUTS: usize = 2;

const PENDING: Words = [STATUS_PENDING, 0, 0, 0];

type Carte<'a, 'b> = CarteVulkan<&'a mut Porteur<&'b mut Gpu>>;

/// Marque des binaires d'essai : l'assemblage refuse une clé qui la porte.
#[cfg(feature = "essai-bureau")]
#[used]
static TEST_BUILD: [u8; 39] = *b"QUARTZ-TEST-BUILD: opaled essai-bureau\n";

/// La même, pour `silex/essais/partage.py`.
#[cfg(feature = "essai-mort")]
#[used]
static TEST_BUILD: [u8; 36] = *b"OPALE-TEST-BUILD: opaled essai-mort\n";

/// La deuxième séance fermée est celle dont le service meurt.
#[cfg(feature = "essai-bureau")]
fn die_on_second() {
    use core::sync::atomic::{AtomicBool, Ordering};
    static CLOSED: AtomicBool = AtomicBool::new(false);
    if CLOSED.swap(true, Ordering::Relaxed) {
        say(b"opaled: dies with its image on screen\n");
        basalte_sys::process_exit(1);
    }
}

/// Dit chaque image remise : le banc suit par elles une seule séance (les
/// générations repartent à 1 dans une autre) et compte les images, sans
/// croire le client.
#[cfg(feature = "essai-bureau")]
fn given(suite: &Suite) {
    if let Suite::Issue([image::STATUS_OK, name, ..]) = suite
        && *name != 0
    {
        Line::new()
            .text(b"opaled: image ")
            .decimal(name >> 32)
            .text(b" given in resource ")
            .decimal(name & 0xFFFF_FFFF)
            .text(b"\n")
            .say();
    }
}

/// Une séance demandée : par qui, pour quel écran, et son témoin de vie.
pub struct Demande {
    owner: u64,
    witness: u64,
    size: (u32, u32),
}

impl Demande {
    /// Prend la poignée jointe : ce doit être une mémoire dont on peut voir
    /// mourir le payeur. Sinon, elle est fermée.
    pub fn new(owner: u64, witness: u64, size: (u32, u32)) -> Option<Self> {
        // Fermée avec la demande, quoi qu'il en soit.
        let asked = Self {
            owner,
            witness,
            size,
        };
        let info = handle_info(witness, 0).ok()?;
        // Le noyau dit la mort du payeur avant de juger les droits : aucun
        // n'est exigé de cette poignée.
        let memory = info.word & 0xFF == ObjectType::Memory as u64;
        (memory && !peer_gone(witness)).then_some(asked)
    }

    /// L'étiquette de qui la demande.
    pub fn owner(&self) -> u64 {
        self.owner
    }
}

impl Drop for Demande {
    fn drop(&mut self) {
        fermer(self.witness);
    }
}

/// Comment une séance finit.
pub struct Fin {
    /// Son issue, si quelqu'un l'attend.
    pub outcome: Option<Words>,
    /// La séance qui prend sa place.
    pub next: Option<Demande>,
    /// Une projection du client reste peut-être : le service doit mourir.
    pub condamne: bool,
}

impl Fin {
    const fn with(outcome: Words) -> Self {
        Self {
            outcome: Some(outcome),
            next: None,
            condamne: false,
        }
    }

    const fn abandoned() -> Self {
        Self {
            outcome: None,
            next: None,
            condamne: false,
        }
    }
}

/// Joue une séance, de l'ouverture à la fermeture confirmée : tout ce
/// qu'elle tenait est rendu à la carte.
pub fn run(gpu: &mut Gpu, asked: Demande) -> Fin {
    let bilan = tenir(gpu, |gpu| match ring(gpu) {
        Some(mut porteur) => play(&mut porteur, &asked),
        None => Fin::with(DEVICE),
    });
    match settled(bilan) {
        Ok(end) => {
            say(b"opaled: session closed, outputs given back\n");
            end
        }
        Err(refused) => Fin::with(refused),
    }
}

/// La carte et le pilote d'une séance.
struct Atelier<'a, 'b> {
    carte: Carte<'a, 'b>,
    size: (u32, u32),
}

impl<'a, 'b> Atelier<'a, 'b> {
    /// Ouvre la carte et ses sorties. Rien n'est encore offert à l'écran :
    /// une sortie jamais remplie porterait n'importe quoi.
    fn open(
        porteur: &'a mut Porteur<&'b mut Gpu>,
        size: (u32, u32),
        budget: &Budget,
    ) -> Option<Self> {
        let mut carte =
            CarteVulkan::new(porteur, size.0, size.1, budget.staging, budget.work).ok()?;
        carte.open_outputs(OUTPUTS).ok()?;
        Line::new()
            .text(b"opaled: 2 outputs ready, ")
            .decimal(carte.used() >> 10)
            .text(b" KiB of the card held\n")
            .say();
        Some(Self { carte, size })
    }

    fn pilote(&mut self) -> &mut Gpu {
        self.carte.transport().pilote()
    }
}

impl<'a, 'b> Chevalet for Atelier<'a, 'b> {
    type Carte = Carte<'a, 'b>;

    fn carte(&mut self) -> &mut Self::Carte {
        &mut self.carte
    }

    fn tenus(&self) -> u64 {
        self.carte.used()
    }

    fn saine(&self) -> bool {
        self.carte.sound()
    }

    fn reprendre(&mut self, resource: u32) -> bool {
        self.pilote().take(resource).is_some() && self.carte.release_output(resource)
    }

    fn purger(&mut self) -> bool {
        purger()
    }

    fn remettre(&mut self) -> Option<u32> {
        // Remise au pilote à chaque image : écrite en entier, plus touchée.
        let resource = self.carte.output()?;
        let (size, stride) = (self.size, self.carte.stride());
        self.pilote().offer(resource, size, stride)?;
        Some(resource)
    }
}

/// L'heure, et le témoin de vie de qui tient la séance.
struct Temoin(u64);

impl Veille for Temoin {
    fn now(&mut self) -> Option<u64> {
        now()
    }

    fn mort(&mut self) -> bool {
        peer_gone(self.0)
    }
}

fn play(porteur: &mut Porteur<&mut Gpu>, asked: &Demande) -> Fin {
    let outputs = u32::try_from(OUTPUTS).unwrap_or(u32::MAX);
    let budget = Budget::of(asked.size.0, asked.size.1, outputs);
    let Some(mut atelier) = Atelier::open(porteur, asked.size, &budget) else {
        say(b"opaled: session refused by the card\n");
        return Fin::with(DEVICE);
    };
    let mut coffre = Coffre::new(asked.size, OUTPUTS, &budget, atelier.carte.used());
    atelier.carte.set_budget(coffre.plafond());
    atelier.carte.set_system_reserve(budget.surfaces / 8);
    let mut end = serve(&mut atelier, &mut coffre, asked);
    if !coffre.fermer(&mut atelier) {
        end.condamne = true;
        end.outcome = Some([STATUS_DEVICE, RESTE_PROJECTION, 0, 0]);
    }
    end
}

fn serve(atelier: &mut Atelier<'_, '_>, coffre: &mut Coffre<Partage>, asked: &Demande) -> Fin {
    let mut veille = Temoin(asked.witness);
    // Sans heure ici, le premier tour finit la séance.
    let mut garde = Garde::new(asked.owner, now().unwrap_or(0));
    loop {
        let deadline = match garde.tour(now(), || veille.mort()) {
            Tour::Attendre(deadline) => deadline,
            Tour::Finir(reason) => {
                say(match reason {
                    Raison::Mort => b"opaled: session owner gone\n",
                    Raison::Silence => b"opaled: session owner silent, session closed\n",
                    Raison::Horloge => b"opaled: no clock, session closed\n",
                });
                return Fin::abandoned();
            }
        };
        atelier.pilote().buffer.accept(1);
        let message = match receive(ENDPOINT, deadline) {
            Ok(message) => message,
            Err(Error::TimedOut) => continue,
            Err(_) => {
                if garde.refus() {
                    say(b"opaled: the kernel gives no more messages, session closed\n");
                    return Fin::abandoned();
                }
                settle();
                continue;
            }
        };
        let call = Call::from_info(message.label, message.info, message.words);
        let handle = (call.handles != 0).then(|| atelier.pilote().buffer.received());
        let mut handle = Jointe(handle);
        if !garde.entendu(call.caller, now()) {
            answer([STATUS_BUSY, 0, 0, 0]);
            continue;
        }
        if call.words[0] == image::OP_KEEP {
            mesure::dire();
        }
        let joined = (call.handles, u64::from(call.bytes));
        let work = match coffre.accueillir(call.label, call.words, joined) {
            Accueil::Repondre(words) => {
                answer(words);
                #[cfg(feature = "essai-mort")]
                if call.words[0] == u64::MAX {
                    let _ = quartz_rt::pause(50_000_000);
                    say(b"opaled: dies while its client paints\n");
                    basalte_sys::process_exit(1);
                }
                continue;
            }
            Accueil::Joindre(words, resource) => {
                atelier.pilote().give(words, resource);
                continue;
            }
            Accueil::Prendre(work) => work,
        };
        let suite = match work {
            Travail::Ouvrir(width, height) => {
                let witness = handle.0.take();
                let next =
                    witness.and_then(|witness| Demande::new(call.caller, witness, (width, height)));
                if next.is_none() {
                    answer(refus(MOTIF_MEMOIRE));
                    continue;
                }
                answer(PENDING);
                say(b"opaled: session replaced\n");
                return Fin {
                    next,
                    ..Fin::abandoned()
                };
            }
            Travail::Fermer => {
                answer(PENDING);
                #[cfg(feature = "essai-bureau")]
                die_on_second();
                // Effacé d'abord ; le contexte est détruit ensuite, quoi qu'il en
                // soit.
                let suite = coffre.clore(atelier);
                if let Suite::Finie(reste) = suite {
                    Line::new()
                        .text(b"opaled: session closed, not all erased, reason ")
                        .decimal(reste)
                        .text(b"\n")
                        .say();
                }
                return Fin {
                    condamne: suite == Suite::Finie(RESTE_PROJECTION),
                    ..Fin::with(suite.mots())
                };
            }
            Travail::Image(resource) => {
                answer(PENDING);
                let suite = mesure::temps(&mesure::DEMANDE, || {
                    coffre.dessiner(atelier, &mut veille, resource)
                });
                #[cfg(feature = "essai-bureau")]
                given(&suite);
                suite
            }
            Travail::Scene(asks) => {
                answer(PENDING);
                let lend = |bytes| Partage::borrow(handle.0.take()?, bytes);
                let suite = mesure::temps(&mesure::DEMANDE, || {
                    coffre.servir(atelier, &mut veille, &asks, lend)
                });
                if asks == image::Demande::Wipe && matches!(suite, Suite::Issue(_)) {
                    say(b"opaled: everything confided is forgotten\n");
                }
                suite
            }
        };
        coffre.finir(&suite);
        // Ce temps-là est le nôtre, pas un silence de l'appelant.
        garde.entendu(call.caller, now());
        if let Suite::Finie(reste) = suite {
            Line::new()
                .text(b"opaled: request not done, reason ")
                .decimal(reste)
                .text(b", session closed\n")
                .say();
            return Fin {
                condamne: reste == RESTE_PROJECTION,
                ..Fin::with(suite.mots())
            };
        }
    }
}

/// La poignée jointe à une demande : fermée si personne ne la prend.
struct Jointe(Option<u64>);

impl Drop for Jointe {
    fn drop(&mut self) {
        if let Some(handle) = self.0 {
            fermer(handle);
        }
    }
}

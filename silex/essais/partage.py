#!/usr/bin/env python3
"""Une surface partagée dont le moteur meurt pendant que son client peint, sur
le banc de Quartz (0.42.0 au moins). À lancer dans un arbre de Quartz dont
l'image `opale` porte les binaires de `OPALE_ESSAI=mort silex/construire.sh`.

    python3 <opale>/silex/essais/partage.py target/essai/opale/esp <dossier>

Le client est hostile (`presente/src/hostile.rs`) : zones hors de la surface,
tampon qui n'existe pas, surface protégée partagée ou refaite ordinaire, copie
dans une surface partagée ; mémoire confiée plus loin ; rafale de zones ;
écriture dans le tampon que la carte lit, l'image suivante étant jugée au
pixel ; tampons rendus, écrits et redemandés en boucle ; plus de partages qu'il
n'y a de places. La séance tient. Puis `opaled` meurt sans rien rendre : le
pilote reprend la mémoire, l'écriture en cours devient un refus, et le client vit.

Ce que cela ne prouve pas : une reprise par un noyau qui la refuserait ; qu'une
écriture soit tombée pendant la copie même de la carte (elle vise ce moment, sans
le voir) ; un bureau qui dirait ordinaire une fenêtre protégée : `opaled` n'a que
sa parole."""
import importlib.util
import pathlib
import sys


def main() -> int:
    esp, work = map(pathlib.Path, sys.argv[1:3])
    spec = importlib.util.spec_from_file_location("banc", "scripts/essai-pilotes.py")
    banc = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(banc)
    machine = banc.venus_machine(esp, work, 1280, 800, cores=4)
    try:
        machine.refused = ["FAILED", "presente: odd answer", "init: gpu exited", "init: presente", "panic"]
        for line in ("hostile requests refused, session kept", "shared memory cannot be handed on",
                     "burst of zones bounded, then drawn", "written during the copy, next image shown"):
            machine.expect(rf"^presente: {line}$")
        width, height, rgb = banc.venus_capture(work, 1280, 800)
        if (width, height, rgb) != (1280, 800, b"\x18\x7a\x3c" * (1280 * 800)):
            raise SystemExit(f"opale-partage : image {width} x {height} mêlée")
        for line in ("buffers given back, written, asked again, in a loop",
                     "shares bounded, handles left untaken"):
            machine.expect(rf"^presente: {line}$")
        died = machine.expect(r"^opaled: dies while its client paints$")
        for line in (r"^presente: renderer died, memory taken back after [1-9]\d* paints, survived$",
                     r"^gpu: accelerated session closed, nothing held$"):
            machine.expect(line, died.end())
        print("opale-partage : demandes hostiles refusées ; moteur mort, mémoire reprise, client vivant")
        return 0
    finally:
        machine.close()


if __name__ == "__main__":
    sys.exit(main())

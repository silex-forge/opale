#!/usr/bin/env python3
"""La mémoire de transfert reprise sous `opaled` (`memory_revoke`), sur le banc
de Quartz. À lancer dans un arbre de Quartz (0.41.0 au moins) dont l'image
`opale` porte les binaires de `OPALE_ESSAI=reprise silex/construire.sh` :
`opaled` y est celui qu'on livre, seul le client est d'essai.

    python3 <opale>/silex/essais/reprise.py target/essai/opale/esp <dossier>

QUARTZ_OPALE_REFERENCE et QUARTZ_OPALE_BUREAU : comme pour `gpu-opale-bureau`.

D'abord sans que le moteur y touche : « tout oublier » répond fait, ce qui est
vrai, et la même séance montre l'image suivante. Puis juste avant de lui
demander de la lire : il ne répond plus, `init` dit sa fin, le pilote ferme la
session et montre l'image neutre, et le client présente la sienne. Rien ne
prévient ni ne rattrape la faute, et rien ne recommence.

Ce que cela ne prouve pas : une reprise pendant la lecture elle-même ; un bureau
relancé (le manifeste du banc ne relance pas le moteur)."""
import importlib.util
import pathlib
import sys

NAME = "opale-reprise"


def main() -> int:
    esp, work = map(pathlib.Path, sys.argv[1:3])
    spec = importlib.util.spec_from_file_location("banc", "scripts/essai-pilotes.py")
    banc = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(banc)
    before = banc.opale_reference(NAME, "QUARTZ_OPALE_REFERENCE")
    machine = banc.venus_machine(esp, work, 1280, 800)
    try:
        machine.refused = ["opaled: FAILED", "presente: FAILED", "gpu: FAILED", "init: gpu exited",
                           "opaled: projection not removed", "opaled: handle not closed",
                           "opaled: session refused", "panic"]
        for rank in (0, 1):
            seen = machine.expect(rf"^presente: desk image {rank} shown from resource ")
            banc.opale_compare(NAME, work, f"image-{rank}", banc.opale_reference(
                NAME, "QUARTZ_OPALE_BUREAU", f"-{rank}.ppm"))
            if rank == 0:
                machine.expect(r"^opaled: memory handle already dead$", seen.end())
                machine.expect(r"^presente: memory taken back untouched, session goes on$")
        asked = machine.expect(r"^presente: memory taken back, renderer asked to read it$")
        for line in (r"^init: opaled ended$", r"^gpu: renderer image ended, neutral image shown$",
                     r"^gpu: accelerated session closed, nothing held$",
                     r"^presente: desk left by its renderer$"):
            machine.expect(line, asked.end())
        banc.opale_compare(NAME, work, "neutre", bytes(1280 * 800 * 3))
        machine.expect(r"^presente: own image presented again$", asked.end())
        banc.opale_compare(NAME, work, "apres", before)
        said = [line for line in machine.log()[asked.end():].splitlines() if line.startswith("opaled: ")]
        if said:
            raise SystemExit(f"{NAME} : le moteur parle après la faute : {said}")
        print(f"{NAME} : mémoire reprise sans qu'il y touche, oubli fait, séance gardée ; reprise "
              "avant une lecture, le moteur meurt sans un mot de plus, écran neutre puis image 2D")
        return 0
    finally:
        machine.close()


if __name__ == "__main__":
    sys.exit(main())

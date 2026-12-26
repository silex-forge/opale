#!/usr/bin/env python3
"""Ce que coûtent un appel, une copie de surface, une image et sa présentation,
sur le banc de Quartz. À lancer dans un arbre de Quartz dont l'image `opale`
porte les binaires de `OPALE_ESSAI=mesure silex/construire.sh`.

    python3 <opale>/silex/essais/mesure.py target/essai/opale/esp <dossier> \\
        [largeur] [hauteur] [processeurs] [tours]

Écrit les lignes du journal : `presente:` dit les durées vues du bureau,
`opaled: spent` ce que le moteur a fait de ce temps (microsecondes, puis nombre
de fois). MESURE_VNC=1 : un client VNC capture l'écran pendant les images.
Aucun seuil : l'hôte est partagé, un chiffre seul ne juge rien."""
import importlib.util
import os
import pathlib
import sys
import time


def main() -> int:
    esp, work = map(pathlib.Path, sys.argv[1:3])
    width, height, cores, turns = (list(map(int, sys.argv[3:7])) + [1360, 768, 4, 1][len(sys.argv[3:7]):])
    spec = importlib.util.spec_from_file_location("banc", "scripts/essai-pilotes.py")
    banc = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(banc)
    for turn in range(turns):
        machine = banc.venus_machine(esp, work / f"{width}x{height}-{turn}", width, height, cores=cores)
        try:
            machine.refused = ["FAILED", "panic"]
            # Au battement de 10 ms, ces chiffres ne diraient rien.
            machine.require_fine()
            if "MESURE_VNC" in os.environ:
                # Ce que coûte au passage un client VNC qui capture l'écran.
                machine.expect(r"^presente: surface ")
                # `expect` dit ensuite ce qui a manqué, le même délai passé.
                while "presente: measured" not in machine.log() and time.monotonic() < machine.end:
                    banc.venus_capture(machine.serial.parent, width, height)
            machine.expect(r"^presente: measured$")
            print(f"== {width} x {height}, {cores} processeurs, tour {turn}")
            for line in machine.log().splitlines():
                if line.startswith("opaled: spent") or (line.startswith("presente: ") and " us" in line):
                    print(line)
        finally:
            machine.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())

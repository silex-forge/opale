#!/usr/bin/env python3
"""Ce que coûtent un appel, une copie de surface, une image et sa présentation,
sur le banc de Quartz. À lancer dans un arbre de Quartz dont l'image `opale`
porte les binaires de `OPALE_ESSAI=mesure silex/construire.sh`.

    python3 <opale>/silex/essais/mesure.py target/essai/opale/esp <dossier> \\
        [largeur] [hauteur] [processeurs] [tours]

Écrit les lignes du journal : `presente:` dit les durées vues du bureau,
`opaled: spent` ce que le moteur a fait de ce temps (microsecondes, puis nombre
de fois). La médiane d'une série paire est la plus haute des deux mesures
centrales. `whole copy` et `whole shared` se comparent : une image d'un bout à
l'autre, même scène, mêmes pixels neufs, par la copie et par le partage ; les
autres lignes en sont des morceaux, mesurés à part, et ne s'additionnent pas.
MESURE_VNC=1 : un client VNC capture l'écran pendant les images.
MESURE_SANS_RELECTURE=1 : l'hôte montre l'image à personne (`dbus`, sans client).
L'affichage ordinaire du banc, `egl-headless`, relit tout l'écran à chaque
`RESOURCE_FLUSH` (2 ms en 1360 x 768, 10 en 3840 x 2160) : c'est un coût du banc,
pas du système. Aucune image n'est alors jugée ; 0, vide ou absente, la relecture
reste. Aucun seuil : l'hôte est partagé, un chiffre seul ne juge rien."""
import importlib.util
import os
import pathlib
import sys
import time


WHOLE, SMALL = b"\x90\x20\x23", b"\x20\x90\x4b"
# Les images que `presente` (`mesure.rs`) tient ou laisse, dans l'ordre : tout
# l'écran, puis la zone de 256 x 24. La même après la copie et après le partage ;
# à la fin, la zone peinte dans les tampons redemandés, d'une couleur neuve.
IMAGES = {"copy": (WHOLE, SMALL), "shared": (WHOLE, SMALL), "end": (WHOLE, b"\x10\x80\xc0")}


def judge(name: str, width: int, height: int, rgb: bytes) -> None:
    """Chaque zone porte la dernière couleur peinte, et aucune n'a débordé."""
    whole, small = IMAGES[name]
    line = whole * 64 + small * 256 + whole * (width - 64 - 256)
    for y in range(height):
        wanted = line if 64 <= y < 88 else whole * width
        got = rgb[y * width * 3 : (y + 1) * width * 3]
        if got != wanted:
            x = next(i for i in range(len(wanted)) if got[i : i + 1] != wanted[i : i + 1]) // 3
            raise SystemExit(
                f"image « {name} », ligne {y}, colonne {x} : {got[x * 3 : x * 3 + 3].hex()}, "
                f"attendu {wanted[x * 3 : x * 3 + 3].hex()}"
            )


def unread_screen(value: str | None) -> bool:
    """Ce que demande `MESURE_SANS_RELECTURE`."""
    if value not in (None, "", "0", "1"):
        raise SystemExit(f"MESURE_SANS_RELECTURE={value} : 0 ou 1")
    return value == "1"


def main() -> int:
    esp, work = map(pathlib.Path, sys.argv[1:3])
    width, height, cores, turns = (list(map(int, sys.argv[3:7])) + [1360, 768, 4, 1][len(sys.argv[3:7]):])
    spec = importlib.util.spec_from_file_location("banc", "scripts/essai-pilotes.py")
    banc = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(banc)
    blind = unread_screen(os.environ.get("MESURE_SANS_RELECTURE"))
    if blind:
        ordinary = banc.Machine

        def unread(*args, extra, **options):
            at = extra.index("-display")
            return ordinary(*args, extra=(*extra[:at], "-display", "dbus,p2p=yes,gl=on"), **options)

        banc.Machine = unread
    for turn in range(turns):
        machine = banc.venus_machine(esp, work / f"{width}x{height}-{turn}", width, height, cores=cores)
        try:
            machine.refused = ["FAILED", "panic"]
            # Au battement de 10 ms, ces chiffres ne diraient rien.
            machine.require_fine()
            watched = "MESURE_VNC" in os.environ
            if watched:
                machine.expect(r"^presente: surface ")
            for name in ("copy", "shared", None):
                line = f"presente: held {name}" if name else "presente: measured"
                # Ce que coûte au passage un client VNC qui capture l'écran, jusqu'à
                # l'image à juger ; `expect` dit ensuite ce qui a manqué.
                # Son client à lui, un cinquième de seconde à la fois : une
                # `venus_capture` en dure trois, presque tout le maintien.
                if watched:
                    client = banc.Vnc(machine.serial.parent / "vnc.sock")
                    while line not in machine.log() and time.monotonic() < machine.end:
                        client.request()
                        client.drain(0.2)
                    client.close()
                machine.expect(rf"^{line}$")
                if name is None:
                    break
                if not blind:
                    shown = banc.venus_capture(machine.serial.parent, width, height)
                    # Capturée trop tard, elle ne dirait rien de cette image.
                    assert f"held {name} over" not in machine.log(), f"image « {name} » capturée trop tard"
                    assert shown[:2] == (width, height), shown[:2]
                    judge(name, *shown)
            machine.expect(r"^presente: shared memory taken back, survived$")
            if not blind:
                shown = banc.venus_capture(machine.serial.parent, width, height)
                assert shown[:2] == (width, height), shown[:2]
                judge("end", *shown)
            verdict = "sans relecture, aucune image jugée" if blind else "avec relecture, trois images justes"
            print(f"== {width} x {height}, {cores} processeurs, tour {turn} ; {verdict}")
            for line in machine.log().splitlines():
                if line.startswith("opaled: spent") or (line.startswith("presente: ") and " us" in line):
                    print(line)
        finally:
            machine.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())

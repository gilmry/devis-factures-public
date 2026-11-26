"""Lecture des sorties du banc de montée en charge (harness/charge/charge.sh, qui seul l'appelle).

  tableau.py tient <sortie> <vus> <p95 courant ms> <p95 pdf ms> <erreurs max>
      code 0 si le palier tient le critère, 1 sinon (critère écrit d'avance dans charge.sh).
  tableau.py tableau <sortie> <p95 courant ms> <p95 pdf ms> <erreurs max>
      écrit sur la sortie le tableau des paliers (Markdown), à recopier dans le rapport.
"""
import json
import re
import sys
from pathlib import Path

UNITES = {"b": 1, "kib": 1024, "mib": 1024**2, "gib": 1024**3, "kb": 1000, "mb": 1000**2, "gb": 1000**3}


def octets(texte):
    m = re.match(r"\s*([\d.]+)\s*([a-zA-Z]+)", texte)
    return float(m.group(1)) * UNITES[m.group(2).lower()] if m else None


def releves(sortie, vus):
    cpu, mem, actives, total = [], [], [], []
    for ligne in (sortie / f"palier-{vus}.stats").read_text().splitlines():
        champs = ligne.split(";")
        if len(champs) >= 3 and champs[1].endswith("%"):
            cpu.append(float(champs[1].rstrip("%")))
            o = octets(champs[2].split("/")[0])
            if o is not None:
                mem.append(o)
        if len(champs) >= 5 and champs[3].strip().isdigit():
            actives.append(int(champs[3]))
            total.append(int(champs[4]))
    return cpu, mem, actives, total


def compteurs(fichier):
    c = {}
    if fichier.exists():
        for ligne in fichier.read_text().splitlines():
            m = ligne.split()
            if len(m) == 2 and m[1].isdigit():
                c[m[0]] = int(m[1])
    return c


def pression(sortie, vus):
    """Écarts des compteurs mémoire du cgroup pendant le palier (limite atteinte, OOM, pages)."""
    a, b = compteurs(sortie / f"palier-{vus}.memoire-avant"), compteurs(sortie / f"palier-{vus}.memoire-apres")
    if not b:
        return None
    return {k: b.get(k, 0) - a.get(k, 0) for k in ("max", "oom_kill", "pgmajfault", "workingset_refault_file")}


def valeurs(resume, nom):
    m = resume["metrics"].get(nom)
    return m["values"] if m else {}


def palier(sortie, vus):
    resume = json.loads((sortie / f"palier-{vus}.json").read_text())
    courant = valeurs(resume, "http_req_duration{type:courant}")
    pdf = valeurs(resume, "http_req_duration{type:pdf}")
    cpu, mem, actives, total = releves(sortie, vus)
    etapes = {}
    for nom in resume["metrics"]:
        m = re.fullmatch(r"http_req_duration\{etape:(\w+)\}", nom)
        if m:
            etapes[m.group(1)] = valeurs(resume, nom)
    return {
        "vus": vus,
        "requetes_s": valeurs(resume, "http_reqs").get("rate", 0.0),
        "visites_s": valeurs(resume, "iterations").get("rate", 0.0),
        "visites": valeurs(resume, "iterations").get("count", 0),
        "courant": courant,
        "pdf": pdf,
        "erreurs": valeurs(resume, "erreurs").get("rate", 0.0),
        "cpu_moy": sum(cpu) / len(cpu) if cpu else None,
        "cpu_max": max(cpu) if cpu else None,
        "mem_max": max(mem) if mem else None,
        "pg_actives_max": max(actives) if actives else None,
        "pg_total_max": max(total) if total else None,
        "etapes": etapes,
        "pression": pression(sortie, vus),
        "etat": (sortie / f"palier-{vus}.etat").read_text().strip() if (sortie / f"palier-{vus}.etat").exists() else "?",
        "uptime": (sortie / f"palier-{vus}.uptime").read_text().split("\n")[0] if (sortie / f"palier-{vus}.uptime").exists() else "?",
    }


def tient(p, p95_courant, p95_pdf, erreurs_max):
    return (
        p["courant"].get("p(95)", float("inf")) < p95_courant
        and p["pdf"].get("p(95)", float("inf")) < p95_pdf
        and p["erreurs"] < erreurs_max
        and p["etat"] == "true false"
    )


def ms(v):
    return "–" if v is None else (f"{v:.0f}" if v >= 10 else f"{v:.1f}")


def main():
    mode, sortie = sys.argv[1], Path(sys.argv[2])
    if mode == "tient":
        vus, a, b, c = sys.argv[3], float(sys.argv[4]), float(sys.argv[5]), float(sys.argv[6])
        sys.exit(0 if tient(palier(sortie, vus), a, b, c) else 1)
    a, b, c = float(sys.argv[3]), float(sys.argv[4]), float(sys.argv[5])
    vus = sorted(int(f.stem.split("-")[1]) for f in sortie.glob("palier-*.json"))
    paliers = [palier(sortie, v) for v in vus]
    print("| Utilisateurs | Visites/min | Requêtes/s | Hors PDF p50 / p95 / p99 (ms) | PDF p50 / p95 / p99 (ms) | Erreurs | CPU moy. / max | Mémoire max | Connexions base (actives max / ouvertes) | Tenu |")
    print("|---:|---:|---:|---|---|---:|---|---:|---|:---:|")
    for p in paliers:
        q, f = p["courant"], p["pdf"]
        mem = "–" if p["mem_max"] is None else f"{p['mem_max'] / 1024**2:.0f} Mio"
        cpu = "–" if p["cpu_moy"] is None else f"{p['cpu_moy']:.0f} % / {p['cpu_max']:.0f} %"
        print(
            f"| {p['vus']} | {p['visites_s'] * 60:.1f} | {p['requetes_s']:.1f} "
            f"| {ms(q.get('med'))} / {ms(q.get('p(95)'))} / {ms(q.get('p(99)'))} "
            f"| {ms(f.get('med'))} / {ms(f.get('p(95)'))} / {ms(f.get('p(99)'))} "
            f"| {p['erreurs'] * 100:.2f} % | {cpu} | {mem} | {p['pg_actives_max']} / {p['pg_total_max']} "
            f"| {'oui' if tient(p, a, b, c) else '**non**'} |"
        )
    tenus = [p["vus"] for p in paliers if tient(p, a, b, c)]
    print()
    print(f"Dernier palier tenu : {max(tenus) if tenus else 'aucun'} utilisateurs simultanés.")
    print()
    print("Pression mémoire pendant chaque palier (écarts des compteurs du cgroup ; sans échange possible) :")
    print()
    print("| Utilisateurs | Limite atteinte (`max`) | OOM (`oom_kill`) | Défauts de page majeurs | Pages évincées relues |")
    print("|---:|---:|---:|---:|---:|")
    for p in paliers:
        q = p["pression"]
        print(f"| {p['vus']} | " + (" | ".join(str(q[k]) for k in ("max", "oom_kill", "pgmajfault", "workingset_refault_file")) if q else "– | – | – | –") + " |")
    print()
    print("Par étape (p95, ms) :")
    print()
    ordre = ["connexion", "accueil", "clients", "client_creer", "devis_creer", "devis_lire", "envoi", "suivi", "pdf", "deconnexion"]
    noms = [n for n in ordre if paliers and n in paliers[0]["etapes"]]
    print("| Utilisateurs | " + " | ".join(noms) + " |")
    print("|---:|" + "---:|" * len(noms))
    for p in paliers:
        print(f"| {p['vus']} | " + " | ".join(ms(p["etapes"][n].get("p(95)")) for n in noms) + " |")
    print()
    print("Charge du poste (moyennes 1, 5, 15 min) au début de chaque palier : "
          + " ; ".join(f"{p['vus']} → {p['uptime']}" for p in paliers))


if __name__ == "__main__":
    main()

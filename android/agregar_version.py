"""Agrega una versión a la rama «versiones». Uso: agregar_version.py CARPETA_RAMA VERSION CARPETA_ARCHIVOS [FECHA]"""
import datetime, hashlib, json, pathlib, shutil, sys

REPO = "peputogamer2/nalcaria"
rama, v, origen = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3])
fecha = sys.argv[4] if len(sys.argv) > 4 else datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
lista = rama / "versiones.json"
todas = json.loads(lista.read_text("utf-8")) if lista.exists() else []
if any(x["tag_name"] == "v" + v for x in todas): sys.exit(f"La {v} ya está publicada: sube el número de versión")
destino = rama / ("v" + v); destino.mkdir()
archivos = []
for f in sorted(origen.iterdir()):
    if f.suffix not in (".exe", ".apk", ".so") and not f.name.endswith("-linux"): continue
    d = f.read_bytes(); (destino / f.name).write_bytes(d)
    archivos.append(dict(name=f.name, size=len(d), digest="sha256:" + hashlib.sha256(d).hexdigest(), browser_download_url=f"https://raw.githubusercontent.com/{REPO}/versiones/v{v}/{f.name}"))
notas = (origen / "notas.md").read_text("utf-8").strip()
todas.insert(0, dict(tag_name="v" + v, body=notas, published_at=fecha, draft=False, prerelease=False, assets=archivos))
lista.write_text(json.dumps(todas, ensure_ascii=False, indent=1) + "\n", "utf-8")
shutil.rmtree(rama / "ultima", ignore_errors=True); shutil.copytree(destino, rama / "ultima")

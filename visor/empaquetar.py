"""Convierte la grabación del motor en f01.json para el visor."""
import base64, gzip, json, struct, sys

rec = sys.argv[1]
salida = sys.argv[2]
cada = int(sys.argv[3])

datos = open(rec, "rb").read()
w, h = struct.unpack("<II", datos[:8])
n = w * h
relieve = datos[8:8 + n]
cuadros = datos[8 + n:]
stats = json.load(open(rec + ".stats.json"))
bitacora = json.load(open(rec + ".bitacora.json"))
fr = len(cuadros) // (2 * n)
assert fr == len(stats), (fr, len(stats))

obj = {
    "nombre": "F-01",
    "w": w,
    "h": h,
    "cada": cada,
    "relieve": base64.b64encode(relieve).decode(),
    "cuadros": base64.b64encode(gzip.compress(cuadros, 9)).decode(),
    "stats": stats,
    "bitacora": bitacora,
}
open(salida, "w").write(json.dumps(obj, ensure_ascii=False, separators=(",", ":")))
print(f"{fr} cuadros, {len(bitacora)} sucesos, {len(json.dumps(obj))/1e6:.1f} MB")

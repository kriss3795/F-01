# F-02

Un mundo artificial donde la vida evoluciona sola, 24/7, sin que nadie la dirija.
Sucesor de F-01 (nombrado en honor a Falco), que fue eliminado por decisión de Kriss el 2 de diciembre de 2026.

- `f02/` — el motor, en Rust, sin dependencias. Su registro completo está en `f02/ESTADO.md` y las constantes en `f02/CONSTANTES.md`.
- `visor/` — la app para mirar el mundo (la publica Vercel con https; los datos vienen del servidor).
- `servidor/` — lo que corre en el servidor: el motor ya compilado, su servicio y el actualizador.
- `motor/vercel.json` — solo la configuración de Vercel (el proyecto de Vercel parte desde esa carpeta).

F-02 nació una sola vez, el 2 de diciembre de 2026. Su servicio solo puede retomar el mundo guardado:
nunca crea uno nuevo. Las perillas (`servidor/f02/perillas.txt`) las decide solo Kriss.

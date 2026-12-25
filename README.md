# Nalcaria

Un sandbox de cubos original, con bloques, arte, biomas, pueblos y música propios, inspirado en los paisajes de Chile. Está hecho en Rust con **Puelche**, un motor propio sin dependencias externas.

![Araucanía](docs/araucania.png)
![Atardecer en la playa](docs/atardecer.png)

## Descargar

Siempre la última versión:

- **PC:** [Nalcaria-Launcher.exe](../../raw/versiones/ultima/Nalcaria-Launcher.exe). Mantiene el juego al día y permite jugar cualquier versión.
- **Android 8 o superior:** [Nalcaria.apk](../../raw/versiones/ultima/Nalcaria.apk). Después se actualiza desde el mismo juego.

Todas las versiones están en la rama [`versiones`](../../tree/versiones), y desde el launcher se puede jugar cualquiera. Los cambios de cada una están en [NOVEDADES.md](NOVEDADES.md).

## Jugar y compilar

Necesitas [Rust](https://rustup.rs) y el motor Puelche en la carpeta de al lado (`../puelche`); el motor no está en este repositorio. En esta carpeta:

```
cargo run --release -p nalcaria     # jugar
cargo test --release                # pruebas
cargo build --release -p nalcaria   # deja el .exe en target/release
```

## Controles

| Tecla | Acción |
|---|---|
| WASD | Caminar |
| Espacio | Saltar; dos veces seguidas (o F): volar |
| Mayús | Bajar al volar; agacharse en el suelo |
| Control o R | Correr |
| Clic izquierdo / derecho | Romper / colocar |
| Clic del medio | Tomar el bloque que miras |
| Rueda o 1 a 9 | Elegir bloque |
| E | Inventario |
| F3 | Cambiar la vista: primera persona, tercera y de frente |
| F2 / F4 / F11 | Captura / rendimiento / pantalla completa |

| Modo | Cómo es |
|---|---|
| **Libre** | Todos los bloques sin límite, y se puede volar |
| **Exploración** | Se juntan materiales y se fabrica en el taller. Sin volar y sin daño |
| **Supervivencia** | Como Exploración, con vida, hambre, aire, caídas y lava que quema |

Para comer en Supervivencia: elige la comida y usa clic derecho (o toca, en el celular). Los ingredientes se cocinan usándolos sobre una cocina, un horno, una parrilla o un tostador.

**Muebles y animales:** clic derecho (o tocar) usa lo que miras; agachado, construyes encima. Siembra choclo, papas o trigo sobre tierra o pasto. Dale trigo a dos animales iguales para que críen.

## Android

`Nalcaria.apk` funciona en Android 8 o superior con OpenGL ES 3. Se arma con `android/compilar.sh` (en Linux, sin Android Studio ni NDK).

- **Palanca izquierda:** caminar; empujarla a fondo hacia adelante, correr.
- **Deslizar en cualquier otro lado:** mirar. También se puede apuntar arrastrando desde los botones Romper y Colocar.
- **Opciones:** tamaño de botones, modo zurdo, salto automático y gestos (tocar coloca, mantener rompe).

La llave de firma no está en el repo. Sin ella no se puede publicar una actualización que se instale encima.

Para probar los controles táctiles en Linux: `PUELCHE_TACTIL=1 PUELCHE_GLES=1 cargo run --release -p nalcaria`.

## Dónde está cada cosa

| Quiero cambiar… | Archivo en `juego/src` |
|---|---|
| Bloques y recetas | `bloques.rs` |
| Cómo se ven los bloques | `texturas.rs` |
| Biomas, montañas, cuevas, árboles | `genera.rs` |
| Velocidad, salto, vuelo | `jugador.rs` |
| Luz, agua, cielo, sombras | `dibujo.rs` |
| Sonidos y música | `sonidos.rs` |
| Menús e inventario | `pantallas.rs` |
| Controles táctiles | `tactil.rs` |
| Pueblos y edificios | `aldeas.rs` |
| Animales y vecinos | `fauna.rs` |
| Vida y hambre | `vida.rs` |
| Puertas, muebles, tejados y cultivos | `muebles.rs` |
| Qué pasa al usarlos | `usar.rs` |
| Actualizaciones | `actualiza.rs` y `lanzador/` |

Los bloques nuevos se agregan **al final** de la lista en `bloques.rs`: las partidas guardan su número de orden.

Las partidas quedan en `%APPDATA%\Nalcaria\partidas` (Windows) o `~/.local/share/Nalcaria` (Linux).

`nalcaria --medir 12` mide los fps volando con esa distancia de visión.

## Publicar una versión

1. Sube el número en `juego/Cargo.toml` y agrega sus novedades arriba en `NOVEDADES.md`.
2. Ejecuta `./publicar.sh` (en Linux). Compila todo y lo sube a la rama `versiones`; los juegos y launchers instalados lo encuentran solos.

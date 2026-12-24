# Puelche y Nalcaria

- **`motor/`** es Puelche: un motor de juegos 2D y 3D en Rust, hecho desde cero y sin dependencias. Se puede usar en otros proyectos: ver [motor/README.md](motor/README.md).
- **`juego/`** es Nalcaria: un sandbox de cubos original, con bloques, arte, biomas y música propios, inspirado en los paisajes de Chile.

![Araucanía](docs/araucania.png)
![Atardecer en la playa](docs/atardecer.png)

## Jugar y compilar

Necesitas [Rust](https://rustup.rs). En esta carpeta:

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
| F2 / F3 / F11 | Captura / rendimiento / pantalla completa |

**Libre** tiene todos los bloques sin límite. En **Exploración** se juntan materiales y se transforman en el taller.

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

Los bloques nuevos se agregan **al final** de la lista en `bloques.rs`: las partidas guardan su número de orden.

Las partidas quedan en `%APPDATA%\Nalcaria\partidas` (Windows) o `~/.local/share/Nalcaria` (Linux).

`nalcaria --medir 12` mide los fps volando con esa distancia de visión.

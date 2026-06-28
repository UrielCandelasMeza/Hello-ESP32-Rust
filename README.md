# Hello ESP32 Rust

Este es un proyecto base para desarrollar aplicaciones en Rust para el microcontrolador ESP32 clásico (arquitectura Xtensa). El proyecto proporciona un punto de partida para compilar y flashear código Rust directamente en la placa ESP32.

## Requisitos Previos

Para poder compilar y ejecutar código Rust en el ESP32 clásico (Xtensa), necesitas instalar algunas herramientas específicas, ya que la arquitectura Xtensa no está soportada de forma nativa por el compilador estándar de Rust.

### 1. Instalar `espup`

`espup` es una herramienta de Espressif para instalar y gestionar el ecosistema de Rust para los procesadores Xtensa (como el ESP32 clásico).

Ejecuta el siguiente comando para instalar `espup`:

```bash
cargo install espup
```

Una vez instalado, debes instalar el toolchain de Rust para Xtensa ejecutando:

```bash
espup install
```

**Nota:** Después de la instalación, `espup` generará un archivo de exportación (usualmente `export-esp.sh` en Linux/macOS). Debes cargar estas variables de entorno en tu terminal actual para que Rust sepa dónde encontrar el compilador de Xtensa:

```bash
. $HOME/export-esp.sh
```

*(Es recomendable añadir este comando a tu archivo `.bashrc` o `.zshrc` para que se cargue automáticamente).*

### 2. Instalar `espflash`

`espflash` es una herramienta que nos permite compilar, flashear el firmware en la placa ESP32 y monitorizar la salida por el puerto serie, todo integrado con Cargo.

Para instalar `cargo-espflash` y la herramienta standalone `espflash`, ejecuta:

```bash
cargo install cargo-espflash espflash
```

## Compilación y Ejecución

Una vez que tengas el toolchain de Xtensa configurado y las herramientas instaladas, puedes compilar y subir el código directamente a tu ESP32.

Asegúrate de tener tu placa ESP32 conectada a tu ordenador por USB.

Para compilar, flashear el dispositivo y abrir el monitor serie en un solo comando, simplemente ejecuta en la raíz del proyecto:

```bash
cargo espflash flash --monitor
```

Si tienes varios dispositivos conectados, el comando te preguntará a qué puerto serie deseas flashear el código.

## Estructura del Proyecto

* **`src/main.rs`**: Contiene el punto de entrada de la aplicación y la lógica principal.
* **`Cargo.toml`**: Archivo de configuración de dependencias de Rust para el proyecto.
* **`.cargo/config.toml`**: Contiene la configuración específica para indicarle a Cargo que use el target `xtensa-esp32-none-elf` y utilice `espflash` como el runner por defecto.
